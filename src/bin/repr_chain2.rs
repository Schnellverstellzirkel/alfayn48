//! repr_chain2 (copy of repr_chain with the miss count split by allowed move or not, data agent 2026-11-27 10:00) CUT_A FRINGE_A PROBE ROOTS UMASK OUT [SMIN] (data agent 2026-11-27 09:45, coordinator 09:20, option 1): uni8q chained to
//! sq8y at the 32640 entry, on the 32512 stage store. CUT_A and FRINGE_A: (u64 board, f64 uni8q value) records of the eps-set 99.99% cut
//! and its fringe (11-25, solve A). PROBE: blku --probe lines of sq8y (hex board, exact value, ...), the next table's exact value on the
//! border (repr_chainb). Backward over the cut boards under SMIN by tile sum, a child valued as: at SMIN or more, sq8y's exact value when
//! sq8y holds it, else its uni8q value (cut or fringe; uni8q keeps playing there), else 0; under SMIN, the cut board's value under the
//! same policy, else its fringe value (uni8q's own), else 0 (a list exit, as uni8q values it). Policies: chain = every legal move,
//! max; live best / live worst = max / min over uni8q's allowed set (UMASK advice; every legal move where it gives none); A check =
//! the live best with the border valued by uni8q itself (the store's own fidelity against solve A). OUT: per root, V_chain, V_best,
//! V_worst, V_check, V_A. Prints means and the boards where the chain leaves the allowed set, by tile sum band.
use g2048::blku::UMask;
use g2048::blkt::fsym;
use g2048::board::Tables;
use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn rd(f: &str) -> Vec<(u64, f64)> { let d = std::fs::read(f).unwrap(); let mut v: Vec<(u64, f64)> = d.chunks_exact(16).map(|c| (canon(u64::from_le_bytes(c[..8].try_into().unwrap())), f64::from_le_bytes(c[8..].try_into().unwrap()))).collect(); v.par_sort_unstable_by_key(|x| x.0); v.dedup_by_key(|x| x.0); v }
fn get(v: &[(u64, f64)], b: u64) -> Option<f64> { v.binary_search_by_key(&b, |x| x.0).ok().map(|i| v[i].1) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let t0 = std::time::Instant::now(); let smin: u64 = a.get(7).map_or(32640, |v| v.parse().unwrap());
    let cut = rd(&a[1]); let fr = rd(&a[2]);
    let mut pr: Vec<(u64, f64)> = std::fs::read_to_string(&a[3]).unwrap().lines().filter_map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() < 2 { return None; } Some((canon(u64::from_str_radix(p[0], 16).ok()?), p[1].parse().ok()?)) }).collect();
    pr.par_sort_unstable_by_key(|x| x.0); pr.dedup_by_key(|x| x.0);
    let roots: Vec<u64> = std::fs::read(&a[4]).unwrap().chunks_exact(8).map(|c| canon(u64::from_le_bytes(c.try_into().unwrap()))).collect();
    let um = UMask::open(&a[5]);
    println!("cut {} boards, fringe {}, sq8y probe values {}, roots {} ({:.0} s)", cut.len(), fr.len(), pr.len(), roots.len(), t0.elapsed().as_secs_f64());
    // boards to solve: cut boards under smin, by tile sum descending
    let mut idx: Vec<usize> = (0..cut.len()).filter(|&i| tsum(cut[i].0) < smin).collect(); idx.sort_by_key(|&i| std::cmp::Reverse(tsum(cut[i].0)));
    let n = cut.len(); let mut vc = vec![f64::NAN; n]; let mut vb = vec![f64::NAN; n]; let mut vw = vec![f64::NAN; n]; let mut vk = vec![f64::NAN; n];
    let mut sums: Vec<u64> = idx.iter().map(|&i| tsum(cut[i].0)).collect(); sums.dedup();
    let (mut nleave, mut wleave) = (std::collections::BTreeMap::<u64, usize>::new(), 0usize); let mut nmiss = 0usize; let (mut nma, mut nmn) = (0usize, 0usize); let mut nreads = 0usize;
    let mut pos = 0usize;
    for &s in &sums {
        let mut end = pos; while end < idx.len() && tsum(cut[idx[end]].0) == s { end += 1; } let layer = &idx[pos..end]; pos = end;
        let res: Vec<(usize, f64, f64, f64, f64, bool, usize, usize, usize, usize)> = layer.par_iter().map(|&i| { let b = cut[i].0;
            let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); let allowed = um.advise(b, |d| af[d]).unwrap_or([true; 4]);
            let (mut c, mut bb, mut ww, mut kk) = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY); let mut cbest = 4usize; let (mut miss, mut reads) = (0usize, 0usize); let (mut ma, mut mn) = (0usize, 0usize); let mut any = false;
            let mut qs = [(f64::NAN, f64::NAN, f64::NAN, f64::NAN); 4];
            for d in 0..4 { let x = af[d]; if x == b { continue; } let m0 = miss; let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f64; let (mut qc, mut ql, mut qk) = (0f64, 0f64, 0f64);
                for cc in 0..16 { if (x >> (4 * cc)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let y = canon(x | tile << (4 * cc)); let w = p / ne; reads += 1;
                    if tsum(y) >= smin { let u = get(&cut, y).or_else(|| get(&fr, y)); let v = get(&pr, y).or(u).unwrap_or_else(|| { miss += 1; 0.0 }); qc += w * v; ql += w * v; qk += w * u.unwrap_or(0.0); }
                    else { match cut.binary_search_by_key(&y, |z| z.0) { Ok(j) => { qc += w * vc[j]; ql += w * vb[j]; qk += w * vk[j]; } Err(_) => { let v = get(&fr, y).unwrap_or_else(|| { miss += 1; 0.0 }); qc += w * v; ql += w * v; qk += w * v; } } } } }
                if allowed[d] { ma += miss - m0; } else { mn += miss - m0; } qs[d] = (qc, ql, ql, qk); if qc > c + 1e-12 { c = qc; cbest = d; } if allowed[d] { any = true; if ql > bb { bb = ql; } if ql < ww { ww = ql; } if qk > kk { kk = qk; } } }
            if !any { bb = c; ww = c; kk = c; }
            let leave = cbest < 4 && !allowed[cbest] && qs[cbest].0 > (0..4).filter(|&d| allowed[d] && af[d] != b).map(|d| qs[d].0).fold(f64::NEG_INFINITY, f64::max) + 1e-9;
            (i, if c.is_finite() { c } else { 0.0 }, if bb.is_finite() { bb } else { 0.0 }, if ww.is_finite() { ww } else { 0.0 }, if kk.is_finite() { kk } else { 0.0 }, leave, miss, reads, ma, mn) }).collect();
        for (i, c, bb, ww, kk, leave, miss, reads, ma, mn) in res { nma += ma; nmn += mn; vc[i] = c; vb[i] = bb; vw[i] = ww; vk[i] = kk; if leave { *nleave.entry(s / 64 * 64).or_default() += 1; wleave += 1; } nmiss += miss; nreads += reads; }
    }
    println!("solved {} boards under {smin} ({:.0} s); child reads {nreads}, valued 0 for want of a value {nmiss} ({:.4}); the chain leaves the allowed set on {wleave} boards: {:?}", idx.len(), t0.elapsed().as_secs_f64(), nmiss as f64 / nreads.max(1) as f64, nleave);
    println!("misses on allowed moves {nma}, on moves outside the allowed set {nmn}"); let mut o = String::new(); let mut m = [0f64; 5]; let mut nr = 0usize;
    for &r in &roots { let Ok(j) = cut.binary_search_by_key(&r, |z| z.0) else { continue; }; if vc[j].is_nan() { continue; } nr += 1;
        let v = [vc[j], vb[j], vw[j], vk[j], cut[j].1]; for k in 0..5 { m[k] += v[k]; } o += &format!("{r:016x} {:.6} {:.6} {:.6} {:.6} {:.6}\n", v[0], v[1], v[2], v[3], v[4]); }
    std::fs::write(&a[6], o).unwrap(); let q = nr as f64;
    println!("{nr} of {} roots in the cut: V_chain {:.5}, V_live best {:.5}, V_live worst {:.5}, V_check (border by uni8q) {:.5}, V_A (solve A) {:.5}; chain gain over live best {:+.3} points, over live worst {:+.3} points ({:.0} s)",
        roots.len(), m[0] / q, m[1] / q, m[2] / q, m[3] / q, m[4] / q, 100.0 * (m[0] - m[1]) / q, 100.0 * (m[0] - m[2]) / q, t0.elapsed().as_secs_f64());
}
