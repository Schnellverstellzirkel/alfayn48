//! Chained solver of the sliding squeeze (MATH.md, "Chained tables"). Same game, layers and files as src/bin/sq3l.rs in
//! probability mode, with one change: a goal tile is not worth 1. The game has the top row 2^14 .. 2^11 and the walls
//! A = 2^(G+2) and B = 2^G. After a move that makes a second 2^G tile and the spawn, the player merges it with B. The
//! board is then a state of the next game (walls 2^(G+2) and 2^(G+1), free tiles of at most 2^G) and is worth the value
//! of the next table. So the value of a state is the probability of winning the NEXT game, by the best play in this
//! game, the best merging move and the stored play of the next table. A goal tile that no move can merge with B is a loss.
//!   sq3c G NEXT.val [policy FILE] [values FILE]     NEXT.val = values file of the game G + 1 (sq3l or sq3c)
//!   sq3c G NEXT.val evalpol FILE                    the value of a given policy of this game (for example the policy of
//!                                                   sq3l, which only wants its goal tile) under the same chained goal
//!   sq3c G selftest POLICY NEXT.pol NEXT.val GAMES  play both tables, the win rate must equal the solver's start value
use g2048::{board::*, sqpol::{safe_goal, SlidePol}};
use rayon::prelude::*;
use std::os::unix::fs::FileExt;
struct Ptr<T>(*mut T);
unsafe impl<T> Sync for Ptr<T> {}
impl<T: Copy> Ptr<T> { #[inline(always)] fn set(&self, i: usize, v: T) { unsafe { *self.0.add(i) = v } } }
#[inline(always)] fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
const TOP: [u64; 4] = [14, 13, 12, 11];
const TOPN: u64 = 14 | 13 << 4 | 12 << 8 | 11 << 12;
/// the index of one game: see `L` of src/bin/sq3l.rs
struct L { g: u64, wa: u64, wb: u64, smax: usize, cnt0: Vec<usize>, pre: Vec<u32>, nr: usize, freep: Vec<[usize; 10]>, pidx: [[usize; 4]; 4], walls: Vec<u64> }
impl L {
    fn new(g: u64, wa: u64, wb: u64) -> Self {
        let gs = g as usize; let smax = 10usize << (g - 1); let nr = smax / 2 + 4;
        let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
        let mut cnt = vec![vec![0u64; nr]; 11]; cnt[10][0] = 1;
        for k in (0..10).rev() { for r in 0..nr { let mut c = 0; for e in 0..gs { if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } cnt[k][r] = c; } }
        let mut pre = vec![0u32; 10 * nr * 16];
        for k in 0..10 { for r in 0..nr { let mut c = 0u64; for e in 0..gs { pre[(k * nr + r) * 16 + e] = c as u32; if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } } }
        let mut order = vec![(0usize, 1usize)]; for a in 0..4 { for b in 0..4 { if a != b && (a, b) != (0, 1) { order.push((a, b)); } } }
        let mut freep = vec![]; let mut pidx = [[99usize; 4]; 4]; let mut walls = vec![];
        for (p, &(a, b)) in order.iter().enumerate() {
            pidx[a][b] = p; walls.push(TOPN | wa << (4 * (4 + a)) | wb << (4 * (4 + b)));
            let mut f = [0usize; 10]; let mut k = 0; for c in 4..16 { if c != 4 + a && c != 4 + b { f[k] = c; k += 1; } } freep.push(f);
        }
        L { g, wa, wb, smax, cnt0: cnt[0].iter().map(|&c| c as usize).collect(), pre, nr, freep, pidx, walls }
    }
    #[inline(always)] fn pre(&self, k: usize, r: usize, e: u64) -> usize { unsafe { *self.pre.get_unchecked((k * self.nr + r) * 16 + e as usize) as usize } }
    /// placement of the walls if the top row is in place and both walls sit in the second row
    #[inline(always)] fn place(&self, y: u64) -> Option<usize> {
        if y & 0xFFFF != TOPN { return None; }
        let (mut a, mut b) = (9, 9); for c in 0..4 { let e = nib(y, 4 + c); if e == self.wa { a = c; } else if e == self.wb { b = c; } }
        if a == 9 || b == 9 { None } else { Some(self.pidx[a][b]) }
    }
    fn rank(&self, y: u64, p: usize, hs: usize) -> usize {
        let f = &self.freep[p]; let mut r = hs; let mut acc = 0;
        for k in 0..10 { let e = nib(y, f[k]); acc += self.pre(k, r, e); if e > 0 { r -= 1 << (e - 1); } }
        acc
    }
    /// value of an afterstate of the game (half-sum hs): the average over the spawns, from the layers hs + 1 and hs + 2
    #[inline(always)] fn after<T: Copy + Into<f32>>(&self, y: u64, p: usize, hs: usize, l1: &[T], l2: &[T]) -> f32 {
        let f = &self.freep[p]; let mut e = [0u64; 10]; let mut r = [0usize; 10]; let mut suf = [0usize; 11];
        let mut rr = hs; for k in 0..10 { e[k] = nib(y, f[k]); r[k] = rr; if e[k] > 0 { rr -= 1 << (e[k] - 1); } }
        for k in (0..10).rev() { suf[k] = suf[k + 1] + self.pre(k, r[k], e[k]); }
        let (o1, o2) = (p * self.cnt0[hs + 1], p * self.cnt0[hs + 2]);
        let (mut p1, mut p2) = (0usize, 0usize); let mut v = 0.0f64; let mut ne = 0;
        for k in 0..10 {
            if e[k] == 0 {
                ne += 1;
                let i1 = o1 + p1 + self.pre(k, r[k] + 1, 1) + suf[k + 1]; let i2 = o2 + p2 + self.pre(k, r[k] + 2, 2) + suf[k + 1];
                let (a, b): (f32, f32) = (unsafe { *l1.get_unchecked(i1) }.into(), unsafe { *l2.get_unchecked(i2) }.into());
                v += 0.9 * a as f64 + 0.1 * b as f64;
            }
            p1 += self.pre(k, r[k] + 1, e[k]); p2 += self.pre(k, r[k] + 2, e[k]);
        }
        (v / ne as f64) as f32
    }
}
struct S<'a> { lv: L, nx: L, gh: usize, t: &'a Tables }
impl<'a> S<'a> {
    #[inline(always)] fn goal(&self, y: u64) -> bool { (4..16).filter(|&c| nib(y, c) >= self.lv.g).count() >= 3 }
    /// value of a goal afterstate (half-sum hs with the goal tile): spawn, the best merging move, the next table.
    /// nl = the layers hs - gh + 2, + 3, + 4 of the next game, 1 byte per state.
    fn terminal(&self, y: u64, hs: usize, nl: &[Vec<u8>; 3]) -> f32 {
        let mut v = 0.0f64; let mut ne = 0;
        for c in 4..16 { if nib(y, c) != 0 { continue; } ne += 1;
            for (s, w) in [(1usize, 0.9f64), (2, 0.1)] {
                let b = y | (s as u64) << (4 * c); let mut best = 0.0f32;
                for d in 0..4 { let z = self.t.mv(b, d).0; if z == b { continue; }
                    let Some(p) = self.nx.place(z) else { continue };
                    let q = self.nx.after(z, p, hs + s - self.gh, &nl[s - 1], &nl[s]); if q > best { best = q; } }
                v += w * best as f64;
            } }
        (v / (255.0 * ne as f64)) as f32
    }
    #[inline(always)] fn best(&self, b: u64, hs: usize, l1: &[f32], l2: &[f32], nl: &[Vec<u8>; 3]) -> (f32, u8) {
        let mut bv = 0.0f32; let mut bd = 4u8;
        for d in 0..4 {
            let (y, _) = self.t.mv(b, d); if y == b { continue; }
            let Some(p) = self.lv.place(y) else { continue };
            let v = if self.goal(y) { self.terminal(y, hs, nl) } else { self.lv.after(y, p, hs, l1, l2) };
            if bd == 4 || v > bv { bv = v; bd = d as u8; }
        }
        (bv, bd)
    }
    /// value of the move d (0 if it is not a move of the game)
    #[inline(always)] fn fixed(&self, b: u64, d: usize, hs: usize, l1: &[f32], l2: &[f32], nl: &[Vec<u8>; 3]) -> f32 {
        let (y, _) = self.t.mv(b, d); if y == b { return 0.0; }
        let Some(p) = self.lv.place(y) else { return 0.0 };
        if self.goal(y) { self.terminal(y, hs, nl) } else { self.lv.after(y, p, hs, l1, l2) }
    }
    /// fx: the packed policy layer to evaluate (empty: take the best move)
    #[allow(clippy::too_many_arguments)]
    fn rec(&self, p: usize, k: usize, b: u64, r: usize, hs: usize, acc: usize, l1: &[f32], l2: &[f32], nl: &[Vec<u8>; 3], fx: &[u8], out: &Ptr<f32>, pol: &Ptr<u8>) {
        let lv = &self.lv; let f = &lv.freep[p]; let cap = 1usize << (lv.g - 2);
        if k == 10 { if r != 0 { return; } let i = p * lv.cnt0[hs] + acc;
            let (v, d) = if fx.is_empty() { self.best(b, hs, l1, l2, nl) } else { let d = (fx[i / 4] >> (2 * (i % 4))) & 3; (self.fixed(b, d as usize, hs, l1, l2, nl), d) };
            out.set(i, v); pol.set(i, d & 3); return; }
        if r > (10 - k) * cap { return; }
        self.rec(p, k + 1, b, r, hs, acc, l1, l2, nl, fx, out, pol);
        for e in 1..lv.g { let v = 1usize << (e - 1); if v > r { break; } self.rec(p, k + 1, b | (e << (4 * f[k])), r - v, hs, acc + lv.pre(k, r, e), l1, l2, nl, fx, out, pol); }
    }
}
/// real spawn rule with exact 0.9 / 0.1 (the top row is full)
fn spawn_free(b: u64, rng: &mut Rng) -> u64 {
    let e: Vec<usize> = (4..16).filter(|&c| nib(b, c) == 0).collect();
    let c = e[rng.below(e.len() as u32) as usize]; let tile = if rng.below(10) == 0 { 2u64 } else { 1 };
    b | (tile << (4 * c))
}
fn selftest(g: u64, a: &[String]) {
    let t = Tables::new(); let (wa, wb) = (g + 2, g); let games: u64 = a[6].parse().unwrap();
    let pol = SlidePol::new(g, TOP, wa, wb, &a[3]); let nx = SlidePol::new(g + 1, TOP, wa, wb + 1, &a[4]).with_values(&a[5]);
    let walls = |y: u64, a: u64, b: u64| y & 0xFFFF == TOPN && (4..8).any(|c| nib(y, c) == a) && (4..8).any(|c| nib(y, c) == b);
    // outcome: 0 lost in this game, 1 goal tile that cannot be merged, 2 lost in the next game, 3 won
    let res: Vec<u8> = (0..games).into_par_iter().map(|gi| {
        let mut rng = Rng(0x1234_5678 ^ (gi * 0x9E3779B97F4A7C15)); let mut b = spawn_free(TOPN | wa << 16 | wb << 20, &mut rng);
        loop {
            let y = t.mv(b, pol.lookup_at(b, wa, wb).unwrap()).0; if y == b || !walls(y, wa, wb) { return 0; }
            b = spawn_free(y, &mut rng);
            if (4..16).filter(|&c| nib(y, c) >= g).count() >= 3 { break; }
        }
        let mut best: Option<(f32, u64)> = None;
        for d in 0..4 { let z = t.mv(b, d).0; if z == b || z & 0xFFFF != TOPN { continue; } if let Some(q) = nx.after_at(z, wa, wb + 1) { if best.is_none_or(|x| q > x.0) { best = Some((q, z)); } } }
        let Some((_, z)) = best else { return 1 }; b = spawn_free(z, &mut rng);
        loop {
            let y = t.mv(b, nx.lookup_at(b, wa, wb + 1).unwrap()).0; if y == b || !walls(y, wa, wb + 1) { return 2; }
            if (4..16).filter(|&c| nib(y, c) > g).count() >= 3 { return if safe_goal(y, TOPN, wa, wb + 1, g + 1) { 3 } else { 2 }; }
            b = spawn_free(y, &mut rng);
        }
    }).collect();
    let n = games as f64; let k = |o: u8| res.iter().filter(|&&r| r == o).count() as f64 / n;
    let p = k(3);
    println!("G = {g} chained into G = {}: {games} games from an empty region, won {:.5} (se {:.5}); lost in this game {:.5}, goal tile not merged {:.5}, lost in the next game {:.5}",
        g + 1, p, (p * (1.0 - p) / n).sqrt(), k(0), k(1), k(2));
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap();
    if a[2] == "selftest" { selftest(g, &a); return; }
    let t = Tables::new();
    let opt = |name: &str| a.iter().position(|s| s == name).map(|i| a[i + 1].clone());
    let s = S { lv: L::new(g, g + 2, g), nx: L::new(g + 1, g + 2, g + 1), gh: 1 << (g - 1), t: &t };
    let (lv, nx) = (&s.lv, &s.nx);
    let hmax = lv.smax / 2; let np = 12;
    let total: usize = (0..=hmax).map(|h| lv.cnt0[h]).sum::<usize>() * np;
    eprintln!("G = {g} chained into G = {}, {total} states, largest layer {} states", g + 1, (0..=hmax).map(|h| lv.cnt0[h]).max().unwrap() * np);
    let nfile = std::fs::File::open(&a[2]).unwrap();
    let nh = nx.smax / 2; let mut noff = vec![0u64; nh + 2]; for h in 0..=nh { noff[h + 1] = noff[h] + (np * nx.cnt0[h]) as u64; }
    assert_eq!(nfile.metadata().unwrap().len(), noff[nh + 1], "the next values file does not fit G = {}", g + 1);
    let load = |h: usize| -> Vec<u8> { let mut v = vec![0u8; np * nx.cnt0[h]]; nfile.read_exact_at(&mut v, noff[h]).unwrap(); v };
    let pfile = opt("policy").map(|f| std::fs::File::create(f).unwrap());
    let vfile = opt("values").map(|f| std::fs::File::create(f).unwrap());
    let efile = opt("evalpol").map(|f| std::fs::File::open(f).unwrap());
    let mut voff = vec![0u64; hmax + 2]; for h in 0..=hmax { voff[h + 1] = voff[h] + (np * lv.cnt0[h]) as u64; }
    let mut off = vec![0u64; hmax + 2]; for h in 0..=hmax { off[h + 1] = off[h] + ((np * lv.cnt0[h] + 3) / 4) as u64; }
    let gs = g as usize; let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let t0 = std::time::Instant::now();
    let (mut l1, mut l2): (Vec<f32>, Vec<f32>) = (vec![], vec![]);
    let mut nl: [Vec<u8>; 3] = [vec![], vec![], vec![]]; let mut have = false;
    for hs in (0..=hmax).rev() {
        // a goal tile needs half-sum gh in the free cells
        if hs >= s.gh { let base = hs - s.gh + 2;
            if have { let [x0, x1, _] = std::mem::take(&mut nl); nl = [load(base), x0, x1]; } else { nl = [load(base), load(base + 1), load(base + 2)]; have = true; } }
        let n = np * lv.cnt0[hs];
        let mut cur = vec![0.0f32; n]; let mut pol = vec![0u8; n];
        let fx: Vec<u8> = match &efile { Some(f) => { let mut v = vec![0u8; (n + 3) / 4]; f.read_exact_at(&mut v, off[hs]).unwrap(); v } None => vec![] };
        { let out = Ptr(cur.as_mut_ptr()); let pp = Ptr(pol.as_mut_ptr());
          let tasks: Vec<(usize, usize)> = (0..np).flat_map(|p| (0..gs.pow(3)).map(move |c| (p, c))).collect();
          tasks.par_iter().for_each(|&(p, c)| {
            let f = &lv.freep[p]; let mut b = lv.walls[p]; let mut r = hs; let mut acc = 0; let mut x = c; let mut ok = true;
            let es = [x % gs, { x /= gs; x % gs }, { x /= gs; x % gs }];
            for k in 0..3 { let e = es[k]; if val(e) > r { ok = false; break; } acc += lv.pre(k, r, e as u64); b |= (e as u64) << (4 * f[k]); r -= val(e); }
            if ok { s.rec(p, 3, b, r, hs, acc, &l1, &l2, &nl, &fx, &out, &pp); }
          }); }
        if let Some(f) = &pfile { let mut packed = vec![0u8; (n + 3) / 4]; for (i, &d) in pol.iter().enumerate() { packed[i / 4] |= d << (2 * (i % 4)); } f.write_all_at(&packed, off[hs]).unwrap(); }
        if let Some(f) = &vfile { let q: Vec<u8> = cur.par_iter().map(|&v| if v <= 0.0 { 0 } else { ((v * 255.0).round() as u8).max(1) }).collect(); f.write_all_at(&q, voff[hs]).unwrap(); }
        if hs % 64 == 0 { eprintln!("half-sum {hs} done, {:.0} s", t0.elapsed().as_secs_f64()); }
        if hs == 0 {
            println!("G = {g} chained into G = {}{}: {total} states, {:.0} s, value from an empty region (one random spawn) by wall columns (A, B):", g + 1, match opt("evalpol") { Some(f) => format!(", value of the policy {f}"), None => String::new() }, t0.elapsed().as_secs_f64());
            for a in 0..4 { for b in 0..4 { if a == b { continue; } let p = lv.pidx[a][b]; let mut v = 0.0f64;
                for k in 0..10 { let y2 = lv.walls[p] | 1 << (4 * lv.freep[p][k]); let y4 = lv.walls[p] | 2 << (4 * lv.freep[p][k]);
                    v += 0.9 * l1[p * lv.cnt0[1] + lv.rank(y2, p, 1)] as f64 + 0.1 * l2[p * lv.cnt0[2] + lv.rank(y4, p, 2)] as f64; }
                print!(" ({a},{b}) {:.5}", v / 10.0); } }
            println!();
        }
        l2 = l1; l1 = cur;
    }
}
