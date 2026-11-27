//! repr_closurep TABLE POOL (probability-weighted copy of repr_closure, data agent 2026-11-24): each board carries its
//! reach probability from the arrivals (each arrival 1/N; a spawn of 2 is 0.9/empties, of 4 0.1/empties), merged on
//! dedup. Prints how many advised boards hold 90, 99, 99.9, 99.99 and 99.999% of the advised mass (expected advised
//! decisions per arrival), from a histogram of log2 of the board probability (1/16 bins).
//! Also prints the mass that ends won, dead, or out of the list (where search takes over), and with CLOS_DUMP writes every
//! advised board with its weight (u64 board, f64 probability).
//! repr_closure TABLE POOL N1[,N2,...] (data agent 2026-11-24, round 4 idea 12: the states exact play can reach)
//! From the first N boards of POOL (u64 boards to move), play the mask table TABLE (blku UMask: blk/ or blkz/ form)
//! exactly: where the table advises, the first advised move in the order left, right, up, down; where it gives no advice
//! (every legal move exact, or no value), the first legal move in that order. Every spawn (2 and 4 on every empty cell)
//! is followed. Boards are kept up to the 8 turns. Stops at a 32768, at two equal tiles of 2^dup or more (counted won
//! by the table), and where the board leaves the table's list. Prints the size of the closure: the boards an exact
//! store needs so that play from these arrivals never asks for anything else.
//! CLOS_FREE = order (default) | empties | net: the move on a free board: first legal in the order, the most empty cells
//! after the move (ties by the order), or the network's greedy move (CLOS_NET = weights, needs the f94 layout env).
//! CLOS_DUMP = file: write every advised board (u64) of the closure.
use g2048::{blku::{UMask, doubled_t}, blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let dup = um.t.dup; let target = um.t.target;
    let free_rule = std::env::var("CLOS_FREE").unwrap_or("order".into());
    let net = std::env::var("CLOS_NET").ok().map(|p| g2048::net::Net::load_from_sum(&p, "8x6", 31744).0);
    if free_rule == "net" { assert!(net.is_some(), "CLOS_FREE=net needs CLOS_NET"); }
    let mut dumpf = std::env::var("CLOS_DUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    // CLOS_FLOOR = x: a board whose weight (visits per arrival) is below 2^-x is not expanded; its mass is printed as dropped
    let floor: f64 = std::env::var("CLOS_FLOOR").ok().map_or(0.0, |v| 2f64.powf(-v.parse::<f64>().unwrap()));
    // CLOS_SAMPLE = k: take every k-th board of POOL (then the first N of those)
    let pool: Vec<u64> = { let k: usize = std::env::var("CLOS_SAMPLE").ok().map_or(1, |v| v.parse().unwrap()); let off: usize = std::env::var("CLOS_OFFSET").ok().map_or(0, |v| v.parse().unwrap()); pool.into_iter().skip(off).step_by(k).collect() }; // CLOS_OFFSET = o: start the sampling at board o
    let nemp = |x: u64| (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).count();
    for n in a[3].split(',').map(|x| x.parse::<usize>().unwrap()) {
        let t0 = std::time::Instant::now(); let mut lay: BTreeMap<u64, Vec<(u64, f64)>> = BTreeMap::new(); let mut hist = vec![(0u64, 0f64); 16 * 200]; let mut tm = [0f64; 5]; let mut fl = (0u64, 0f64);
        let w0 = 1.0 / n.min(pool.len()) as f64; for &b in pool.iter().take(n) { let c = canon(b); lay.entry(tsum(c)).or_default().push((c, w0)); }
        let (mut tot, mut advised, mut free, mut out, mut won, mut dead, mut peak) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0usize);
        while let Some((&s, _)) = lay.iter().next() {
            let mut v = lay.remove(&s).unwrap(); v.par_sort_unstable_by_key(|x| x.0); let mut m: Vec<(u64, f64)> = Vec::with_capacity(v.len());
            for (b, w) in v { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; continue; } } m.push((b, w)); }
            let v: Vec<(u64, f64)> = if floor > 0.0 { let (keep, low): (Vec<_>, Vec<_>) = m.into_iter().partition(|x| x.1 >= floor); fl.0 += low.len() as u64; fl.1 += low.iter().map(|x| x.1).sum::<f64>(); keep } else { m }; tot += v.len() as u64;
            peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
            // 0 = to expand after an advised move, 1 = after a free move, 2 = out of the list, 3 = won, 4 = no legal move
            let res: Vec<(u8, u64)> = v.par_iter().map(|&(b, _)| {
                if (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) { return (3, 0); }
                if um.t.locate(b).is_none() { return (2, 0); }
                let order = [0usize, 1, 2, 3];
                if let Some(adv) = um.advise(b, |d| t.mv(b, d).0) { let d = *order.iter().find(|&&d| adv[d]).unwrap(); return (0, t.mv(b, d).0); }
                let legal: Vec<usize> = order.iter().copied().filter(|&d| t.mv(b, d).0 != b).collect(); if legal.is_empty() { return (4, 0); }
                let d = match free_rule.as_str() { "empties" => { let mx = legal.iter().map(|&d| nemp(t.mv(b, d).0)).max().unwrap(); *legal.iter().find(|&&d| nemp(t.mv(b, d).0) == mx).unwrap() }
                    "net" => { let nt = net.as_ref().unwrap(); *legal.iter().max_by(|&&x, &&y| { let (ax, rx) = t.mv(b, x); let (ay, ry) = t.mv(b, y);
                        (rx as f32 + nt.v(ax)).partial_cmp(&(ry as f32 + nt.v(ay))).unwrap().then(y.cmp(&x)) }).unwrap() }
                    _ => legal[0] };
                (1, t.mv(b, d).0) }).collect();
            let mut kids: Vec<(u64, u64, f64)> = Vec::new();
            if let Some(wr) = dumpf.as_mut() { use std::io::Write; for (i, (k, _)) in res.iter().enumerate() { if *k == 0 { wr.write_all(&v[i].0.to_le_bytes()).unwrap(); wr.write_all(&v[i].1.to_le_bytes()).unwrap(); } } }
            for (i, (k, _)) in res.iter().enumerate() { tm[*k as usize] += v[i].1; }
            for (i, (k, af)) in res.iter().enumerate() { let w = v[i].1; match k { 0 | 1 => { if *k == 0 { advised += 1; let lb = ((-w.log2()) * 16.0).floor().max(0.0).min((hist.len() - 1) as f64) as usize; hist[lb].0 += 1; hist[lb].1 += w; } else { free += 1; }
                    let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { kids.push((s + 2 * tile, canon(af | tile << (4 * c)), w * pp / ne)); } } }
                2 => out += 1, 3 => won += 1, _ => dead += 1 } }
            for (s2, c, w) in kids { lay.entry(s2).or_default().push((c, w)); }
            for x in lay.values_mut() { if x.len() > 1 << 22 { x.par_sort_unstable_by_key(|y| y.0); let mut m: Vec<(u64, f64)> = Vec::with_capacity(x.len()); for &(b, w) in x.iter() { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; continue; } } m.push((b, w)); } *x = m; } }
        }
        let mass: f64 = hist.iter().map(|x| x.1).sum(); let mut acc = (0u64, 0f64); let mut cuts = vec![0.9, 0.99, 0.999, 0.9999, 0.99999].into_iter().peekable();
        print!("advised mass {mass:.3} decisions per arrival; advised boards for the mass:");
        for (i, &(c, w)) in hist.iter().enumerate() { acc.0 += c; acc.1 += w; while let Some(&f) = cuts.peek() { if acc.1 >= f * mass { print!(" {:.3}%: {} (p >= 2^-{:.2})", 100.0 * f, acc.0, (i + 1) as f64 / 16.0); cuts.next(); } else { break; } } }
        println!(); if floor > 0.0 { println!("floor 2^-{:.2}: {} boards below it not expanded, mass {:.6} per arrival", -floor.log2(), fl.0, fl.1); }
        println!("mass per arrival: won {:.5}, dead {:.5}, out of the list {:.5} (search takes over there)", tm[3], tm[4], tm[2]);
        println!("free moves by {free_rule}; {n} arrival boards: closure {tot} boards ({advised} advised, {free} free, {out} out of the list, {won} won, {dead} dead), peak {peak} held, {:.0} s",
            t0.elapsed().as_secs_f64());
    }
}
