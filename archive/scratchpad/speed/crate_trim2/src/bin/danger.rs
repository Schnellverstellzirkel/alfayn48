//! danger TRACE... (networks agent 2026-11-23, for arm (b), Lean 9.85): exact danger of afterstates with at most 2 empty cells,
//! sized for a leaf term. D1(x) = probability that the spawn on x leaves a dead board. D2(x) = 1 - survival over two spawns
//! with the survival-best move between them (the move that maximises the chance that the second spawn leaves a live board).
//! Over the played afterstates of TRACE with a tile sum in [30720, 31744): the share with at most 2 empty cells, the mean
//! and tail of D1 and D2, the nanoseconds per afterstate of each, and D2 against the game's outcome.
use g2048::{board::*, net::tile_sum};
fn cells(x: u64) -> Vec<usize> { (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).collect() }
fn alive(t: &Tables, b: u64) -> bool { (0..4).any(|d| t.mv(b, d).0 != b) }
fn d1(t: &Tables, x: u64) -> f64 { let c = cells(x); if c.is_empty() { return 1.0; } let mut dead = 0.0;
    for &i in &c { for (e, p) in [(1u64, 0.9), (2, 0.1)] { if !alive(t, x | (e << (4 * i))) { dead += p; } } } dead / c.len() as f64 }
fn d2(t: &Tables, x: u64) -> f64 { let c = cells(x); if c.is_empty() { return 1.0; } let mut surv = 0.0;
    for &i in &c { for (e, p) in [(1u64, 0.9), (2, 0.1)] { let b = x | (e << (4 * i));
        let best = (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else { Some(1.0 - d1(t, y)) } }).fold(0.0f64, f64::max);
        surv += p * best; } } 1.0 - surv / c.len() as f64 }
fn main() {
    let t = Tables::new(); let mut xs: Vec<(u64, bool)> = Vec::new(); let mut nall = 0u64;
    for f in std::env::args().skip(1) { let w = g2048::repr_trace::read_any(&f); let mut s = 0usize;
        while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } if e == w.len() { break; }
            let g = &w[s..e]; let won = max_exp(g[g.len() - 1]) >= 15;
            for k in (1..g.len()).step_by(2) { let x = g[k]; let ts = tile_sum(x); if ts >= 30720 && ts < 31744 { nall += 1; if cells(x).len() <= 2 { xs.push((x, won)); } } }
            s = e + 1; } }
    println!("danger | {} played afterstates in 30720-31744, {} with at most 2 empty cells ({:.1}%)", nall, xs.len(), 100.0 * xs.len() as f64 / nall as f64);
    let t0 = std::time::Instant::now(); let v1: Vec<f64> = xs.iter().map(|&(x, _)| d1(&t, x)).collect(); let n1 = t0.elapsed().as_nanos() as f64 / xs.len() as f64;
    let t0 = std::time::Instant::now(); let v2: Vec<f64> = xs.iter().map(|&(x, _)| d2(&t, x)).collect(); let n2 = t0.elapsed().as_nanos() as f64 / xs.len() as f64;
    let m = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64; let nz = |v: &Vec<f64>| v.iter().filter(|&&d| d > 0.0).count();
    println!("danger | D1 mean {:.5}, {} of them above 0, {:.0} ns each | D2 mean {:.5}, {} above 0, {:.0} ns each", m(&v1), nz(&v1), n1, m(&v2), nz(&v2), n2);
    let mut srt: Vec<f64> = v2.clone(); srt.sort_by(|a, b| b.partial_cmp(a).unwrap()); let tot: f64 = srt.iter().sum();
    for q in [0.001, 0.01, 0.1] { let k = ((srt.len() as f64 * q) as usize).max(1); println!("danger | the top {:.1}% of D2 carry {:.1}% of the summed D2", 100.0 * q, 100.0 * srt[..k].iter().sum::<f64>() / tot); }
    for (lo, hi) in [(0.0, 1e-9), (1e-9, 0.01), (0.01, 0.05), (0.05, 1.01)] { let s: Vec<bool> = xs.iter().zip(&v2).filter(|(_, &d)| d >= lo && d < hi).map(|(z, _)| z.1).collect();
        if !s.is_empty() { println!("danger | D2 in [{lo}, {hi}): {} afterstates, their games won {:.1}%", s.len(), 100.0 * s.iter().filter(|&&w| w).count() as f64 / s.len() as f64); } }
}
