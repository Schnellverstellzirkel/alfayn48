//! Score-mode solver of the sliding squeeze (MATH.md, Proposition 35). Same states, layers and policy file as
//! src/bin/sq3l.rs: the top row holds four given tiles, the walls 2^WA and 2^WB sit in the second row, the ten other
//! cells hold tiles below 2^G. The differences: every move is allowed, a move that stays in the table is worth its
//! reward plus the table value of what follows, and any other move (it moves the top row or makes a 2^G tile) is worth
//! its reward plus the network value of its afterstate. The value of a state is the exact expected score of the best
//! play under those exit values. The table depends on the real tiles of the frame, so each rung has its own table.
//!   sq3s G TOP WA WB WEIGHTS NET [policy FILE]          TOP = the top row as four hex digits, left to right (edcb)
//!   sq3s G TOP WA WB WEIGHTS NET selftest POLICY GAMES  play the policy and the network from an empty region; the
//!                                                       mean return of the policy must equal the solver's start value
use g2048::{board::*, net::Net, sqpol::SlidePol};
use rayon::prelude::*;
use std::os::unix::fs::FileExt;
struct Ptr<T>(*mut T);
unsafe impl<T> Sync for Ptr<T> {}
impl<T: Copy> Ptr<T> { #[inline(always)] fn set(&self, i: usize, v: T) { unsafe { *self.0.add(i) = v } } }
#[inline(always)] fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
/// the index of one game: see `L` of src/bin/sq3l.rs
struct L { g: u64, wa: u64, wb: u64, topn: u64, smax: usize, cnt0: Vec<usize>, pre: Vec<u32>, nr: usize, freep: Vec<[usize; 10]>, pidx: [[usize; 4]; 4], walls: Vec<u64> }
impl L {
    fn new(g: u64, topn: u64, wa: u64, wb: u64) -> Self {
        let gs = g as usize; let smax = 10usize << (g - 1); let nr = smax / 2 + 4;
        let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
        let mut cnt = vec![vec![0u64; nr]; 11]; cnt[10][0] = 1;
        for k in (0..10).rev() { for r in 0..nr { let mut c = 0; for e in 0..gs { if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } cnt[k][r] = c; } }
        let mut pre = vec![0u32; 10 * nr * 16];
        for k in 0..10 { for r in 0..nr { let mut c = 0u64; for e in 0..gs { pre[(k * nr + r) * 16 + e] = c as u32; if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } } }
        let mut order = vec![(0usize, 1usize)]; for a in 0..4 { for b in 0..4 { if a != b && (a, b) != (0, 1) { order.push((a, b)); } } }
        let mut freep = vec![]; let mut pidx = [[99usize; 4]; 4]; let mut walls = vec![];
        for (p, &(a, b)) in order.iter().enumerate() {
            pidx[a][b] = p; walls.push(topn | wa << (4 * (4 + a)) | wb << (4 * (4 + b)));
            let mut f = [0usize; 10]; let mut k = 0; for c in 4..16 { if c != 4 + a && c != 4 + b { f[k] = c; k += 1; } } freep.push(f);
        }
        L { g, wa, wb, topn, smax, cnt0: cnt[0].iter().map(|&c| c as usize).collect(), pre, nr, freep, pidx, walls }
    }
    #[inline(always)] fn pre(&self, k: usize, r: usize, e: u64) -> usize { unsafe { *self.pre.get_unchecked((k * self.nr + r) * 16 + e as usize) as usize } }
    /// placement of the walls if the board is a state of the game: top row in place, both walls in the second row,
    /// the ten other cells below 2^G
    #[inline(always)] fn inside(&self, y: u64) -> Option<usize> {
        if y & 0xFFFF != self.topn { return None; }
        if (4..16).filter(|&c| nib(y, c) >= self.g).count() != 2 { return None; }
        let (mut a, mut b) = (9, 9); for c in 0..4 { let e = nib(y, 4 + c); if e == self.wa { a = c; } else if e == self.wb { b = c; } }
        if a == 9 || b == 9 { None } else { Some(self.pidx[a][b]) }
    }
    fn rank(&self, y: u64, p: usize, hs: usize) -> usize {
        let f = &self.freep[p]; let mut r = hs; let mut acc = 0;
        for k in 0..10 { let e = nib(y, f[k]); acc += self.pre(k, r, e); if e > 0 { r -= 1 << (e - 1); } }
        acc
    }
    /// value of an afterstate of the game (half-sum hs): the average over the spawns, from the layers hs + 1 and hs + 2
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
}
struct S<'a> { lv: L, t: &'a Tables, net: &'a Net }
impl<'a> S<'a> {
    #[inline(always)] fn best(&self, b: u64, hs: usize, l1: &[f32], l2: &[f32]) -> (f32, u8) {
        let mut bv = 0.0f32; let mut bd = 4u8;
        for d in 0..4 {
            let (y, r) = self.t.mv(b, d); if y == b { continue; }
            let v = r as f32 + match self.lv.inside(y) { Some(p) => self.lv.after(y, p, hs, l1, l2), None => self.net.v(y) };
            if bd == 4 || v > bv { bv = v; bd = d as u8; }
        }
        (bv, bd)
    }
    #[allow(clippy::too_many_arguments)]
    fn rec(&self, p: usize, k: usize, b: u64, r: usize, hs: usize, acc: usize, l1: &[f32], l2: &[f32], out: &Ptr<f32>, pol: &Ptr<u8>) {
        let lv = &self.lv; let f = &lv.freep[p]; let cap = 1usize << (lv.g - 2);
        if k == 10 { if r != 0 { return; } let i = p * lv.cnt0[hs] + acc; let (v, d) = self.best(b, hs, l1, l2); out.set(i, v); pol.set(i, d & 3); return; }
        if r > (10 - k) * cap { return; }
        self.rec(p, k + 1, b, r, hs, acc, l1, l2, out, pol);
        for e in 1..lv.g { let v = 1usize << (e - 1); if v > r { break; } self.rec(p, k + 1, b | (e << (4 * f[k])), r - v, hs, acc + lv.pre(k, r, e), l1, l2, out, pol); }
    }
    /// the network's own estimate of a state: the best reward plus afterstate value
    fn netbest(&self, b: u64) -> Option<(f32, u64, u32)> {
        let mut best: Option<(f32, u64, u32)> = None;
        for d in 0..4 { let (y, r) = self.t.mv(b, d); if y == b { continue; } let v = r as f32 + self.net.v(y); if best.is_none_or(|x| v > x.0) { best = Some((v, y, r)); } }
        best
    }
}
/// real spawn rule with exact 0.9 / 0.1 (the top row is full)
fn spawn_free(b: u64, rng: &mut Rng) -> u64 {
    let e: Vec<usize> = (4..16).filter(|&c| nib(b, c) == 0).collect();
    let c = e[rng.below(e.len() as u32) as usize]; let tile = if rng.below(10) == 0 { 2u64 } else { 1 };
    b | (tile << (4 * c))
}
fn selftest(s: &S, top: [u64; 4], a: &[String]) {
    let lv = &s.lv; let games: u64 = a[9].parse().unwrap();
    let pol = SlidePol::new(lv.g, top, lv.wa, lv.wb, &a[8]);
    // return of one game inside the table: rewards of the moves that stay in the table, then reward + network value of the exit
    let res: Vec<[f64; 4]> = (0..games).into_par_iter().map(|gi| {
        let mut out = [0.0f64; 4];
        for arm in 0..2 {
            let mut rng = Rng(0x1234_5678 ^ (gi * 0x9E3779B97F4A7C15)); let mut b = spawn_free(lv.walls[0], &mut rng); let mut tot = 0.0f64; let mut n = 0u32;
            loop {
                let (y, r) = if arm == 0 { s.t.mv(b, pol.lookup_at(b, lv.wa, lv.wb).unwrap()) } else { match s.netbest(b) { Some((_, y, r)) => (y, r), None => (b, 0) } };
                if y == b { break; }
                tot += r as f64; n += 1;
                if lv.inside(y).is_none() { tot += s.net.v(y) as f64; break; }
                b = spawn_free(y, &mut rng);
            }
            out[2 * arm] = tot; out[2 * arm + 1] = n as f64;
        }
        out
    }).collect();
    let n = games as f64; let mean = |k: usize| res.iter().map(|r| r[k]).sum::<f64>() / n;
    let se = |k: usize| { let m = mean(k); (res.iter().map(|r| (r[k] - m).powi(2)).sum::<f64>() / n / n).sqrt() };
    let diff: Vec<f64> = res.iter().map(|r| r[0] - r[2]).collect(); let dm = diff.iter().sum::<f64>() / n; let ds = (diff.iter().map(|d| (d - dm).powi(2)).sum::<f64>() / n / n).sqrt();
    println!("{games} games from an empty region (walls in the first two cells), return = rewards in the table + network value of the exit:");
    println!("  stored policy: {:.1} (se {:.1}), {:.1} moves | network 1-ply: {:.1} (se {:.1}), {:.1} moves | policy - network {:+.1} (se {:.1})", mean(0), se(0), mean(1), mean(2), se(2), mean(3), dm, ds);
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap();
    let top: Vec<u64> = a[2].chars().map(|c| c.to_digit(16).unwrap() as u64).collect(); assert_eq!(top.len(), 4);
    let topn = top[0] | top[1] << 4 | top[2] << 8 | top[3] << 12;
    let (wa, wb): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); assert!(wa > wb && wb >= g && top.iter().all(|&e| e > wa));
    let net = Net::load(&a[5], &a[6]); let t = Tables::new();
    let s = S { lv: L::new(g, topn, wa, wb), t: &t, net: &net };
    if a.len() > 7 && a[7] == "selftest" { selftest(&s, [top[0], top[1], top[2], top[3]], &a); return; }
    let opt = |name: &str| a.iter().position(|s| s == name).map(|i| a[i + 1].clone());
    let lv = &s.lv; let hmax = lv.smax / 2; let np = 12;
    let total: usize = (0..=hmax).map(|h| lv.cnt0[h]).sum::<usize>() * np;
    eprintln!("G = {g}, top row {}, walls 2^{wa} 2^{wb}, score mode: {total} states, largest layer {} states", a[2], (0..=hmax).map(|h| lv.cnt0[h]).max().unwrap() * np);
    let pfile = opt("policy").map(|f| std::fs::File::create(f).unwrap());
    let mut off = vec![0u64; hmax + 2]; for h in 0..=hmax { off[h + 1] = off[h] + ((np * lv.cnt0[h] + 3) / 4) as u64; }
    let gs = g as usize; let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let t0 = std::time::Instant::now();
    let (mut l1, mut l2): (Vec<f32>, Vec<f32>) = (vec![], vec![]);
    let mut down = [0u64; 5];   // how many states choose each direction (4 = no move)
    for hs in (0..=hmax).rev() {
        let n = np * lv.cnt0[hs];
        let mut cur = vec![0.0f32; n]; let mut pol = vec![0u8; n];
        { let out = Ptr(cur.as_mut_ptr()); let pp = Ptr(pol.as_mut_ptr());
          let tasks: Vec<(usize, usize)> = (0..np).flat_map(|p| (0..gs.pow(3)).map(move |c| (p, c))).collect();
          tasks.par_iter().for_each(|&(p, c)| {
            let f = &lv.freep[p]; let mut b = lv.walls[p]; let mut r = hs; let mut acc = 0; let mut x = c; let mut ok = true;
            let es = [x % gs, { x /= gs; x % gs }, { x /= gs; x % gs }];
            for k in 0..3 { let e = es[k]; if val(e) > r { ok = false; break; } acc += lv.pre(k, r, e as u64); b |= (e as u64) << (4 * f[k]); r -= val(e); }
            if ok { s.rec(p, 3, b, r, hs, acc, &l1, &l2, &out, &pp); }
          }); }
        for d in 0..4u8 { down[d as usize] += pol.par_iter().filter(|&&x| x == d).count() as u64; }
        if let Some(f) = &pfile { let mut packed = vec![0u8; (n + 3) / 4]; for (i, &d) in pol.iter().enumerate() { packed[i / 4] |= d << (2 * (i % 4)); } f.write_all_at(&packed, off[hs]).unwrap(); }
        if hs % 64 == 0 { eprintln!("half-sum {hs} done, {:.0} s", t0.elapsed().as_secs_f64()); }
        if hs == 0 {
            println!("G = {g}, top row {}, walls 2^{wa} 2^{wb}, score mode with the network {}: {total} states, {:.0} s", a[2], a[5], t0.elapsed().as_secs_f64());
            println!("  share of the states by stored direction (0..3 of Tables::mv): {:.4} {:.4} {:.4} {:.4}", down[0] as f64 / total as f64, down[1] as f64 / total as f64, down[2] as f64 / total as f64, down[3] as f64 / total as f64);
            println!("  value from an empty region (one random spawn) by wall columns (A, B), table and network 1-ply estimate:");
            for a in 0..4 { for b in 0..4 { if a == b { continue; } let p = lv.pidx[a][b]; let (mut v, mut w) = (0.0f64, 0.0f64);
                for k in 0..10 { let y2 = lv.walls[p] | 1 << (4 * lv.freep[p][k]); let y4 = lv.walls[p] | 2 << (4 * lv.freep[p][k]);
                    v += 0.9 * l1[p * lv.cnt0[1] + lv.rank(y2, p, 1)] as f64 + 0.1 * l2[p * lv.cnt0[2] + lv.rank(y4, p, 2)] as f64;
                    w += 0.9 * s.netbest(y2).map_or(0.0, |x| x.0) as f64 + 0.1 * s.netbest(y4).map_or(0.0, |x| x.0) as f64; }
                println!("    ({a},{b}) {:.1} {:.1}", v / 10.0, w / 10.0); } }
        }
        l2 = l1; l1 = cur;
    }
}
