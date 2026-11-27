//! repr_survsym (data agent, 2026-11-21): what a canonical key would give the survival memo of src/survive.rs.
//!   repr_survsym TRACE MAXBOARDS N [BITS]
//! The survival search of survive.rs is copied with an exact memo (a hash map, no slot collisions) and every probe is
//! counted three ways: a hit on the board itself, a miss on the board but a hit on one of its 8 images (what a
//! canonical key would add), and a full miss. Also the same with the slot memo of survive.rs (2^BITS slots per level,
//! keyed by the board) against a slot memo keyed by the canonical board, and the time of both.
//! Lemma 143 (SurvSym.lean): the survival value is the same on the 8 images, so the canonical memo returns the same
//! values; the tool also checks that both memos give the same value on every root.
use g2048::blkt::fsym;
use g2048::board::*;
use std::collections::HashMap;

fn canon(a: u64) -> u64 { (0..8).map(|s| fsym(a, s)).min().unwrap() }
struct C { exact: HashMap<(u64, u32), f32>, raw_hit: u64, img_hit: u64, miss: u64 }
fn surv_count(t: &Tables, a: Board, n: u32, c: &mut C) -> f32 {
    if n < count_empty(a) || n == 0 { return 1.0; }
    if let Some(&v) = c.exact.get(&(a, n)) { c.raw_hit += 1; return v; }
    if (1..8).any(|s| c.exact.contains_key(&(fsym(a, s), n))) { c.img_hit += 1; } else { c.miss += 1; }
    let sp = t.spawned(a); let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let b = a | tile << (4 * i); let (x, _) = t.mv4(&sp, i, tile); let mut best = 0f32;
            for d in 0..4 { if x[d] == b { continue; } let v = surv_count(t, x[d], n - 1, c); if v > best { best = v; if best >= 1.0 { break; } } }
            sum += w * best; } }
    let v = if ne == 0 { 0.0 } else { sum / ne as f32 }; c.exact.insert((a, n), v); v
}
/// the slot memo of survive.rs, keyed by the board (canon = false) or by its canonical image (canon = true)
fn surv_slot(t: &Tables, a: Board, n: u32, m: &mut Vec<(u64, f32)>, bits: u32, cn: bool, probes: &mut u64, hits: &mut u64) -> f32 {
    if n < count_empty(a) || n == 0 { return 1.0; }
    let k = if cn { canon(a) } else { a }; let slot = ((n as usize).min(15) << bits) | (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - bits)) as usize;
    *probes += 1; if m[slot].0 == k && k != 0 { *hits += 1; return m[slot].1; }
    let sp = t.spawned(a); let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let b = a | tile << (4 * i); let (x, _) = t.mv4(&sp, i, tile); let mut best = 0f32;
            for d in 0..4 { if x[d] == b { continue; } let v = surv_slot(t, x[d], n - 1, m, bits, cn, probes, hits); if v > best { best = v; if best >= 1.0 { break; } } }
            sum += w * best; } }
    let v = if ne == 0 { 0.0 } else { sum / ne as f32 }; m[slot] = (k, v); v
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (maxb, n): (usize, u32) = (a[2].parse().unwrap(), a[3].parse().unwrap()); let bits: u32 = a.get(4).map_or(14, |x| x.parse().unwrap());
    let raw = g2048::repr_trace::read_any(&a[1]); let t = Tables::new();
    // roots: the afterstates of the legal moves of the boards to move (even words of each game), crowded boards only
    let mut roots = Vec::new(); let mut k = 0usize;
    for &w in &raw { if w == 0 { k = 0; continue; } if k % 2 == 0 && count_empty(w) <= n { for d in 0..4 { let x = t.mv(w, d).0; if x != w { roots.push(x); } } } k += 1; if roots.len() >= maxb { break; } }
    // exact counts, one memo per root search as survive.rs is used per move (the memo lives across moves of a thread: here, across all roots)
    let mut c = C { exact: HashMap::new(), raw_hit: 0, img_hit: 0, miss: 0 }; let mut vs = Vec::with_capacity(roots.len());
    for &r in &roots { vs.push(surv_count(&t, r, n, &mut c)); if c.exact.len() > 20_000_000 { c.exact.clear(); } }
    let tot = c.raw_hit + c.img_hit + c.miss;
    println!("repr_survsym n {n}: {} roots, {} probes: hit on the board {:.2}%, hit on an image only {:.2}%, miss {:.2}%", roots.len(), tot, 100.0 * c.raw_hit as f64 / tot as f64, 100.0 * c.img_hit as f64 / tot as f64, 100.0 * c.miss as f64 / tot as f64);
    for cn in [false, true] { let mut m = vec![(0u64, 0f32); 16 << bits]; let (mut p, mut h) = (0u64, 0u64); let t0 = std::time::Instant::now(); let mut diff = 0u64;
        for (q, &r) in roots.iter().enumerate() { let v = surv_slot(&t, r, n, &mut m, bits, cn, &mut p, &mut h); if (v - vs[q]).abs() > 1e-6 { diff += 1; } }
        println!("  slot memo 2^{bits} per level, key {}: {} probes, {:.2}% hits, {:.3} s, {} roots differ from the exact memo by more than 1e-6", if cn { "canonical" } else { "board" }, p, 100.0 * h as f64 / p as f64, t0.elapsed().as_secs_f64(), diff); }
}
