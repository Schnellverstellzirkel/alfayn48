//! repr_class PROBE LIST [EVALSTEP] (data agent 2026-11-24, round 4: Lean's 9.95 form on a real last stage)
//! Coarse class values plus one-ply play plus exceptions, on boards of exact play's reach.
//! PROBE: blku --probe output (board, exact value, the 4 move values on the turned board, turn), one line per board.
//! LIST: the padded arrangement boards the solve used (blku's list, tiles of 2^8 and more); with dup 10, target 2^15,
//! scap 32848 and hcap 160 (uni8q's settings) it decides when a child leaves the model (value 0) or wins (value 1).
//! Keys (Lean's MINI_RULE 10, 11, 12 with the arrangement of the tiles of 256 and more cell by cell in its place):
//!   K10 the arrangement plus the counts of each small value (empty, 2, ..., 128) on the other cells;
//!   K11 the arrangement plus row 1 cell by cell plus the counts of rows 2 and 3;
//!   K12 the arrangement plus rows 1 and 2 cell by cell plus the counts of row 3.
//! Class value = the mean exact value over the probed boards of the class (weighted by reach, since the probe is a
//! sample of exact play's reach). One-ply move value = sum over children (each empty cell, 0.9 for a 2, 0.1 for a 4,
//! uniform over cells) of the class value; a move that makes the target or two 1024s is worth 1, a child outside the
//! list, above scap or above hcap is worth 0. Best move, ties in the order up, right, left, down. Exception = the exact
//! value of that move below the exact best minus 1e-6. EVALSTEP: evaluate every k-th probed board (default 10).
use g2048::{blkl::ge_mask, blku::{canon_arr, doubled_t}, blkt::fsym, board::Tables};
use std::collections::{HashMap, HashSet};
fn small_sum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 || e >= 8 { 0 } else { 1u64 << e } }).sum() }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn norm(b: u64) -> u64 { (0..8).map(|s| { let x = fsym(b, s); (fsym(b & ge_mask(b, 8), s), x) }).min().unwrap().1 }
fn key(b: u64, k: usize) -> (u64, u64) {
    let arr = b & ge_mask(b, 8); let cell = |i: usize| (b >> (4 * i)) & 15; let small = |i: usize| { let e = cell(i); if e >= 8 { 15 } else { e } };
    let counts = |cells: &[usize]| -> u64 { let mut c = [0u64; 8]; for &i in cells { let e = cell(i); if e < 8 { c[e as usize] += 1; } } c.iter().enumerate().map(|(j, &n)| n << (4 * j)).sum() };
    let exact = |cells: &[usize]| -> u64 { cells.iter().enumerate().map(|(j, &i)| small(i) << (4 * j)).sum() };
    let rest: Vec<usize> = (4..16).collect();
    match k { 10 => (arr, counts(&rest)), 11 => (arr, exact(&[4, 5, 6, 7]) | counts(&(8..16).collect::<Vec<_>>()) << 16), _ => (arr, exact(&(4..12).collect::<Vec<_>>()) | counts(&[12, 13, 14, 15]) << 32) }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let evs: usize = a.get(3).map_or(10, |v| v.parse().unwrap());
    let (dup, target, scap, hcap) = (10u64, 15u64, 32848u64, 160u64); let t = Tables::new();
    let list: HashSet<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).map(|b| canon_arr(b & ge_mask(b, 8))).collect();
    let mut rows: Vec<(u64, f32, [f32; 4])> = Vec::new();
    for l in std::fs::read_to_string(&a[1]).unwrap().lines() { let x: Vec<&str> = l.split_whitespace().collect(); if x.len() < 7 { continue; }
        let b = u64::from_str_radix(x[0], 16).unwrap(); let s: usize = x[6].parse().unwrap(); let q = [x[2].parse().unwrap(), x[3].parse().unwrap(), x[4].parse().unwrap(), x[5].parse().unwrap()];
        rows.push((if s == 0 { b } else { fsym(b, s) }, x[1].parse().unwrap(), q)); }
    let badleg = rows.iter().filter(|r| (0..4).any(|d| (r.2[d] >= 0.0) != (t.mv(r.0, d).0 != r.0))).count();
    println!("legality of the probe's move values against the turned board: {badleg} rows disagree");
    println!("{} probed boards, list of {} arrangements, evaluate every {evs}th", rows.len(), list.len());
    let won = |x: u64| (0..16).any(|i| (x >> (4 * i)) & 15 == target) || doubled_t(x, dup, target);
    let inside = |x: u64| tsum(x) <= scap && small_sum(x) <= 2 * hcap && list.contains(&canon_arr(x & ge_mask(x, 8)));
    for k in [10usize, 11, 12] {
        let mut cls: HashMap<(u64, u64), (f64, u32)> = HashMap::new();
        for r in &rows { let e = cls.entry(key(norm(r.0), k)).or_insert((0.0, 0)); e.0 += r.1 as f64; e.1 += 1; }
        let (mut ev, mut exc, mut missing, mut kids, mut ties) = (0u64, 0u64, 0u64, 0u64, 0u64); let mut looked: HashSet<(u64, u64)> = HashSet::new();
        for r in rows.iter().step_by(evs) { let tb = r.0; let q = r.2; let best = q.iter().cloned().fold(f32::MIN, f32::max);
            let mut qv = [f64::MIN; 4];
            for d in 0..4 { let (af, _) = t.mv(tb, d); if af == tb { continue; } if won(af) { qv[d] = 1.0; continue; }
                let emp: Vec<usize> = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).collect(); let ne = emp.len() as f64; let mut s = 0.0;
                for &c in &emp { for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { let ch = af | tile << (4 * c); kids += 1;
                    let v = if !inside(ch) { 0.0 } else { let kk = key(norm(ch), k); looked.insert(kk); match cls.get(&kk) { Some(&(sm, n)) => sm / n as f64, None => { missing += 1; 0.0 } } };
                    s += p * v / ne; } }
                qv[d] = s; }
            let order = [2usize, 1, 0, 3]; let mx = qv.iter().cloned().fold(f64::MIN, f64::max); if mx == f64::MIN { continue; }
            if order.iter().filter(|&&d| qv[d] == mx).count() > 1 { ties += 1; }
            let d = *order.iter().find(|&&d| qv[d] == mx).unwrap(); ev += 1; if q[d] < best - 1e-6 { exc += 1; } }
        println!("K{k}: {} classes on the probe, {} looked up by the player; evaluated {ev} boards, {exc} exceptions ({:.3}%), ties {:.2}%, children without a class {:.3}% of {kids}; store = looked-up classes + exceptions scaled to all probed boards = {} + {}",
            cls.len(), looked.len(), 100.0 * exc as f64 / ev.max(1) as f64, 100.0 * ties as f64 / ev.max(1) as f64, 100.0 * missing as f64 / kids.max(1) as f64, looked.len(), exc * evs as u64);
    }
}
