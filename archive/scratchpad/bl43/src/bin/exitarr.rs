//! exitarr (Lean agent, 2026-11-25): where the chained store's 2-ply reads leave the lists. The same reads as data's
//! repr_store2ply (base arm: store, then bag, else 0; a child with a gap is shifted to the next level), from real roots
//! (u64 board, f64 visit weight). Every bag miss whose arrangement is not listed at its level adds root weight x spawn
//! chance / empty cells to that (level, canonical arrangement). A miss whose arrangement is listed and whose tile sum
//! is in the window is a hole: its content half-sum h = (tile sum - chain sum) / 2 is counted against the scale's cap.
//!   exitarr KEEP_PATTERN BAG_PATTERN ARR_DIR ROOTS OUT_PREFIX FRACTION
//! ARR_DIR holds arr_union.bin (level 0) and arr_union_L{L}.bin. Prints, per level, the miss mass, the exit arrangements
//! and how many carry 50, 90 and 99% of it, the hole h histogram; writes OUT_PREFIX_L{L}.bin: the arrangements (u64, as
//! read at that level, canonical) that carry FRACTION of the level's exit mass, heaviest first, and OUT_PREFIX_L{L}.txt
//! with their masses.
use g2048::{blkt::fsym, blku::doubled_t, board::Tables};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn nogap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } } (1..g).find(|&j| p >> j & 1 == 0) }
fn shift(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
fn split(b: u64, g: u64) -> (u64, u64, u64) { let (mut arr, mut cnt, mut fs) = (0u64, 0u64, 0u64);
    for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { arr |= e << (4 * i); } else { cnt += 1 << (4 * e); if e > 0 { fs += 1 << e; } } } (canon(arr), cnt, fs) }
fn window(l: usize) -> (u64, u64) { if l == 0 { (32512, 32848) } else { (32512 >> l, ((32848 >> l) + 64) & !1) } }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
struct St { keep: Vec<HashMap<u64, f32>>, bag: Vec<HashSet<(u64, u64)>>, arrs: Vec<HashSet<u64>> }
#[derive(Default, Clone)] struct Acc { exits: Vec<HashMap<u64, f64>>, hole_h: Vec<HashMap<u64, f64>>, reads: [f64; 8] }
// reads: 0 store, 1 bag, 2 exit (not listed), 3 outside window, 4 hole, 5 past level 5, 6 won, 7 dead
fn child(st: &St, t: &Tables, c: u64, w: f64, acc: &mut Acc) {
    let mut b = c; let mut l = 0usize;
    loop { if l > 5 { acc.reads[5] += w; return; }
        let g = 8 - l as u64; if (0..4).all(|d| t.mv(b, d).0 == b) { acc.reads[7] += w; return; }
        match nogap(b, g) { None => { if let Some(v) = st.keep[l].get(&canon(b)) { if !v.is_nan() { acc.reads[0] += w; return; } }
                let (arr, cnt, fs) = split(b, g); if st.bag[l].contains(&(arr, cnt)) { acc.reads[1] += w; return; }
                let (lo, hi) = window(l); let ts = tsum(b);
                if !st.arrs[l].contains(&arr) { acc.reads[2] += w; *acc.exits[l].entry(arr).or_insert(0.0) += w; }
                else if ts < lo || ts > hi { acc.reads[3] += w; } else { acc.reads[4] += w; *acc.hole_h[l].entry(fs / 2).or_insert(0.0) += w; }
                return; }
            Some(j) => { if l == 5 { if let Some(v) = st.keep[l].get(&canon(b)) { if !v.is_nan() { acc.reads[0] += w; return; } } }
                b = shift(b, j); l += 1; } } } }
fn root(st: &St, t: &Tables, b: u64, w: f64, acc: &mut Acc) {
    for d in 0..4 { let a = t.mv(b, d).0; if a == b { continue; }
        if (0..16).any(|i| (a >> (4 * i)) & 15 == 15) || doubled_t(a, 10, 15) { acc.reads[6] += w; continue; }
        let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64;
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { child(st, t, a | tile << (4 * i), w * p / ne, acc); } } } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let frac: f64 = a[6].parse().unwrap();
    let rd16 = |p: &str| std::fs::read(p).unwrap_or_default();
    let mut keep = Vec::new(); let mut bag = Vec::new(); let mut arrs = Vec::new();
    for l in 0..6 { let mut m = HashMap::new();
        for r in rd16(&a[1].replace("{L}", &l.to_string())).chunks_exact(16) { let k = u64::from_le_bytes(r[0..8].try_into().unwrap()); let v = f32::from_le_bytes(r[8..12].try_into().unwrap()); let w = f32::from_le_bytes(r[12..16].try_into().unwrap()); if w > 0.0 { m.insert(k, v); } }
        keep.push(m);
        bag.push(rd16(&a[2].replace("{L}", &l.to_string())).chunks_exact(24).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), u64::from_le_bytes(r[8..16].try_into().unwrap()))).collect::<HashSet<_>>());
        let f = if l == 0 { format!("{}/arr_union.bin", a[3]) } else { format!("{}/arr_union_L{l}.bin", a[3]) };
        arrs.push(rd16(&f).chunks_exact(8).map(|c| canon(u64::from_le_bytes(c.try_into().unwrap()))).collect::<HashSet<_>>());
        println!("level {l}: {} kept boards with mass, {} bag classes, {} listed arrangements", keep[l].len(), bag[l].len(), arrs[l].len()); }
    let st = St { keep, bag, arrs };
    let roots: Vec<(u64, f64)> = rd16(&a[4]).chunks_exact(16).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()))).collect();
    let mass: f64 = roots.iter().map(|x| x.1).sum(); println!("roots: {} boards, mass {mass:.4}", roots.len());
    let z = || Acc { exits: vec![HashMap::new(); 6], hole_h: vec![HashMap::new(); 6], reads: [0.0; 8] };
    let acc = roots.par_iter().with_min_len(1024).fold(z, |mut acc, &(b, w)| { root(&st, &t, b, w, &mut acc); acc })
        .reduce(z, |mut x, y| { for l in 0..6 { for (k, v) in &y.exits[l] { *x.exits[l].entry(*k).or_insert(0.0) += v; } for (k, v) in &y.hole_h[l] { *x.hole_h[l].entry(*k).or_insert(0.0) += v; } } for i in 0..8 { x.reads[i] += y.reads[i]; } x });
    let tot: f64 = acc.reads.iter().sum();
    println!("read mass {tot:.3}: store {:.2}%, bag {:.2}%, exit {:.3}%, outside window {:.4}%, hole {:.4}%, past level 5 {:.3}%, won {:.2}%, dead {:.2}%",
        100.0 * acc.reads[0] / tot, 100.0 * acc.reads[1] / tot, 100.0 * acc.reads[2] / tot, 100.0 * acc.reads[3] / tot, 100.0 * acc.reads[4] / tot, 100.0 * acc.reads[5] / tot, 100.0 * acc.reads[6] / tot, 100.0 * acc.reads[7] / tot);
    for l in 0..6 { let mut v: Vec<(u64, f64)> = acc.exits[l].iter().map(|(k, v)| (*k, *v)).collect(); v.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap()); let em: f64 = v.iter().map(|x| x.1).sum();
        let hm: f64 = acc.hole_h[l].values().sum(); if em + hm == 0.0 { continue; }
        let need = |f: f64| { let mut c = 0f64; v.iter().position(|x| { c += x.1; c >= f * em }).map_or(v.len(), |p| p + 1) };
        println!("level {l}: exit mass {:.4}% of reads over {} arrangements; 50% in {}, 90% in {}, 99% in {}; holes {:.4}%", 100.0 * em / tot, v.len(), need(0.5), need(0.9), need(0.99), 100.0 * hm / tot);
        let mut hh: Vec<(u64, f64)> = acc.hole_h[l].iter().map(|(k, v)| (*k, *v)).collect(); hh.sort_by_key(|x| x.0);
        if !hh.is_empty() { println!("   hole content half-sums (cap {}): {}", (1u64 << (7 - l)) + 32, hh.iter().map(|(h, m)| format!("{h}:{:.2e}", m / tot)).collect::<Vec<_>>().join(" ")); }
        let n = need(frac); let mut o = Vec::new(); let mut tx = String::new();
        for (k, m) in &v[..n] { o.extend_from_slice(&k.to_le_bytes()); tx += &format!("{k:016x} {:.6e}\n", m / tot); }
        std::fs::write(format!("{}_L{l}.bin", a[5]), &o).unwrap(); std::fs::write(format!("{}_L{l}.txt", a[5]), tx).unwrap();
        for (k, m) in v.iter().take(5) { println!("   {k:016x} {:.4}% of reads", 100.0 * m / tot); } }
}
