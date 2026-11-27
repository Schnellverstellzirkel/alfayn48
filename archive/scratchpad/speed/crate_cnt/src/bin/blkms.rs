//! blkms (Lean agent, 2026-11-24): the multi-scale solve of the real game through the chained gap shift (THEORY 9.95).
//! blkms G TARGET SMIN SCAP DUP ARRFILE DOWN [--lmax L] [--slack S] [--hcap H] [--exact] [--surv]
//! ARRFILE: chain boards (u64, as blkud --arrout writes). Every exponent is lowered by DOWN, so the top scale has threshold G,
//! target TARGET, tile sums SMIN to SCAP, and a board with two tiles of 2^DUP or more counts as won (0 = off).
//! Scale L (L = 0 .. lmax) is the same design with every chain exponent L lower: threshold G - L, target TARGET - L, tile sums
//! SMIN/2^L to SCAP/2^L + slack. A state of scale L < lmax has no gap when every level 1 .. G-L-1 is present among its free tiles;
//! only those are stored (ngrank). A state with a gap is read through the gap shift (j = the lowest missing level, every tile
//! above j, chain tiles included, one exponent lower) at scale L + 1, recursively; scale lmax stores every state. A gap state
//! with no legal move is 0. --surv: the shifted value is capped by a 1-ply survival bound of the real board.
//! --exact: also solves the top scale exactly (every state stored) and compares: mean and max |W - V| on the no-gap states,
//! and the share of top states (all, and no-gap) where the 1-ply move over W-children is an exact move.
use g2048::{blkt::fsym, blku::*, board::Tables, ngrank::NgRank};
use rayon::prelude::*;
use std::arch::x86_64::_pdep_u64;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const LOW: u64 = 0x1111_1111_1111_1111;
#[inline(always)] fn has(b: u64, v: u64) -> bool { let z = b ^ (v * LOW); let y = z | (z >> 1) | (z >> 2) | (z >> 3); (!y & LOW) != 0 }
/// the gap image of b at threshold g (None = no gap)
#[inline(always)] fn shift(b: u64, g: usize) -> Option<u64> {
    let mut pres = 0u32; for i in 0..16 { let e = ((b >> (4 * i)) & 15) as usize; if e >= 1 && e < g { pres |= 1 << (e - 1); } }
    let full = (1u32 << (g - 1)) - 1; if pres & full == full { return None; }
    let j = (1..g).find(|&j| pres & (1 << (j - 1)) == 0).unwrap() as u64;
    let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } Some(o) }

struct Scale { u: Uni, g: usize, target: u64, dup: u64, smin: u64, smax: u64, full: bool, ng: Vec<std::sync::Arc<NgRank>>, v: Vec<Vec<Vec<f32>>> }
struct Ctx<'a> { sc: &'a [Scale], tb: &'a Tables, surv: bool, miss: &'a [AtomicU64], reads: &'a [AtomicU64] }
impl<'a> Ctx<'a> {
    fn alive(&self, b: u64) -> bool { (0..4).any(|d| self.tb.mv(b, d).0 != b) }
    /// value of a state (after the spawn) of scale l
    fn value(&self, l: usize, b: u64) -> f32 { let sc = &self.sc[l];
        let Some((_s, f, h, j, c, _t)) = sc.u.locate(b) else { if l > 0 { self.miss[l].fetch_add(1, Relaxed); } return 0.0 };
        let fam = &sc.u.fams[f]; let nl = fam.nl; let vf = &sc.v[f][h];
        if sc.full { return vf[fam.x.rank(h, c) * nl + j]; }
        match sc.ng[f].rank(h, c) { Some(k) => vf[k * nl + j], None => { if !self.alive(b) { return 0.0; }
            let img = shift(b, sc.g).unwrap(); self.reads[l + 1].fetch_add(1, Relaxed); let w = self.value(l + 1, img);
            if self.surv { w.min(self.surv1(l, b)) } else { w } } } }
    /// 1-ply survival bound: the best move's chance that the board after the spawn can still move (a win counts 1)
    fn surv1(&self, l: usize, b: u64) -> f32 { let sc = &self.sc[l]; let mut best = 0f32;
        for d in 0..4 { let (b2, _) = self.tb.mv(b, d); if b2 == b { continue; }
            if has(b2, sc.target) || (sc.dup > 0 && doubled_t(b2, sc.dup, sc.target)) { return 1.0; }
            let (mut s, mut ne) = (0f32, 0); for i in 0..16 { if (b2 >> (4 * i)) & 15 != 0 { continue; } ne += 1;
                if self.alive(b2 | 1 << (4 * i)) { s += 0.9; } if self.alive(b2 | 2 << (4 * i)) { s += 0.1; } }
            let v = if ne > 0 { s / ne as f32 } else { 0.0 }; if v > best { best = v; } } best }
    fn qv(&self, l: usize, b: u64, d: usize) -> f32 { let sc = &self.sc[l]; let (b2, _) = self.tb.mv(b, d); if b2 == b { return -1.0; }
        if has(b2, sc.target) || (sc.dup > 0 && doubled_t(b2, sc.dup, sc.target)) { return 1.0; }
        let (mut s, mut ne) = (0f32, 0); for i in 0..16 { if (b2 >> (4 * i)) & 15 != 0 { continue; } ne += 1;
            s += 0.9 * self.value(l, b2 | 1 << (4 * i)) + 0.1 * self.value(l, b2 | 2 << (4 * i)); }
        if ne > 0 { s / ne as f32 } else { 0.0 } }
    fn best(&self, l: usize, b: u64) -> f32 { (0..4).map(|d| self.qv(l, b, d)).fold(0f32, f32::max) }
}
/// solve scale l in place (the scales below it are solved)
fn solve(sc: &mut [Scale], l: usize, tb: &Tables, surv: bool, miss: &[AtomicU64], reads: &[AtomicU64]) {
    let t0 = std::time::Instant::now(); let nf = sc[l].u.fams.len(); let mut done = 0u64;
    for f in 0..nf { let hm = sc[l].u.fams[f].x.hmax; sc[l].v[f] = vec![Vec::new(); hm + 3]; }
    let mut s = sc[l].smax; if s % 2 == 1 { s -= 1; }
    while s >= sc[l].smin {
        for f in 0..nf { let Some(h) = sc[l].u.layer(f, s) else { continue };
            let vals: Vec<f32> = { let ctx = Ctx { sc: &*sc, tb, surv, miss, reads }; let me = &sc[l]; let fam = &me.u.fams[f]; let nl = fam.nl;
                let n = if me.full { fam.x.len(h) } else { me.ng[f].len(h) };
                (0..n).into_par_iter().flat_map_iter(|k| { let c = if me.full { fam.x.unrank(h, k) } else { me.ng[f].unrank(h, k) };
                    let ctx = &ctx; (0..nl).map(move |j| { let b = unsafe { _pdep_u64(c, fam.x.fm[j]) } | fam.arr[j]; ctx.best(l, b) }) }).collect() };
            done += vals.len() as u64; sc[l].v[f][h] = vals; }
        if s < 2 { break; } s -= 2; }
    println!("scale {l} (G {}, target {}, tile sums {} to {}, {}): {} values in {:.0} s", sc[l].g, sc[l].target, sc[l].smin, sc[l].smax, if sc[l].full { "every state" } else { "no-gap states" }, done, t0.elapsed().as_secs_f64());
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let p = |i: usize| -> u64 { a[i].parse().unwrap() };
    let (g, target, smin, scap, dup) = (p(1) as usize, p(2), p(3), p(4), p(5)); let down = p(7);
    let opt = |n: &str| a.iter().position(|s| s == n).map(|i| a[i + 1].parse::<u64>().unwrap());
    let lmax = opt("--lmax").unwrap_or(1) as usize; let slack = opt("--slack").unwrap_or(0); let hcap0 = opt("--hcap").map(|x| x as usize);
    let exact = a.iter().any(|s| s == "--exact"); let surv = a.iter().any(|s| s == "--surv");
    let raw: Vec<u64> = std::fs::read(&a[6]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let low = |x: u64, k: u64| -> u64 { let mut o = 0; for i in 0..16 { let e = (x >> (4 * i)) & 15; if e > 0 { assert!(e > k); o |= (e - k) << (4 * i); } } o };
    let arrs0: Vec<u64> = { let mut v: Vec<u64> = raw.iter().map(|&x| canon_arr(low(x, down))).collect(); v.sort(); v.dedup(); v };
    let tb = Tables::new(); let mut cache: std::collections::HashMap<(usize, usize, usize), std::sync::Arc<NgRank>> = Default::default();
    let mk = |l: usize, full: bool, cache: &mut std::collections::HashMap<(usize, usize, usize), std::sync::Arc<NgRank>>| -> Scale {
        let gl = g - l; let arrs: Vec<u64> = { let mut v: Vec<u64> = arrs0.iter().map(|&x| canon_arr(low(x, l as u64))).collect(); v.sort(); v.dedup(); v };
        let hc = match hcap0 { Some(h) => if l == 0 { h } else { (h >> l) + 32 }, None => (1usize << (gl - 1)) + 32 };
        let mut u = Uni::new(gl, target - l as u64, hc, &arrs); let sm = (smin >> l) & !1; let sx = if l == 0 { scap } else { (scap >> l) + slack }; u.scap = sx;
        let smax = u.fams.iter().map(|f| f.cs + 2 * hc.min(f.x.hmax) as u64).max().unwrap().min(sx);
        let ng = u.fams.iter().map(|f| { let key = (f.x.n, gl, hc.min(f.x.hmax)); cache.entry(key).or_insert_with(|| std::sync::Arc::new(NgRank::new(key.0, key.1, key.2))).clone() }).collect();
        let dl = if dup > 0 { dup - l as u64 } else { 0 }; let nf = u.fams.len();
        let states: u64 = (sm..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| u.layer(f, s).map(|h| (u.fams[f].x.len(h) * u.fams[f].nl) as u64)).sum::<u64>()).sum();
        let sc = Scale { u, g: gl, target: target - l as u64, dup: dl, smin: sm, smax, full, ng, v: (0..nf).map(|_| Vec::new()).collect() };
        let ngs: u64 = (sm..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| sc.u.layer(f, s).map(|h| (sc.ng[f].len(h) * sc.u.fams[f].nl) as u64)).sum::<u64>()).sum();
        println!("scale {l}: G {gl}, {} arrangements in {nf} families, tile sums {sm} to {smax}, hcap {hc}: {states} states, {ngs} without a gap{}", arrs.len(), if full { " (all stored)" } else { "" });
        sc };
    let miss: Vec<AtomicU64> = (0..=lmax + 1).map(|_| AtomicU64::new(0)).collect(); let reads: Vec<AtomicU64> = (0..=lmax + 1).map(|_| AtomicU64::new(0)).collect();
    let mut sc: Vec<Scale> = (0..=lmax).map(|l| mk(l, l == lmax, &mut cache)).collect();
    for l in (0..=lmax).rev() { solve(&mut sc, l, &tb, surv, &miss, &reads); }
    for l in 1..=lmax { println!("  scale {l}: {} image reads, {} outside its window or list (read as 0)", reads[l].load(Relaxed), miss[l].load(Relaxed)); }
    let stored: u64 = sc.iter().map(|s| s.v.iter().flatten().map(|x| x.len() as u64).sum::<u64>()).sum(); println!("store: {stored} values over all scales");
    if exact {
        let mut ex = vec![mk(0, true, &mut cache)]; let z: Vec<AtomicU64> = (0..2).map(|_| AtomicU64::new(0)).collect(); solve(&mut ex, 0, &tb, false, &z, &z);
        let (cw, ce) = (Ctx { sc: &sc, tb: &tb, surv, miss: &miss, reads: &reads }, Ctx { sc: &ex, tb: &tb, surv: false, miss: &z, reads: &z });
        let top = &sc[0]; let nf = top.u.fams.len();
        // per state: (no gap, |W - V|, move over W exact)
        let r: Vec<(bool, f64, bool)> = (0..nf).into_par_iter().flat_map_iter(|f| { let fam = &top.u.fams[f]; let mut out = Vec::new();
            for s in (top.smin..=top.smax).step_by(2) { let Some(h) = top.u.layer(f, s) else { continue };
                for k in 0..fam.x.len(h) { let c = fam.x.unrank(h, k); for j in 0..fam.nl { let b = unsafe { _pdep_u64(c, fam.x.fm[j]) } | fam.arr[j];
                    let qe: Vec<f32> = (0..4).map(|d| ce.qv(0, b, d)).collect(); let be = qe.iter().cloned().fold(-1f32, f32::max); if be < 0.0 { continue; }
                    let qw: Vec<f32> = (0..4).map(|d| cw.qv(0, b, d)).collect(); let dw = (0..4).max_by(|&x, &y| qw[x].partial_cmp(&qw[y]).unwrap().then(y.cmp(&x))).unwrap();
                    let ngp = shift(b, top.g).is_none(); let e = if ngp { (cw.value(0, b) - ex[0].v[f][h][k * fam.nl + j]).abs() as f64 } else { 0.0 };
                    out.push((ngp, e, qe[dw] >= be - 1e-6)); } } }
            out.into_iter() }).collect();
        let ng: Vec<&(bool, f64, bool)> = r.iter().filter(|x| x.0).collect(); let mx = ng.iter().map(|x| x.1).fold(0f64, f64::max);
        println!("exact check: {} live top states, {} without a gap; mean |W - V| there {:.6}, max {:.6}, {} off by more than 0.5", r.len(), ng.len(), ng.iter().map(|x| x.1).sum::<f64>() / ng.len().max(1) as f64, mx, ng.iter().filter(|x| x.1 > 0.5).count());
        println!("exact check: the 1-ply move over W is exact on {:.3}% of all live top states, {:.3}% of those without a gap, {:.3}% of those with a gap",
            100.0 * r.iter().filter(|x| x.2).count() as f64 / r.len() as f64, 100.0 * ng.iter().filter(|x| x.2).count() as f64 / ng.len().max(1) as f64,
            100.0 * r.iter().filter(|x| !x.0 && x.2).count() as f64 / r.iter().filter(|x| !x.0).count().max(1) as f64); }
    let _ = fsym;
}
