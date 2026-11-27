//! repr_sqpol6 DIR CLOSURE POOL OUT (data agent 2026-11-27 08:40): the backward solve of a saved repr_sqpol5 closure (SQPOL_SAVE file: per
//! layer the sum, the count, the boards and the kinds), read one layer at a time from the top, so only three layers are in memory (the
//! 456M-state closure through sq8y's tie boards needs about 1 GB this way, against more than 6 GB for repr_sqpol5's backward).
//! Kinds: 1 exit (0), 2 dead (0, counted as death), else the moves to consider in bits 2 to 5 (sq8y's allowed moves; at a tie board the
//! first legal move). Win: the target tile of DIR/meta.txt, or the doubled rule with its dup (two tiles of 2^dup or more, the rest single).
//! Two policies: 0 max V (sq8y's own choice), 1 least death mass (ties within 1e-7 to max V), as a check. OUT lines: board V0 D0 V1 D1
//! (the exit mass is 1 - V - D).
use g2048::blku::doubled_t;
use g2048::board::Tables;
use g2048::net::syms;
use rayon::prelude::*;
use std::io::{Read, Seek, SeekFrom};
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn canon(b: u64) -> u64 { syms(b).into_iter().min().unwrap() }
fn has(b: u64, v: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == v) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let t0 = std::time::Instant::now();
    let meta = std::fs::read_to_string(format!("{}/meta.txt", a[1])).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
    let (target, dup): (u64, u64) = (p[1].parse().unwrap(), p[6].parse().unwrap()); println!("target {target}, dup {dup}");
    let win = |x: u64| has(x, target) || (dup > 0 && doubled_t(x, dup, target));
    let mut f = std::fs::File::open(&a[2]).unwrap(); let len = f.metadata().unwrap().len(); let mut hdr: Vec<(u64, u64, u64)> = Vec::new(); let mut off = 0u64;
    while off < len { f.seek(SeekFrom::Start(off)).unwrap(); let mut h = [0u8; 16]; f.read_exact(&mut h).unwrap(); let s = u64::from_le_bytes(h[..8].try_into().unwrap()); let n = u64::from_le_bytes(h[8..].try_into().unwrap()); hdr.push((s, n, off + 16)); off += 16 + 9 * n; }
    println!("{} layers, {} states", hdr.len(), hdr.iter().map(|x| x.1).sum::<u64>());
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    type Q = [(f32, f32); 2];
    let mut keep: std::collections::BTreeMap<u64, (Vec<u64>, Vec<Q>)> = std::collections::BTreeMap::new(); let mut maxl = 0u64;
    for li in (0..hdr.len()).rev() {
        let (s, n, o) = hdr[li]; maxl = maxl.max(n); f.seek(SeekFrom::Start(o)).unwrap(); let mut buf = vec![0u8; 9 * n as usize]; f.read_exact(&mut buf).unwrap();
        let st: Vec<u64> = buf[..8 * n as usize].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); let kinds = buf[8 * n as usize..].to_vec(); drop(buf);
        let look = |x: u64| -> Q { let s2 = tsum(x); let (b, v) = &keep[&s2]; v[b.binary_search(&x).unwrap()] };
        let v: Vec<Q> = st.par_iter().zip(kinds.par_iter()).map(|(&b, &kd)| {
            if kd == 1 { return [(0.0, 0.0); 2]; } if kd == 2 { return [(0.0, 1.0); 2]; }
            let mut best: Q = [(-1.0, 0.0); 2]; let mut init = [false; 2];
            for d in 0..4 { if (kd >> (2 + d)) & 1 == 0 { continue; } let x = t.mv(b, d).0; if x == b { continue; }
                let q: Q = if win(x) { [(1.0, 0.0); 2] } else { let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f32; let mut q: Q = [(0.0, 0.0); 2];
                    for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let y = look(canon(x | tile << (4 * c))); for j in 0..2 { q[j].0 += pp / ne * y[j].0; q[j].1 += pp / ne * y[j].1; } } } q };
                for j in 0..2 { let (nq, oq) = (q[j], best[j]); let take = !init[j] || if j == 0 { nq.0 > oq.0 } else { nq.1 < oq.1 - 1e-7 || (nq.1 <= oq.1 + 1e-7 && nq.0 > oq.0) }; if take { best[j] = nq; init[j] = true; } } }
            best }).collect();
        keep.insert(s, (st, v)); keep.retain(|&k, _| k <= s + 4);
        if li % 8 == 0 { println!("backward: layer sum {s} done ({:.0} s)", t0.elapsed().as_secs_f64()); }
    }
    let mut o = String::new(); let mut m = [0f64; 4];
    for &b in &pool { let c = canon(b); let s = tsum(c); let (bs, v) = &keep[&s]; let q = v[bs.binary_search(&c).unwrap()];
        o += &format!("{b:016x} {:.6} {:.6} {:.6} {:.6}\n", q[0].0, q[0].1, q[1].0, q[1].1); m[0] += q[0].0 as f64; m[1] += q[0].1 as f64; m[2] += q[1].0 as f64; m[3] += q[1].1 as f64; }
    let np = pool.len() as f64; std::fs::write(&a[4], o).unwrap();
    println!("{} boards: max V: V {:.4}, death {:.4}, exit {:.4}; least death: V {:.4}, death {:.4}, exit {:.4}; largest layer {maxl} ({:.0} s)", pool.len(), m[0] / np, m[1] / np, 1.0 - (m[0] + m[1]) / np, m[2] / np, m[3] / np, 1.0 - (m[2] + m[3]) / np, t0.elapsed().as_secs_f64());
}
