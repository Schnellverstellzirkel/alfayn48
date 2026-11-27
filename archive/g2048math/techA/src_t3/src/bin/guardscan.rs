//! guardscan TRACE OUT N TAU (techniques agent A, 2026-11-24, Lean's survival guard on pattern 1): on every board to move of the lost games
//! of a traced luck run (games after a 16384), the exact N-tile survival under best play of each legal afterstate (luck's shield_surv: a spawn
//! 2 (0.9) or 4 (0.1) on each empty cell, then the best move). Counts the boards where the played move survives under TAU while another
//! legal move survives at 0.99 or more (a guard would fire), by game and by moves before the death. Afterstates with more than N empty
//! cells survive N tiles for sure and are skipped.
use g2048::board::*; use std::collections::HashMap;
fn surv(t: &Tables, x: u64, k: u32, m: &mut HashMap<(u64, u32), f64>) -> f64 { let ne = count_empty(x); if ne > k { return 1.0; } if ne == 0 { return 0.0; }
    if let Some(&v) = m.get(&(x, k)) { return v; } let mut sv = 0.0;
    for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for (e, p) in [(1u64, 0.9), (2, 0.1)] { let b = x | (e << (4 * i));
        let best = (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else if k == 1 { Some(1.0) } else { Some(surv(t, y, k - 1, m)) } }).fold(0.0f64, f64::max); sv += p * best; } }
    let v = sv / ne as f64; m.insert((x, k), v); v }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let n: u32 = a[3].parse().unwrap(); let tau: f64 = a[4].parse().unwrap();
    let d: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let won: Vec<bool> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let (mut ng, mut nb, mut fire, mut gfire) = (0u64, 0u64, 0u64, 0u64); let mut bydist = [0u64; 8]; let mut s0 = 0; let mut gi = 0; let mut shown = 0;
    for e in 0..d.len() { if d[e] != 0 { continue; } let g = &d[s0..e]; s0 = e + 1; let w = won.get(gi).copied().unwrap_or(true); gi += 1; if w || g.len() < 2 { continue; }
        let last = g[g.len() - 1]; if max_exp(last) < 14 { continue; } ng += 1; let nbm = (g.len() + 1) / 2; let mut f = false; let mut m = HashMap::new();
        for j in 0..nbm.saturating_sub(1) { let (b, x) = (g[2 * j], g[2 * j + 1]); if max_exp(b) < 14 { continue; } nb += 1;
            let mv: Vec<u64> = (0..4).map(|dd| t.mv(b, dd).0).filter(|&z| z != b).collect(); if mv.len() < 2 || mv.iter().all(|&z| count_empty(z) > n) { continue; }
            let sp = surv(&t, x, n, &mut m); if sp >= tau { continue; } let so = mv.iter().filter(|&&z| z != x).map(|&z| surv(&t, z, n, &mut m)).fold(0.0f64, f64::max);
            if so >= 0.99 { fire += 1; f = true; let dist = nbm - 1 - j; let k = [1, 2, 5, 10, 20, 50, 100, usize::MAX].iter().position(|&q| dist <= q).unwrap(); bydist[k] += 1;
                if shown < 25 { shown += 1; println!("fire game {} {} moves before death sum {} {:016x} played surv {:.3} other {:.3}", gi - 1, dist, g2048::blku::tile_sum(b), b, sp, so); } } }
        if f { gfire += 1; } }
    println!("guardscan N {n} tau {tau}: {ng} lost games after a 16384, {nb} boards, guard fires on {fire} boards in {gfire} games; by moves before death (<=1, 2, 5, 10, 20, 50, 100, more): {:?}", bydist);
}
