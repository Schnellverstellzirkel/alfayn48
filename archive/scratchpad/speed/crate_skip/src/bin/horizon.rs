//! horizon TRACE (networks agent 2026-11-23 23:30, round 3 ideas 2 and 12): how far ahead our deaths are visible to an exact
//! survival search, and which spawn kills. S_k(x) is the exact chance that the board stays alive over k spawns after the
//! afterstate x, with the survival-best move after each spawn. It is 1 when x has more than k empty cells (every spawn board
//! then still has an empty cell, so a move exists). D_k = 1 - S_k. On a board b, a move is "k-unsafe" when its D_k is above
//! the smallest D_k over the legal moves of b.
//! Lost games (no 32768 on the last board), over their last 200 boards: the share with at least one k-unsafe played move, the
//! distance to death of the last one, and the share where the last board with a k-safe move (D_k = 0) was played k-unsafe.
//! Won games: k-unsafe played moves per game (what a survival shield would change in games we win).
//! Killing spawn: the tile of the last spawn of each lost game (2 or 4), against the 10% base rate of 4s, and its empty cells.
use g2048::board::*;
use rayon::prelude::*;
use std::collections::HashMap;
fn empt(x: u64) -> Vec<usize> { (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).collect() }
fn surv(t: &Tables, x: u64, k: u32, m: &mut HashMap<(u64, u32), f64>) -> f64 {
    let c = empt(x); if c.len() as u32 > k { return 1.0; } if c.is_empty() { return 0.0; }
    if let Some(&v) = m.get(&(x, k)) { return v; }
    let mut s = 0.0;
    for &i in &c { for (e, p) in [(1u64, 0.9), (2, 0.1)] { let b = x | (e << (4 * i));
        let best = if k == 1 { if (0..4).any(|d| t.mv(b, d).0 != b) { 1.0 } else { 0.0 } }
            else { (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else { Some(surv(t, y, k - 1, m)) } }).fold(0.0f64, f64::max) };
        s += p * best; } }
    let v = s / c.len() as f64; m.insert((x, k), v); v }
const KS: [u32; 3] = [2, 3, 4];
#[derive(Default, Clone)] struct G { lost: bool, any: [bool; 3], last: [i64; 3], safe_unsafe: [bool; 3], unsafe_n: [u64; 3], spawn4: bool, ne_last: u32 }
fn main() {
    let f = std::env::args().nth(1).expect("horizon TRACE"); let t = Tables::new(); let w = g2048::repr_trace::read_any(&f);
    let mut gs: Vec<&[u64]> = Vec::new(); let mut s = 0usize;
    while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } if e == w.len() { break; } gs.push(&w[s..e]); s = e + 1; }
    let lim: usize = std::env::var("HZ_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(gs.len()); gs.truncate(lim);
    let t0 = std::time::Instant::now();
    let r: Vec<G> = gs.par_iter().map(|g| {
        let n = (g.len() - 1) / 2; let bl = g[g.len() - 1]; let x_t = g[g.len() - 2]; let lost = max_exp(bl) < 15;
        let mut o = G { lost, last: [-1; 3], ..Default::default() };
        if lost { let d = bl ^ x_t; let sh = (d.trailing_zeros() / 4) * 4; o.spawn4 = (bl >> sh) & 15 == 2; o.ne_last = count_empty(x_t); }
        let from = if lost { n.saturating_sub(200) } else { 0 };
        let mut m: HashMap<(u64, u32), f64> = HashMap::new();
        for i in from..n { let b = g[2 * i]; let x = g[2 * i + 1];
            let afs: Vec<u64> = (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else { Some(y) } }).collect();
            if afs.iter().all(|&y| count_empty(y) > 4) { continue; }
            if m.len() > 4_000_000 { m.clear(); }
            for (j, &k) in KS.iter().enumerate() {
                let dmin = afs.iter().map(|&y| 1.0 - surv(&t, y, k, &mut m)).fold(1.0f64, f64::min);
                let dp = 1.0 - surv(&t, x, k, &mut m);
                if dp > dmin + 1e-12 { o.unsafe_n[j] += 1; o.any[j] = true; o.last[j] = (n - i) as i64; if dmin == 0.0 { o.safe_unsafe[j] = true; } }
            } }
        o }).collect();
    let el = t0.elapsed().as_secs_f64();
    let lo: Vec<&G> = r.iter().filter(|g| g.lost).collect(); let wo: Vec<&G> = r.iter().filter(|g| !g.lost).collect();
    println!("horizon | {} games, {} lost, {} won, {:.0} s", r.len(), lo.len(), wo.len(), el);
    for (j, &k) in KS.iter().enumerate() {
        let a = lo.iter().filter(|g| g.any[j]).count(); let su = lo.iter().filter(|g| g.safe_unsafe[j]).count();
        let mut ds: Vec<i64> = lo.iter().filter(|g| g.any[j]).map(|g| g.last[j]).collect(); ds.sort();
        let q = |p: f64| if ds.is_empty() { -1 } else { ds[((ds.len() - 1) as f64 * p) as usize] };
        let wn: u64 = wo.iter().map(|g| g.unsafe_n[j]).sum(); let ln: u64 = lo.iter().map(|g| g.unsafe_n[j]).sum();
        println!("horizon | k={}: lost games with a k-unsafe played move in the last 200: {} of {} ({:.1}%), with a k-safe move played k-unsafe: {} ({:.1}%) | moves before death of the last one: median {}, 10% {}, 90% {} | k-unsafe moves per lost game {:.2}, per won game {:.3}",
            k, a, lo.len(), 100.0 * a as f64 / lo.len().max(1) as f64, su, 100.0 * su as f64 / lo.len().max(1) as f64, q(0.5), q(0.1), q(0.9), ln as f64 / lo.len().max(1) as f64, wn as f64 / wo.len().max(1) as f64);
    }
    let s4 = lo.iter().filter(|g| g.spawn4).count();
    println!("horizon | killing spawn is a 4 in {} of {} lost games ({:.1}%, base rate 10%)", s4, lo.len(), 100.0 * s4 as f64 / lo.len().max(1) as f64);
    for e in 1..=4 { let c = lo.iter().filter(|g| g.ne_last == e).count(); let c4 = lo.iter().filter(|g| g.ne_last == e && g.spawn4).count();
        if c > 0 { println!("horizon | last afterstate with {} empty cells: {} losses, {} by a 4", e, c, c4); } }
}
