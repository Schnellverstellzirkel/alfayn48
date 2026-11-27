//! repr_sqreach POOL [N] [CAP] (data agent 2026-11-27 03:35, coordinator 03:25: count the free-model reach of the real squeeze entries
//! before any solve). Model of repr_solve: tiles of 2048 and up are anonymous blocks that slide and never merge (codes 12, 13, ... in
//! cell order), small tiles merge as usual, a move that makes a 2048 from small tiles is the win (not expanded), a board without a legal
//! move is a loss. Canonical form: the least of the 8 relabelled images. All legal moves and all spawns from the first N boards of POOL
//! (real u64 boards), joined into one set per layer of the small-tile sum. Prints each layer (size, won afterstates, dead boards) until no
//! layer is left or a layer holds more than CAP states (default 60M), then the totals and the memory a solve would hold.
use g2048::board::Tables;
use g2048::net::syms;
use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 || e >= 12 { 0 } else { 1u64 << e } }).sum() }
fn relabel(b: u64) -> u64 { let mut o = 0u64; let mut k = 12u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; let e2 = if e >= 12 { let x = k; k += 1; x } else { e }; o |= e2 << (4 * i); } o }
fn canon(b: u64) -> u64 { syms(b).iter().map(|&x| relabel(x)).min().unwrap() }
fn model(b: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e >= 11 { 12 } else { e }) << (4 * i); } canon(o) }
fn won(a: u64) -> bool { (0..16).any(|i| (a >> (4 * i)) & 15 == 11) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let n: usize = a.get(2).map_or(pool.len(), |v| v.parse().unwrap()).min(pool.len()); let cap: usize = a.get(3).map_or(60_000_000, |v| v.parse().unwrap());
    let mut layers: std::collections::BTreeMap<u64, Vec<u64>> = std::collections::BTreeMap::new();
    for &b in &pool[..n] { let m = model(b); layers.entry(tsum(m)).or_default().push(m); }
    let (mut total, mut peak, mut nl, mut wins, mut deads) = (0usize, 0usize, 0usize, 0u64, 0u64); let t0 = std::time::Instant::now();
    println!("{n} roots, {} distinct root states", layers.values().map(|v| { let mut x = v.clone(); x.sort_unstable(); x.dedup(); x.len() }).sum::<usize>());
    while let Some((&s, _)) = layers.iter().next() {
        let mut cur = layers.remove(&s).unwrap(); cur.par_sort_unstable(); cur.dedup(); let m = cur.len(); total += m; peak = peak.max(m); nl += 1;
        if m > cap { println!("layer {nl} small sum {s}: {m} states, over the cap {cap}: stop ({} states so far, {:.0} s)", total, t0.elapsed().as_secs_f64()); break; }
        // children by chunks of parents, each chunk sorted and deduplicated before it joins the next layers
        let (mut c2, mut c4): (Vec<u64>, Vec<u64>) = (Vec::new(), Vec::new()); let (mut w, mut d) = (0u64, 0u64);
        for ch in cur.chunks(1 << 20) {
            let res: Vec<(Vec<u64>, Vec<u64>, u64, u64)> = ch.par_chunks(4096).map(|cc| { let (mut x2, mut x4, mut ww, mut dd) = (Vec::new(), Vec::new(), 0u64, 0u64);
                for &b in cc { let mut legal = false;
                    for dir in 0..4 { let (af, _) = t.mv(b, dir); if af == b { continue; } legal = true; if won(af) { ww += 1; continue; }
                        for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } x2.push(canon(af | 1 << (4 * c))); x4.push(canon(af | 2 << (4 * c))); } }
                    if !legal { dd += 1; } }
                x2.sort_unstable(); x2.dedup(); x4.sort_unstable(); x4.dedup(); (x2, x4, ww, dd) }).collect();
            for (x2, x4, ww, dd) in res { c2.extend(x2); c4.extend(x4); w += ww; d += dd; }
            if c2.len() > cap { c2.par_sort_unstable(); c2.dedup(); c2.shrink_to_fit(); } if c4.len() > cap { c4.par_sort_unstable(); c4.dedup(); c4.shrink_to_fit(); }
        }
        wins += w; deads += d;
        for (s2, v) in [(s + 2, c2), (s + 4, c4)] { if v.is_empty() { continue; } let e = layers.entry(s2).or_default(); e.extend(v); if e.len() > cap { e.par_sort_unstable(); e.dedup(); e.shrink_to_fit(); } }
        if nl <= 8 || nl % 4 == 0 || m > cap / 4 { println!("layer {nl} small sum {s}: {m} states ({w} winning moves, {d} dead boards); {total} so far ({:.0} s)", t0.elapsed().as_secs_f64()); }
    }
    println!("total {total} states in {nl} layers, peak layer {peak}; winning moves {wins}, dead boards {deads}; a solve holding every layer at 12 bytes a state (key, value) needs {:.2} GB", total as f64 * 12.0 / 1e9);
}
