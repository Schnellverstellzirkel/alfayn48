//! repr_closurev TABLE POOL N OUT (data agent 2026-11-27, the exact luck line, IDEAS_1125 data idea 3): the value of every board of a
//! mask closure, by one backward pass over the closure itself. No dense solve.
//!
//! Forward: the closure of repr_closurem (same env: CLOS_FIRST = tables asked before TABLE, CLOS_SAMPLE, CLOS_OFFSET, CLOS_FLOOR =
//! x for a visit floor of 2^-x per arrival). Every board with visit >= floor is classified and written to OUT.lay, layer by tile sum:
//!   kind 0 TABLE advises, 1 free (TABLE locates the board and gives no advice: every legal move), 5 an earlier table advises,
//!   2 out (the arrangement is not in TABLE's list: an exit), 6 no layer (listed arrangement, content or tile sum over the cap),
//!   4 no legal move. Won boards (TABLE's target tile, or its dup cascade) are not written: the rule decides them.
//!   With the kind goes the set of moves the closure follows (bit d = move d of Tables::mv).
//! Backward: from the highest tile sum down, three layers in memory. Two values a board, lo and hi:
//!   won 1, no legal move 0, no layer 0; an afterstate whose children are out is worth the exit value of its tile sum (CLOSV_EXITV =
//!   file of lines "lo hi v ...", blkud's --exitval lin bands; without it 0, the table's own game);
//!   a child under the floor (not in the closure) is worth 0 in lo and 1 in hi (0 in both when it has no legal move);
//!   a board is worth the best of its followed moves, an afterstate the mean over its spawns (blku's p2 and p4).
//!   So lo <= the value of the closure's play <= hi, and hi - lo at the entries is the whole price of the floor.
//! OUT.val: per layer (highest first) u64 tile sum, u64 n, n boards (canonical, sorted), n f32 lo, n f32 hi (NaN in both = an out board).
//! Prints the layers' totals, the mean lo and hi over the entry boards, and the time.
use g2048::{blku::{doubled_t, p2, p4, UMask}, blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom, Write};

fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn bytes_of<T>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) } }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 { eprintln!("repr_closurev TABLE POOL N OUT"); std::process::exit(2); }
    let um = UMask::open(&a[1]); let t = Tables::new(); let out = a[4].clone();
    let first: Vec<UMask> = std::env::var("CLOS_FIRST").ok().map_or(Vec::new(), |v| v.split(',').filter(|x| !x.is_empty()).map(UMask::open).collect());
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let n: usize = a[3].parse().unwrap(); let (dup, target) = (um.t.dup, um.t.target);
    let floor: f64 = std::env::var("CLOS_FLOOR").ok().map_or(0.0, |v| 2f64.powf(-v.parse::<f64>().unwrap()));
    let pool: Vec<u64> = { let k: usize = std::env::var("CLOS_SAMPLE").ok().map_or(1, |v| v.parse().unwrap()); let off: usize = std::env::var("CLOS_OFFSET").ok().map_or(0, |v| v.parse().unwrap()); pool.into_iter().skip(off).step_by(k).collect() };
    let bands: Vec<(u64, u64, f32)> = std::env::var("CLOSV_EXITV").ok().map_or(Vec::new(), |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| { let q: Vec<&str> = l.split_whitespace().collect(); (q[0].parse().unwrap(), q[1].parse().unwrap(), q[2].parse().unwrap()) }).collect());
    let exitv = |s: u64| -> f32 { bands.iter().find(|q| q.0 <= s && s <= q.1).map_or(0.0, |q| q.2) };
    let won = |b: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target));
    let legal = |b: u64| -> u8 { let mut m = 0u8; for d in 0..4 { if t.mv(b, d).0 != b { m |= 1 << d; } } m };
    // (kind, moves followed)
    let classify = |b: u64| -> (u8, u8) {
        let s = tsum(b);
        if um.t.find(b, um.t.reg_of(s)).is_none() { return (2, 0); }
        if um.t.locate(b).is_none() { return (6, 0); }
        for f in first.iter() { if let Some(adv) = f.advise(b, |d| t.mv(b, d).0) { let mut m = 0u8; for d in 0..4 { if adv[d] { m |= 1 << d; } } return (5, m); } }
        if let Some(adv) = um.advise(b, |d| t.mv(b, d).0) { let mut m = 0u8; for d in 0..4 { if adv[d] { m |= 1 << d; } } return (0, m); }
        let m = legal(b); if m == 0 { (4, 0) } else { (1, m) } };
    let t0 = std::time::Instant::now();
    let n = n.min(pool.len()); let w0 = 1.0 / n as f64;
    let mut lay: BTreeMap<u64, Vec<(u64, f64)>> = BTreeMap::new();
    let roots: Vec<u64> = pool.iter().take(n).map(|&b| canon(b)).collect();
    for &c in &roots { if !won(c) { lay.entry(tsum(c)).or_default().push((c, w0)); } }
    let merge = |v: Vec<(u64, f64)>| { let mut m: Vec<(u64, f64)> = Vec::with_capacity(v.len()); for (b, w) in v { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; continue; } } m.push((b, w)); } m };
    let mut spill = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(format!("{out}.lay")).unwrap());
    let mut index: Vec<(u64, u64, u64)> = Vec::new(); let mut off = 0u64;
    let mut cnt = [0u64; 7]; let mut tm = [0f64; 7]; let mut fl = (0u64, 0f64); let mut peak = 0usize;
    while let Some((&s, _)) = lay.iter().next() {
        let mut v = lay.remove(&s).unwrap(); v.par_sort_unstable_by_key(|x| x.0); let m = merge(v);
        let (v, low): (Vec<(u64, f64)>, Vec<(u64, f64)>) = if floor > 0.0 { m.into_iter().partition(|x| x.1 >= floor) } else { (m, Vec::new()) };
        fl.0 += low.len() as u64; fl.1 += low.iter().map(|x| x.1).sum::<f64>(); drop(low);
        peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
        let res: Vec<(u8, u8)> = v.par_iter().map(|&(b, _)| classify(b)).collect();
        let boards: Vec<u64> = v.iter().map(|x| x.0).collect(); let kinds: Vec<u8> = res.iter().map(|r| r.0).collect(); let masks: Vec<u8> = res.iter().map(|r| r.1).collect();
        let nb = boards.len() as u64;
        spill.write_all(&s.to_le_bytes()).unwrap(); spill.write_all(&nb.to_le_bytes()).unwrap(); spill.write_all(bytes_of(&boards)).unwrap(); spill.write_all(&kinds).unwrap(); spill.write_all(&masks).unwrap();
        index.push((s, nb, off + 16)); off += 16 + 10 * nb;
        let kids: Vec<Vec<(u64, u64, f64)>> = v.par_iter().zip(res.par_iter()).map(|(&(b, w), &(k, mk))| { let mut o = Vec::new();
            if matches!(k, 0 | 1 | 5) { let na = mk.count_ones() as f64;
                for d in 0..4 { if mk >> d & 1 == 0 { continue; } let af = t.mv(b, d).0; let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                        let ch = canon(af | tile << (4 * c)); if won(ch) { continue; } o.push((s + 2 * tile, ch, w * pp / ne / na)); } } } }
            o }).collect();
        for (i, &(k, _)) in res.iter().enumerate() { cnt[k as usize] += 1; tm[k as usize] += v[i].1; }
        for kk in kids { for (s2, c, w) in kk { lay.entry(s2).or_default().push((c, w)); } }
        for x in lay.values_mut() { if x.len() > 1 << 22 { x.par_sort_unstable_by_key(|y| y.0); *x = merge(std::mem::take(x)); } }
    }
    spill.flush().unwrap(); drop(spill);
    let total: u64 = index.iter().map(|x| x.1).sum();
    println!("forward: {n} arrivals, {} layers, {total} boards written (TABLE advises {}, free {}, earlier table {}, out {}, no layer {}, dead {}), floor 2^-{:.2}: {} boards under it, visit mass {:.6}; peak {peak} held, {:.0} s",
        index.len(), cnt[0], cnt[1], cnt[5], cnt[2], cnt[6], cnt[4], if floor > 0.0 { -floor.log2() } else { 0.0 }, fl.0, fl.1, t0.elapsed().as_secs_f64());
    println!("visit mass per arrival: TABLE advises {:.4}, free {:.4}, earlier table {:.4}, out {:.5}, no layer {:.5}, dead {:.5}", tm[0], tm[1], tm[5], tm[2], tm[6], tm[4]);
    // backward
    let mut f = std::fs::File::open(format!("{out}.lay")).unwrap();
    let mut vf = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(format!("{out}.val")).unwrap());
    let mut keep: BTreeMap<u64, (Vec<u64>, Vec<f32>, Vec<f32>)> = BTreeMap::new();
    let (q2, q4) = (p2(), p4()); let mut unk = 0f64;
    for &(s, nb, o) in index.iter().rev() {
        let nb = nb as usize; f.seek(SeekFrom::Start(o)).unwrap(); let mut buf = vec![0u8; 10 * nb]; f.read_exact(&mut buf).unwrap();
        let boards: Vec<u64> = buf[..8 * nb].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); let kinds = &buf[8 * nb..9 * nb]; let masks = &buf[9 * nb..];
        let look = |x: u64, s2: u64| -> Option<(f32, f32)> { let (b, lo, hi) = keep.get(&s2)?; let i = b.binary_search(&x).ok()?; Some((lo[i], hi[i])) };
        let vals: Vec<(f32, f32)> = (0..nb).into_par_iter().map(|i| { let (b, k, mk) = (boards[i], kinds[i], masks[i]);
            match k { 4 | 6 => (0.0, 0.0), 2 => (f32::NAN, f32::NAN), _ => { let (mut blo, mut bhi) = (0f32, 0f32);
                for d in 0..4 { if mk >> d & 1 == 0 { continue; } let af = t.mv(b, d).0; let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f32;
                    let (mut lo, mut hi, mut exit) = (0f32, 0f32, false);
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, q2), (2u64, q4)] { let ch = canon(af | tile << (4 * c)); let p = pp / ne;
                        if won(ch) { lo += p; hi += p; continue; }
                        match look(ch, s + 2 * tile) { Some((l, h)) => if l.is_nan() { exit = true; } else { lo += p * l; hi += p * h; }, None => if legal(ch) != 0 { hi += p; } } } }
                    if exit { let e = exitv(s); lo = e; hi = e; }
                    if lo > blo { blo = lo; } if hi > bhi { bhi = hi; } }
                (blo.min(1.0), bhi.min(1.0)) } } }).collect();
        let lo: Vec<f32> = vals.iter().map(|x| x.0).collect(); let hi: Vec<f32> = vals.iter().map(|x| x.1).collect();
        unk += vals.iter().filter(|x| !x.0.is_nan()).map(|x| (x.1 - x.0) as f64).sum::<f64>();
        vf.write_all(&s.to_le_bytes()).unwrap(); vf.write_all(&(nb as u64).to_le_bytes()).unwrap(); vf.write_all(bytes_of(&boards)).unwrap(); vf.write_all(bytes_of(&lo)).unwrap(); vf.write_all(bytes_of(&hi)).unwrap();
        keep.insert(s, (boards, lo, hi)); let dead: Vec<u64> = keep.keys().copied().filter(|&k| k > s + 4).collect();
        // the entry layers are the lowest tile sums, so they are still held at the end
        for k in dead { keep.remove(&k); }
    }
    vf.flush().unwrap();
    let (mut sl, mut sh, mut nr, mut nw) = (0f64, 0f64, 0u64, 0u64);
    for &c in &roots { if won(c) { nw += 1; sl += 1.0; sh += 1.0; nr += 1; continue; }
        if let Some((b, lo, hi)) = keep.get(&tsum(c)) { if let Ok(i) = b.binary_search(&c) { if !lo[i].is_nan() { sl += lo[i] as f64; sh += hi[i] as f64; nr += 1; } } } }
    println!("backward: entries with a value {nr} of {} ({nw} already won): mean lo {:.6}, mean hi {:.6}, gap {:.6}; mean hi - lo over all boards {:.6}; {:.0} s in all",
        roots.len(), sl / nr.max(1) as f64, sh / nr.max(1) as f64, (sh - sl) / nr.max(1) as f64, unk / total.max(1) as f64, t0.elapsed().as_secs_f64());
    println!("files: {out}.lay ({} bytes), {out}.val ({} bytes)", off, 16 * index.len() as u64 + 16 * total);
}
