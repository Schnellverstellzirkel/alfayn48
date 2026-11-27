//! repr_closurem TABLE POOL N (data agent 2026-11-25): repr_closurec plus the mask cut and the held-out coverage.
//! CLOS_MASKDUMP = file:x: write (u64 board, f64 visit, u8 mask) for every expanded board TABLE answers (kind 0) with visit >= 2^-x;
//! the mask is TABLE's allowed set on the canonical board (bit d = move d of Tables::mv).
//! CLOS_HOLD = keys[,keys...]: sorted u64 key files; prints the decision visit mass (kind 0, expanded) whose board each file holds.
//! CLOS_AFTER = dir,dir,... (new data agent 2026-11-27, the sqX small store): tables the player asks after TABLE. Where TABLE gives no
//! advice the first of them that advises plays its whole allowed set (kind 5, counted after the earlier tables). Without it such a
//! board is free, as before.
//! Base: repr_closurec TABLE POOL N (data agent 2026-11-25): the eps-set closure of repr_closurep for a table that the player asks
//! after others. CLOS_FIRST = dir,dir,...: the tables the player asks before TABLE, in its order (runs/player.conf UMASK).
//! At each board: won (TABLE's target or dup cascade) stops; a board TABLE does not locate is out (the stage ends);
//! the first earlier table that advises plays its whole allowed set (kind 5); else TABLE's allowed set if it advises
//! (kind 0, a decision the store answers); else every legal move (kind 1, free) or dead (kind 4).
//! Weights per arrival: visit (split evenly over the moves played) and need. A child of a kind 0 or 1 board gets the parent's
//! full visit weight as need (the store reads it to rebuild the parent's set); a child of a kind 5 board gets its visit only.
//! The need mass is counted over every board TABLE locates and that is not won (kinds 0, 1, 5, 4) with need >= floor.
//! Prints the boards for 90 ... 99.999% of the need mass, the decisions (kind 0) for the same shares of their visit mass,
//! and with CLOS_DUMP writes (u64 board, f64 need, u8 kind) records.
use g2048::{blku::{UMask, doubled_t}, blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::io::Write;
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn lbin(w: f64, n: usize) -> usize { ((-w.log2()) * 16.0).floor().max(0.0).min((n - 1) as f64) as usize }
fn cuts(name: &str, hist: &[(u64, f64)]) {
    let mass: f64 = hist.iter().map(|x| x.1).sum(); let mut acc = (0u64, 0f64); let mut c = vec![0.9, 0.99, 0.999, 0.9999, 0.99999].into_iter().peekable();
    print!("{name}: mass {mass:.4} per arrival;");
    for (i, &(n, w)) in hist.iter().enumerate() { acc.0 += n; acc.1 += w; while let Some(&f) = c.peek() { if acc.1 >= f * mass { print!(" {:.3}%: {} (p >= 2^-{:.2})", 100.0 * f, acc.0, (i + 1) as f64 / 16.0); c.next(); } else { break; } } }
    println!(" | all {}", acc.0);
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let first: Vec<UMask> = std::env::var("CLOS_FIRST").ok().map_or(Vec::new(), |v| v.split(',').filter(|x| !x.is_empty()).map(UMask::open).collect());
    let after: Vec<UMask> = std::env::var("CLOS_AFTER").ok().map_or(Vec::new(), |v| v.split(',').filter(|x| !x.is_empty()).map(UMask::open).collect());
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let n: usize = a[3].parse().unwrap(); let (dup, target) = (um.t.dup, um.t.target);
    let mut dumpf = std::env::var("CLOS_DUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let floor: f64 = std::env::var("CLOS_FLOOR").ok().map_or(0.0, |v| 2f64.powf(-v.parse::<f64>().unwrap()));
    let pool: Vec<u64> = { let k: usize = std::env::var("CLOS_SAMPLE").ok().map_or(1, |v| v.parse().unwrap()); let off: usize = std::env::var("CLOS_OFFSET").ok().map_or(0, |v| v.parse().unwrap()); pool.into_iter().skip(off).step_by(k).collect() };
    let t0 = std::time::Instant::now(); let mut lay: BTreeMap<u64, Vec<(u64, f64, f64)>> = BTreeMap::new();
    let n = n.min(pool.len()); let w0 = 1.0 / n as f64; for &b in pool.iter().take(n) { let c = canon(b); lay.entry(tsum(c)).or_default().push((c, w0, w0)); }
    let mut hneed = vec![(0u64, 0f64); 16 * 200]; let mut hdec = vec![(0u64, 0f64); 16 * 200]; let mut tm = [0f64; 6]; let mut cnt = [0u64; 6]; let mut fl = (0u64, 0f64); let mut peak = 0usize; let mut nd = 0u64;
    let mut first_adv = vec![(0u64, 0f64); first.len() + after.len()];
    let mut mdump = std::env::var("CLOS_MASKDUMP").ok().map(|v| { let (f, x) = v.rsplit_once(':').unwrap(); (std::io::BufWriter::new(std::fs::File::create(f).unwrap()), 2f64.powf(-x.parse::<f64>().unwrap())) }); let mut nmd = 0u64;
    let hold: Vec<Vec<u64>> = std::env::var("CLOS_HOLD").ok().map_or(Vec::new(), |v| v.split(',').map(|f| { let k: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); assert!(k.windows(2).all(|w| w[0] < w[1]), "CLOS_HOLD keys must be sorted"); k }).collect()); let mut hcov = vec![0f64; hold.len()];
    let merge3 = |v: Vec<(u64, f64, f64)>| { let mut m: Vec<(u64, f64, f64)> = Vec::with_capacity(v.len()); for (b, w, q) in v { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; l.2 += q; continue; } } m.push((b, w, q)); } m };
    // kind: 0 TABLE advises, 1 free, 2 out (TABLE does not locate), 3 won, 4 no legal move, 5 an earlier table advises (which one: .3)
    let classify = |b: u64| -> (u8, [u64; 4], usize, usize, u8) { let mut af = [0u64; 4];
        if (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) { return (3, af, 0, 0, 0); }
        if um.t.locate(b).is_none() { return (2, af, 0, 0, 0); }
        for (fi, f) in first.iter().enumerate() { if let Some(adv) = f.advise(b, |d| t.mv(b, d).0) { let mut k = 0; for d in 0..4 { if adv[d] { af[k] = t.mv(b, d).0; k += 1; } } return (5, af, k, fi, 0); } }
        if let Some(adv) = um.advise(b, |d| t.mv(b, d).0) { let mut k = 0; let mut mk = 0u8; for d in 0..4 { if adv[d] { af[k] = t.mv(b, d).0; k += 1; mk |= 1 << d; } } return (0, af, k, 0, mk); }
        for (fi, f) in after.iter().enumerate() { if let Some(adv) = f.advise(b, |d| t.mv(b, d).0) { let mut k = 0; for d in 0..4 { if adv[d] { af[k] = t.mv(b, d).0; k += 1; } } return (5, af, k, first.len() + fi, 0); } }
        let mut k = 0; for d in 0..4 { let y = t.mv(b, d).0; if y != b { af[k] = y; k += 1; } } if k == 0 { (4, af, 0, 0, 0) } else { (1, af, k, 0, 0) } };
    while let Some((&s, _)) = lay.iter().next() {
        let mut v = lay.remove(&s).unwrap(); v.par_sort_unstable_by_key(|x| x.0); let m = merge3(v);
        let (v, low): (Vec<(u64, f64, f64)>, Vec<(u64, f64, f64)>) = if floor > 0.0 { m.into_iter().partition(|x| x.1 >= floor) } else { (m, Vec::new()) };
        fl.0 += low.len() as u64; fl.1 += low.iter().map(|x| x.1).sum::<f64>();
        peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
        let res: Vec<(u8, [u64; 4], usize, usize, u8)> = v.par_iter().map(|&(b, _, _)| classify(b)).collect();
        let lres: Vec<u8> = low.par_iter().map(|&(b, _, q)| if q >= floor { classify(b).0 } else { 9 }).collect();
        for (x, &k) in v.iter().zip(res.iter().map(|r| &r.0)).chain(low.iter().zip(lres.iter())) {
            if matches!(k, 0 | 1 | 4 | 5) && x.2 >= floor { let l = lbin(x.2, hneed.len()); hneed[l].0 += 1; hneed[l].1 += x.2; nd += 1;
                if let Some(wr) = dumpf.as_mut() { wr.write_all(&x.0.to_le_bytes()).unwrap(); wr.write_all(&x.2.to_le_bytes()).unwrap(); wr.write_all(&[k]).unwrap(); } }
            if k == 0 { let l = lbin(x.1, hdec.len()); hdec[l].0 += 1; hdec[l].1 += x.1; } }
        let mut kids: Vec<(u64, u64, f64, f64)> = Vec::new();
        for (i, (k, afs, na, fi, mk)) in res.iter().enumerate() { let w = v[i].1; tm[*k as usize] += w; cnt[*k as usize] += 1;
            if *k == 0 { if let Some((wr, x)) = mdump.as_mut() { if w >= *x { wr.write_all(&v[i].0.to_le_bytes()).unwrap(); wr.write_all(&w.to_le_bytes()).unwrap(); wr.write_all(&[*mk]).unwrap(); nmd += 1; } }
                for (hi, hk) in hold.iter().enumerate() { if hk.binary_search(&v[i].0).is_ok() { hcov[hi] += w; } } }
            if *k == 5 { first_adv[*fi].0 += 1; first_adv[*fi].1 += w; }
            if matches!(k, 0 | 1 | 5) { for &af in &afs[..*na] { let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { let q = w * pp / ne;
                    kids.push((s + 2 * tile, canon(af | tile << (4 * c)), q / *na as f64, if *k == 5 { q / *na as f64 } else { q })); } } } } }
        for (s2, c, w, q) in kids { lay.entry(s2).or_default().push((c, w, q)); }
        for x in lay.values_mut() { if x.len() > 1 << 22 { x.par_sort_unstable_by_key(|y| y.0); *x = merge3(std::mem::take(x)); } }
    }
    cuts("need (every located board, by need weight)", &hneed);
    cuts("decisions (TABLE advises, by visit weight)", &hdec);
    if floor > 0.0 { println!("floor 2^-{:.2}: {} boards below it not expanded, visit mass {:.6} per arrival", -floor.log2(), fl.0, fl.1); }
    println!("visit mass per arrival: TABLE advises {:.4}, free {:.4}, earlier table advises {:.4}, out {:.5}, won {:.5}, dead {:.5}", tm[0], tm[1], tm[5], tm[2], tm[3], tm[4]);
    if mdump.is_some() { println!("mask dump: {nmd} decision boards written"); }
    for (hi, c) in hcov.iter().enumerate() { println!("held-out coverage, key file {hi} ({} keys): decision visit mass {:.4} of {:.4} per arrival held ({:.4}%)", hold[hi].len(), c, tm[0], 100.0 * c / tm[0]); }
    for (i, x) in first_adv.iter().enumerate() { println!("  earlier table {i}: {} boards, visit mass {:.4}", x.0, x.1); }
    println!("{n} arrivals: {} boards expanded ({} TABLE advises, {} free, {} earlier, {} out, {} won, {} dead), {nd} need records, peak {peak} held, {:.0} s",
        cnt.iter().sum::<u64>(), cnt[0], cnt[1], cnt[5], cnt[2], cnt[3], cnt[4], t0.elapsed().as_secs_f64());
}
