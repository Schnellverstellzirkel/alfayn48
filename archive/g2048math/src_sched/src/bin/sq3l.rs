//! Layered solver of the sliding squeeze (see src/bin/sq3.rs for the game). Memory is three sum layers, not the table:
//! a move keeps the sum of the free tiles and a spawn raises it by 2 or 4, so the layer of sum s needs only s + 2 and s + 4.
//! Inside a layer a state is numbered by its rank among the fillings of the ten free cells with that sum.
//!   sq3l G prob [strict] [policy FILE] [probe FILE]            win probability, walls are placeholders (level independent)
//!   sq3l TOP score WEIGHTS NET [strict] [policy FILE] [probe FILE]   expected score, exits valued by the network
//! `strict` keeps the walls in the first two cells of the second row (the game of src/sq.rs).
//! `safe` (probability mode) counts a goal tile as a win only where the collapse to the next top tile is forced
//! (MATH.md, Proposition 29); any other goal tile is a loss.
//! `policy FILE` writes the best move of every state (2 bits each, layers in rising sum, 12 placements per layer).
//! `values FILE` (probability mode) writes the value of every state, 1 byte each (0 = exactly 0, else round(255 v), at least 1),
//! same order as the policy.
//! `probe FILE` reads boards (hex u64 per line, real tiles, lock in cells 0..5) and prints the value of each.
use g2048::{board::*, net::Net};
use rayon::prelude::*;
use std::os::unix::fs::FileExt;
struct Ptr<T>(*mut T);
unsafe impl<T> Sync for Ptr<T> {}
impl<T: Copy> Ptr<T> { #[inline(always)] fn set(&self, i: usize, v: T) { unsafe { *self.0.add(i) = v } } }
#[inline(always)] fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
struct L<'a> { g: u64, top: u64, wa: u64, wb: u64, np: usize, smax: usize, cnt0: Vec<usize>, pre: Vec<u32>, nr: usize,
    freep: Vec<[usize; 10]>, pidx: [[usize; 4]; 4], walls: Vec<u64>, strict: bool, safe: bool, t: &'a Tables, net: Option<&'a Net> }
impl<'a> L<'a> {
    fn new(g: u64, toprow: [u64; 4], wa: u64, wb: u64, strict: bool, safe: bool, t: &'a Tables, net: Option<&'a Net>) -> Self {
        let gs = g as usize; let smax = 10usize << (g - 1); let nr = smax / 2 + 4;
        let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };   // in units of 2
        // cnt[k][r]: fillings of cells k..9 with half-sum r
        let mut cnt = vec![vec![0u64; nr]; 11]; cnt[10][0] = 1;
        for k in (0..10).rev() { for r in 0..nr { let mut c = 0; for e in 0..gs { if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } cnt[k][r] = c; } }
        // pre[k][r][e]: fillings of cells k..9 with half-sum r whose cell k holds less than e
        let mut pre = vec![0u32; 10 * nr * 16];
        for k in 0..10 { for r in 0..nr { let mut c = 0u64; for e in 0..gs { pre[(k * nr + r) * 16 + e] = c as u32; if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } } }
        let top = toprow[0] | toprow[1] << 4 | toprow[2] << 8 | toprow[3] << 12;
        let mut order = vec![(0usize, 1usize)]; for a in 0..4 { for b in 0..4 { if a != b && (a, b) != (0, 1) { order.push((a, b)); } } }
        let mut freep = vec![]; let mut pidx = [[99usize; 4]; 4]; let mut walls = vec![];
        for (p, &(a, b)) in order.iter().enumerate() {
            pidx[a][b] = p; walls.push(top | wa << (4 * (4 + a)) | wb << (4 * (4 + b)));
            let mut f = [0usize; 10]; let mut k = 0; for c in 4..16 { if c != 4 + a && c != 4 + b { f[k] = c; k += 1; } } freep.push(f);
        }
        L { g, top, wa, wb, np: if strict { 1 } else { 12 }, smax, cnt0: cnt[0].iter().map(|&c| c as usize).collect(), pre, nr, freep, pidx, walls, strict, safe, t, net }
    }
    #[inline(always)] fn pre(&self, k: usize, r: usize, e: u64) -> usize { unsafe { *self.pre.get_unchecked((k * self.nr + r) * 16 + e as usize) as usize } }
    /// the afterstate has made the goal tile: three tiles of 2^G or more below the top row instead of two
    #[inline(always)] fn goal(&self, y: u64) -> bool { (4..16).filter(|&c| nib(y, c) >= self.g).count() >= 3 }
    /// the goal tile sits where three forced moves merge it with both walls into the cell under the smallest top tile
    #[inline(always)] fn safe_goal(&self, y: u64) -> bool {
        let (a, b, g) = (self.wa, self.wb, self.g); let n = |c: usize| nib(y, c);
        (n(5) == a && n(6) == b && n(7) == g) || (n(5) == a && n(6) == g && n(7) == b) || (n(6) == a && n(7) == b && n(11) == g)
            || (n(7) == a && n(6) == b && (n(5) == g || n(10) == g)) || (n(7) == a && n(5) == b && n(6) == g)
    }
    #[inline(always)] fn place(&self, y: u64) -> Option<usize> {
        if y & 0xFFFF != self.top { return None; }
        let (mut a, mut b) = (9, 9); for c in 0..4 { let e = nib(y, 4 + c); if e == self.wa { a = c; } else if e == self.wb { b = c; } }
        if a == 9 || b == 9 { return None; }
        let p = self.pidx[a][b]; if self.strict && p != 0 { None } else { Some(p) }
    }
    /// rank of a state inside its layer (half-sum hs)
    fn rank(&self, y: u64, p: usize, hs: usize) -> usize {
        let f = &self.freep[p]; let mut r = hs; let mut acc = 0;
        for k in 0..10 { let e = nib(y, f[k]); acc += self.pre(k, r, e); if e > 0 { r -= 1 << (e - 1); } }
        acc
    }
    /// value of an afterstate inside the game (half-sum hs): the average over the spawns, from layers hs + 1 and hs + 2
    #[inline(always)] fn after(&self, y: u64, p: usize, hs: usize, l1: &[f32], l2: &[f32]) -> f32 {
        let f = &self.freep[p]; let mut e = [0u64; 10]; let mut r = [0usize; 10]; let mut suf = [0usize; 11];
        let mut rr = hs; for k in 0..10 { e[k] = nib(y, f[k]); r[k] = rr; if e[k] > 0 { rr -= 1 << (e[k] - 1); } }
        for k in (0..10).rev() { suf[k] = suf[k + 1] + self.pre(k, r[k], e[k]); }
        let (o1, o2) = (p * self.cnt0[hs + 1], p * self.cnt0[hs + 2]);
        let (mut p1, mut p2) = (0usize, 0usize); let mut v = 0.0f64; let mut ne = 0;
        for k in 0..10 {
            if e[k] == 0 {
                ne += 1;
                let i1 = o1 + p1 + self.pre(k, r[k] + 1, 1) + suf[k + 1]; let i2 = o2 + p2 + self.pre(k, r[k] + 2, 2) + suf[k + 1];
                v += 0.9 * unsafe { *l1.get_unchecked(i1) } as f64 + 0.1 * unsafe { *l2.get_unchecked(i2) } as f64;
            }
            p1 += self.pre(k, r[k] + 1, e[k]); p2 += self.pre(k, r[k] + 2, e[k]);
        }
        (v / ne as f64) as f32
    }
    #[inline(always)] fn best(&self, b: u64, hs: usize, l1: &[f32], l2: &[f32]) -> (f32, u8) {
        let mut bv = 0.0f32; let mut bd = 4u8;
        for d in 0..4 {
            let (y, rw) = self.t.mv(b, d); if y == b { continue; }
            let pl = self.place(y);
            let v = match self.net {
                None => { let Some(p) = pl else { continue }; if self.goal(y) { if !self.safe || self.safe_goal(y) { 1.0 } else { 0.0 } } else { self.after(y, p, hs, l1, l2) } }
                Some(net) => rw as f32 + match pl { Some(p) if !self.goal(y) => self.after(y, p, hs, l1, l2), _ => net.v(y) },
            };
            if bd == 4 || v > bv { bv = v; bd = d as u8; }
        }
        (bv, bd)
    }
    #[allow(clippy::too_many_arguments)]
    fn rec(&self, p: usize, k: usize, b: u64, r: usize, hs: usize, acc: usize, l1: &[f32], l2: &[f32], out: &Ptr<f32>, pol: &Ptr<u8>) {
        let f = &self.freep[p]; let cap = 1usize << (self.g - 2);   // largest free tile, half units
        if k == 10 { if r != 0 { return; } let (v, d) = self.best(b, hs, l1, l2); let i = p * self.cnt0[hs] + acc; out.set(i, v); pol.set(i, d & 3); return; }
        if r > (10 - k) * cap { return; }
        self.rec(p, k + 1, b, r, hs, acc, l1, l2, out, pol);
        for e in 1..self.g { let v = 1usize << (e - 1); if v > r { break; } self.rec(p, k + 1, b | (e << (4 * f[k])), r - v, hs, acc + self.pre(k, r, e), l1, l2, out, pol); }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let x: u64 = a[1].parse().unwrap(); let score = a[2] == "score"; let t = Tables::new();
    let net = if score { Some(Net::load(&a[3], &a[4])) } else { None };
    let strict = a.iter().any(|s| s == "strict"); let safe = a.iter().any(|s| s == "safe");
    let opt = |name: &str| a.iter().position(|s| s == name).map(|i| a[i + 1].clone());
    let lv = if score { L::new(x - 5, [x, x - 1, x - 2, x - 3], x - 4, x - 5, strict, safe, &t, net.as_ref()) } else { L::new(x, [15, 14, 13, 12], 11, 10, strict, safe, &t, None) };
    let g = lv.g; let hmax = lv.smax / 2;
    let total: usize = (0..=hmax).map(|h| lv.cnt0[h]).sum::<usize>() * lv.np;
    eprintln!("G = {g}, {} placements, {total} states, largest layer {} states", lv.np, (0..=hmax).map(|h| lv.cnt0[h]).max().unwrap() * lv.np);
    // probes: boards with the lock in cells 0..5 and real tiles; only the ten free cells are read
    let mut probes: Vec<(usize, usize, usize)> = vec![];   // (half-sum, rank, line)
    if let Some(f) = opt("probe") { for (li, line) in std::fs::read_to_string(f).unwrap().lines().enumerate() {
        let b = u64::from_str_radix(line.trim(), 16).unwrap(); let mut y = lv.walls[0]; let mut hs = 0;
        for &c in &lv.freep[0] { let e = nib(b, c); assert!(e < g); y |= e << (4 * c); if e > 0 { hs += 1 << (e - 1); } }
        probes.push((hs, lv.rank(y, 0, hs), li)); } }
    let mut pv = vec![f32::NAN; probes.len()];
    let pfile = opt("policy").map(|f| std::fs::File::create(f).unwrap());
    let vfile = opt("values").map(|f| std::fs::File::create(f).unwrap());
    let mut voff = vec![0u64; hmax + 2]; for h in 0..=hmax { voff[h + 1] = voff[h] + (lv.np * lv.cnt0[h]) as u64; }
    let mut off = vec![0u64; hmax + 2]; for h in 0..=hmax { off[h + 1] = off[h] + ((lv.np * lv.cnt0[h] + 3) / 4) as u64; }
    let gs = g as usize; let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let t0 = std::time::Instant::now();
    let (mut l1, mut l2): (Vec<f32>, Vec<f32>) = (vec![], vec![]);
    for hs in (0..=hmax).rev() {
        let n = lv.np * lv.cnt0[hs];
        let mut cur = vec![0.0f32; n]; let mut pol = vec![0u8; n];
        { let out = Ptr(cur.as_mut_ptr()); let pp = Ptr(pol.as_mut_ptr());
          let tasks: Vec<(usize, usize)> = (0..lv.np).flat_map(|p| (0..gs.pow(3)).map(move |c| (p, c))).collect();
          tasks.par_iter().for_each(|&(p, c)| {
            let f = &lv.freep[p]; let mut b = lv.walls[p]; let mut r = hs; let mut acc = 0; let mut x = c; let mut ok = true;
            // cell 0 is the slowest digit of the rank, so the prefix fixes cells 0, 1, 2
            let es = [x % gs, { x /= gs; x % gs }, { x /= gs; x % gs }];
            for k in 0..3 { let e = es[k]; if val(e) > r { ok = false; break; } acc += lv.pre(k, r, e as u64); b |= (e as u64) << (4 * f[k]); r -= val(e); }
            if ok { lv.rec(p, 3, b, r, hs, acc, &l1, &l2, &out, &pp); }
          }); }
        if let Some(f) = &pfile { let mut packed = vec![0u8; (n + 3) / 4]; for (i, &d) in pol.iter().enumerate() { packed[i / 4] |= d << (2 * (i % 4)); } f.write_all_at(&packed, off[hs]).unwrap(); }
        if let Some(f) = &vfile { let q: Vec<u8> = cur.par_iter().map(|&v| if v <= 0.0 { 0 } else { ((v * 255.0).round() as u8).max(1) }).collect(); f.write_all_at(&q, voff[hs]).unwrap(); }
        for (j, &(h, rk, _)) in probes.iter().enumerate() { if h == hs { pv[j] = cur[rk]; } }
        if hs % 64 == 0 { eprintln!("half-sum {hs} done, {:.0} s", t0.elapsed().as_secs_f64()); }
        if hs <= 2 && hs >= 1 { /* keep for the start value */ }
        if hs == 0 {
            // one spawn in an empty region: 2 with 0.9 (layer 1), 4 with 0.1 (layer 2); cur is layer 0, l1 is layer 1, l2 is layer 2
            let mut v = 0.0f64; for k in 0..10 { let y2 = lv.walls[0] | 1 << (4 * lv.freep[0][k]); let y4 = lv.walls[0] | 2 << (4 * lv.freep[0][k]);
                v += 0.9 * l1[lv.rank(y2, 0, 1)] as f64 + 0.1 * l2[lv.rank(y4, 0, 2)] as f64; }
            println!("G = {g}{}{}: {total} states, {:.0} s, value from an empty region (one random spawn, walls in the first two cells): {:.5}",
                if strict { ", strict" } else if safe { ", sliding, safe goal" } else { ", sliding" }, if score { ", score mode" } else { ", probability mode" }, t0.elapsed().as_secs_f64(), v / 10.0);
            if !strict {
                // the same start value for each placement of the two walls (columns of A and B in the second row)
                print!("  by wall columns (A, B):");
                for a in 0..4 { for b in 0..4 { if a == b { continue; } let p = lv.pidx[a][b]; let mut v = 0.0f64;
                    for k in 0..10 { let y2 = lv.walls[p] | 1 << (4 * lv.freep[p][k]); let y4 = lv.walls[p] | 2 << (4 * lv.freep[p][k]);
                        v += 0.9 * l1[p * lv.cnt0[1] + lv.rank(y2, p, 1)] as f64 + 0.1 * l2[p * lv.cnt0[2] + lv.rank(y4, p, 2)] as f64; }
                    print!(" ({a},{b}) {:.5}", v / 10.0); } }
                println!();
            }
        }
        l2 = l1; l1 = cur;
    }
    if !probes.is_empty() {
        let m = pv.iter().map(|&v| v as f64).sum::<f64>() / pv.len() as f64;
        println!("probes: {} boards, mean value {:.5}", pv.len(), m);
        let mut s: Vec<f32> = pv.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("   10th, 50th, 90th percentile: {:.4} {:.4} {:.4}", s[s.len() / 10], s[s.len() / 2], s[s.len() * 9 / 10]);
        if let Some(f) = opt("probeout") { std::fs::write(f, pv.iter().map(|v| format!("{v}\n")).collect::<String>()).unwrap(); }
    }
}
