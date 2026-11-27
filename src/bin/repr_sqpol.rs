//! repr_sqpol DIR POOL [CAP] [OUT] (data agent 2026-11-27 03:45, coordinator 03:25 squeeze line): the exact value of the squeeze table
//! DIR (blku --maskout, e.g. blk/sq8y) when it plays its own moves, from the real boards of POOL. Real game, boards folded over the 8
//! symmetries. From each board only the moves the table allows (UMask::advise) are expanded, with every spawn. A move that makes the
//! table's win (its target tile, or with dup V two tiles of 2^V or more) is worth 1; a board without a legal move is 0; a board the table
//! gives no advice on (outside its list, its content cap or its tile-sum cap) is an exit, worth 0 as in the table's own solve.
//! Forward closure layer by tile sum (stops when a layer holds more than CAP states, default 200M), then the backward solve:
//! V = max over the allowed moves of the mean over the spawns. Prints the layers, then per POOL board: V, the exit mass under the
//! table's best play (probability of reaching a board without advice), the death mass, and with OUT writes "board V exit dead" lines.
//! 04:10: the allowed moves are kept from the forward pass (bits 2 to 5 of the node kind), so the backward pass asks the table nothing.
use g2048::blku::{UMask, doubled_t};
use g2048::board::Tables;
use g2048::net::syms;
use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn canon(b: u64) -> u64 { syms(b).into_iter().min().unwrap() }
fn has(b: u64, v: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == v) }
// node kinds: 0 expanded (advice), 1 exit (no advice), 2 dead
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let um = UMask::open(&a[1]);
    let (target, dup) = (um.t.target, um.t.dup);
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let cap: usize = a.get(3).map_or(200_000_000, |v| v.parse().unwrap()); let out = a.get(4).cloned();
    let win = |x: u64| has(x, target) || (dup > 0 && doubled_t(x, dup, target));
    let mut pend: std::collections::BTreeMap<u64, Vec<u64>> = std::collections::BTreeMap::new();
    for &b in &pool { pend.entry(tsum(b)).or_default().push(canon(b)); }
    let mut lay: Vec<(u64, Vec<u64>, Vec<u8>)> = Vec::new(); let (mut total, mut nexit, mut ndead, mut nmulti) = (0usize, 0usize, 0usize, 0usize); let t0 = std::time::Instant::now();
    while let Some((&s, _)) = pend.iter().next() {
        let mut cur = pend.remove(&s).unwrap(); cur.par_sort_unstable(); cur.dedup(); total += cur.len();
        if cur.len() > cap { println!("layer sum {s}: {} states over the cap {cap}: stop ({total} so far)", cur.len()); return; }
        let res: Vec<(u8, u8, Vec<u64>)> = cur.par_iter().map(|&b| {
            let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); if af.iter().all(|&x| x == b) { return (2u8, 0u8, Vec::new()); }
            let Some(m) = um.advise(b, |d| af[d]) else { return (1u8, 0u8, Vec::new()); };
            let mut ch = Vec::new(); let mut k = 0u8; let mut kd = 0u8;
            for d in 0..4 { if !m[d] || af[d] == b { continue; } k += 1; kd |= 1 << (2 + d); let x = af[d]; if win(x) { continue; }
                for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } ch.push(canon(x | 1 << (4 * c))); ch.push(canon(x | 2 << (4 * c))); } }
            (kd, k, ch) }).collect();
        let mut kinds = Vec::with_capacity(cur.len()); let (mut c2, mut c4): (Vec<u64>, Vec<u64>) = (Vec::new(), Vec::new());
        for (kd, k, ch) in res { kinds.push(kd); if kd == 1 { nexit += 1; } if kd == 2 { ndead += 1; } if k > 1 { nmulti += 1; }   // kd: 1 exit, 2 dead, else the allowed moves in bits 2 to 5
            for x in ch { if tsum(x) == s + 2 { c2.push(x); } else { c4.push(x); } } }
        c2.par_sort_unstable(); c2.dedup(); c4.par_sort_unstable(); c4.dedup();
        if !c2.is_empty() { pend.entry(s + 2).or_default().extend(c2); } if !c4.is_empty() { pend.entry(s + 4).or_default().extend(c4); }
        if lay.len() % 8 == 0 { println!("layer sum {s}: {} states; {total} so far, exits {nexit}, dead {ndead}, several allowed moves {nmulti} ({:.0} s)", cur.len(), t0.elapsed().as_secs_f64()); }
        lay.push((s, cur, kinds));
    }
    println!("closure: {total} states in {} layers (sums {} to {}), exits {nexit}, dead {ndead}, boards with several allowed moves {nmulti}; {:.2} GB for keys and values ({:.0} s)",
        lay.len(), lay[0].0, lay.last().unwrap().0, total as f64 * 21.0 / 1e9, t0.elapsed().as_secs_f64());
    // backward: per state (V, exit mass, dead mass) under the table's best play
    let mut vals: std::collections::BTreeMap<u64, Vec<(f32, f32, f32)>> = std::collections::BTreeMap::new(); let idx: std::collections::HashMap<u64, usize> = lay.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
    for li in (0..lay.len()).rev() {
        let (s, ref st, ref kinds) = lay[li];
        let look = |x: u64| -> (f32, f32, f32) { let s2 = tsum(x); let j = idx[&s2]; let p = lay[j].1.binary_search(&x).unwrap(); vals[&s2][p] };
        let v: Vec<(f32, f32, f32)> = st.par_iter().zip(kinds.par_iter()).map(|(&b, &kd)| {
            if kd == 1 { return (0.0, 1.0, 0.0); } if kd == 2 { return (0.0, 0.0, 1.0); }
            let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); let mut best = (-1f32, 0f32, 0f32);
            for d in 0..4 { if (kd >> (2 + d)) & 1 == 0 || af[d] == b { continue; } let x = af[d];
                let q = if win(x) { (1.0, 0.0, 0.0) } else { let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f32; let mut q = (0f32, 0f32, 0f32);
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let y = look(canon(x | tile << (4 * c))); q.0 += p / ne * y.0; q.1 += p / ne * y.1; q.2 += p / ne * y.2; } } q };
                if q.0 > best.0 { best = q; } }
            best }).collect();
        vals.insert(s, v); vals.retain(|&k, _| k <= s + 4); if li % 8 == 0 { println!("backward: layer sum {s} done ({:.0} s)", t0.elapsed().as_secs_f64()); }
    }
    let mut o = String::new(); let mut mv = 0f64;
    for &b in &pool { let c = canon(b); let s = tsum(c); let p = lay[idx[&s]].1.binary_search(&c).unwrap(); let v = vals.get(&s).map(|x| x[p]).unwrap_or((f32::NAN, 0.0, 0.0));
        mv += v.0 as f64; o += &format!("{b:016x} {:.6} {:.6} {:.6}\n", v.0, v.1, v.2); }
    println!("{} boards: mean value {:.4} ({:.0} s)", pool.len(), mv / pool.len() as f64, t0.elapsed().as_secs_f64());
    if let Some(f) = out { std::fs::write(&f, o).unwrap(); }
}
