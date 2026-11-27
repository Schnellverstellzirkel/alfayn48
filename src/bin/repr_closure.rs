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
    let nemp = |x: u64| (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).count();
    for n in a[3].split(',').map(|x| x.parse::<usize>().unwrap()) {
        let t0 = std::time::Instant::now(); let mut lay: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for &b in pool.iter().take(n) { let c = canon(b); lay.entry(tsum(c)).or_default().push(c); }
        let (mut tot, mut advised, mut free, mut out, mut won, mut dead, mut peak) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0usize);
        while let Some((&s, _)) = lay.iter().next() {
            let mut v = lay.remove(&s).unwrap(); v.par_sort_unstable(); v.dedup(); tot += v.len() as u64;
            peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
            // 0 = to expand after an advised move, 1 = after a free move, 2 = out of the list, 3 = won, 4 = no legal move
            let res: Vec<(u8, u64)> = v.par_iter().map(|&b| {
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
            let mut kids: Vec<(u64, u64)> = Vec::new();
            if let Some(w) = dumpf.as_mut() { use std::io::Write; for (i, (k, _)) in res.iter().enumerate() { if *k == 0 { w.write_all(&v[i].to_le_bytes()).unwrap(); } } }
            for (k, af) in &res { match k { 0 | 1 => { if *k == 0 { advised += 1; } else { free += 1; }
                    for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for tile in [1u64, 2] { kids.push((s + 2 * tile, canon(af | tile << (4 * c)))); } } }
                2 => out += 1, 3 => won += 1, _ => dead += 1 } }
            for (s2, c) in kids { lay.entry(s2).or_default().push(c); }
            for x in lay.values_mut() { if x.len() > 1 << 22 { x.par_sort_unstable(); x.dedup(); } }
        }
        println!("free moves by {free_rule}; {n} arrival boards: closure {tot} boards ({advised} advised, {free} free, {out} out of the list, {won} won, {dead} dead), peak {peak} held, {:.0} s",
            t0.elapsed().as_secs_f64());
    }
}
