//! repr_store2ply KEEP_PATTERN BAG_PATTERN (data agent 2026-11-24, round 4: value lost to the store's value code at 2 plies)
//! KEEP_PATTERN: path with {L}, the kept boards of chain level L: 16-byte records (u64 canonical board at level L, f32 exact
//! value or NaN when the board is not in that scale's table, f32 reach mass, visits a game). BAG_PATTERN: path with {L}, the
//! fallback: 24-byte records (u64 canonical arrangement of the tiles of 2^G and up, u64 counts: nibble e = free cells holding
//! 2^e, nibble 0 = empty cells; f32 mean value; u32 states). Level L: G = 8 - L, target 15 - L, dup 10 - L (Lean's design).
//! At every kept board with a value the player takes the move of best expectation over the spawns of the child values. A child:
//! won when the afterstate holds the target or the dup cascade (1), dead when it has no move (0); with no gap at level L
//! (levels 1..G-1 all present among the tiles below 2^G) it reads the level-L store, else the bag of level L; with a gap it is
//! shifted (the lowest missing level j; every tile above j down one exponent) and read at level L + 1, recursively; past level 5,
//! or a missing level file, or a missing bag entry, reads 0. Both arms read the same boards; the quantised arm reads every
//! stored value (store and bag) through the code. Loss = exact Q(best) - exact Q(move chosen on the codes), weighted by mass.
use g2048::{blkt::fsym, blku::doubled_t, board::Tables};
use rayon::prelude::*;
use std::collections::HashMap;
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn g_of(l: usize) -> u64 { 8 - l as u64 }
fn nogap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } }
    (1..g).find(|&j| p >> j & 1 == 0) } // None = no gap, Some(j) = the lowest missing level
fn shift(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
fn bagkey(b: u64, g: u64) -> (u64, u64) { let mut arr = 0u64; let mut cnt = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { arr |= e << (4 * i); } else { cnt += 1 << (4 * e); } } (canon(arr), cnt) }
struct Store { keep: Vec<Option<HashMap<u64, f32>>>, bag: Vec<HashMap<(u64, u64), f32>>, d: Option<u64> }
// read counters: 0 store, 1 bag, 2 bag miss, 3 past level 5 or missing level, 4 won, 5 dead, 6 gap board read unshifted from the store
fn child(st: &Store, t: &Tables, c: u64, l: usize, q: &dyn Fn(f32) -> f32, cnt: &mut [u64; 7]) -> f32 {
    let mut b = c; let mut l = l;
    loop { if l > 5 || st.keep[l].is_none() { cnt[3] += 1; return 0.0; }
        let g = g_of(l); if (0..4).all(|d| t.mv(b, d).0 == b) { cnt[5] += 1; return 0.0; }
        match nogap(b, g) { None => { let k = canon(b); if let Some(&v) = st.keep[l].as_ref().unwrap().get(&k) { if !v.is_nan() { cnt[0] += 1; return q(v); } }
                if let Some(&v) = st.bag[l].get(&bagkey(b, g)) { cnt[1] += 1; return q(v); } cnt[2] += 1; return 0.0; }
            Some(j) => { // near the chain (j >= G-1-D, Lean's variant) or at level 5: the level-L store unshifted, else the shift
                if l == 5 || st.d.map_or(false, |d| j + 1 + d >= g) { if let Some(&v) = st.keep[l].as_ref().unwrap().get(&canon(b)) { if !v.is_nan() { cnt[6] += 1; return q(v); } } }
                b = shift(b, j); l += 1; } } } }
fn qvals(st: &Store, t: &Tables, b: u64, l: usize, q: &dyn Fn(f32) -> f32, cnt: &mut [u64; 7]) -> [f64; 4] {
    let (target, dup) = (15 - l as u64, 10 - l as u64); let mut out = [-1f64; 4];
    for d in 0..4 { let a = t.mv(b, d).0; if a == b { continue; }
        if (0..16).any(|i| (a >> (4 * i)) & 15 == target) || doubled_t(a, dup, target) { cnt[4] += 1; out[d] = 1.0; continue; }
        let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64; let mut s = 0f64;
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { s += p / ne * child(st, t, a | tile << (4 * i), l, q, cnt) as f64; } }
        out[d] = s; }
    out }
fn argmax(v: &[f64; 4]) -> usize { let mut b = 0; for d in 1..4 { if v[d] > v[b] { b = d; } } b }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    // KEEP_PATTERN is Lean's union file with values (u64 key, f32 value, f32 base mass; mass 0 = in a variant cut only).
    // S2P_CUT (pattern with {L}): the arm's cut (keepv7/6/5), joined by key; unset = the base cut (union records with mass > 0).
    // S2P_D: Lean's D = 7 - k; a gap child with j >= G-1-D reads the level-L store unshifted. Unset = the base reads.
    let cutp = std::env::var("S2P_CUT").ok(); let dd: Option<u64> = std::env::var("S2P_D").ok().map(|x| x.parse().unwrap());
    println!("cut {}, D {:?}", cutp.as_deref().unwrap_or("base (mass > 0)"), dd);
    let rd = |r: &[u8]| (u64::from_le_bytes(r[0..8].try_into().unwrap()), f32::from_le_bytes(r[8..12].try_into().unwrap()), f32::from_le_bytes(r[12..16].try_into().unwrap()));
    let mut keep = Vec::new(); let mut bag = Vec::new(); let mut roots: Vec<(usize, u64, f32)> = Vec::new();
    for l in 0..6 { let p = a[1].replace("{L}", &l.to_string());
        keep.push(std::fs::read(&p).ok().map(|raw| { let mut m = HashMap::new();
            match &cutp { None => { for r in raw.chunks_exact(16) { let (k, v, w) = rd(r); if w > 0.0 { m.insert(k, v); if !v.is_nan() { roots.push((l, k, w)); } } } }
                Some(cp) => { let mut uv = HashMap::new(); for r in raw.chunks_exact(16) { let (k, v, _) = rd(r); uv.insert(k, v); }
                    if let Ok(cr) = std::fs::read(cp.replace("{L}", &l.to_string())) { for r in cr.chunks_exact(16) { let (k, _, w) = rd(r); let v = *uv.get(&k).unwrap_or(&f32::NAN);
                        m.insert(k, v); if !v.is_nan() { roots.push((l, k, w)); } } } } }
            m }));
        let bp = a[2].replace("{L}", &l.to_string()); let mut bm = HashMap::new();
        if let Ok(raw) = std::fs::read(&bp) { for r in raw.chunks_exact(24) { bm.insert((u64::from_le_bytes(r[0..8].try_into().unwrap()), u64::from_le_bytes(r[8..16].try_into().unwrap())), f32::from_le_bytes(r[16..20].try_into().unwrap())); } }
        println!("level {l}: {} kept boards ({} with a value), {} bag classes", keep[l].as_ref().map_or(0, |m| m.len()), keep[l].as_ref().map_or(0, |m| m.values().filter(|v| !v.is_nan()).count()), bm.len()); bag.push(bm); }
    let st = Store { keep, bag, d: dd };
    let codes: Vec<(&str, Box<dyn Fn(f32) -> f32 + Sync>)> = vec![
        ("u16", Box::new(|v: f32| (v.clamp(0.0, 1.0) * 65535.0).round() / 65535.0)), ("u12", Box::new(|v: f32| (v.clamp(0.0, 1.0) * 4095.0).round() / 4095.0)),
        ("u10", Box::new(|v: f32| (v.clamp(0.0, 1.0) * 1023.0).round() / 1023.0)), ("u8", Box::new(|v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0))];
    let ex = |v: f32| v;
    // exact pass: the move values once, and the read counts
    let base: Vec<([f64; 4], [u64; 7])> = roots.par_iter().map(|&(l, k, _)| { let mut c = [0u64; 7]; (qvals(&st, &t, k, l, &ex, &mut c), c) }).collect();
    let mut cnt = [0u64; 7]; for x in &base { for i in 0..7 { cnt[i] += x.1[i]; } } let tot: u64 = cnt.iter().sum();
    println!("{} boards with a value; child reads {tot}: store {:.2}%, bag {:.2}%, bag miss {:.3}%, past level 5 or level file missing {:.2}%, won {:.2}%, dead {:.3}%, gap board unshifted from the store {:.2}%",
        roots.len(), 100.0 * cnt[0] as f64 / tot as f64, 100.0 * cnt[1] as f64 / tot as f64, 100.0 * cnt[2] as f64 / tot as f64, 100.0 * cnt[3] as f64 / tot as f64, 100.0 * cnt[4] as f64 / tot as f64, 100.0 * cnt[5] as f64 / tot as f64, 100.0 * cnt[6] as f64 / tot as f64);
    let mass: f64 = roots.iter().map(|x| x.2 as f64).sum();
    for (name, q) in &codes { let r: Vec<(f64, f64, bool)> = roots.par_iter().zip(base.par_iter()).map(|(&(l, k, w), (qe, _))| { let mut c = [0u64; 7]; let qq = qvals(&st, &t, k, l, q.as_ref(), &mut c);
            let (be, bq) = (argmax(qe), argmax(&qq)); let loss = qe[be] - qe[bq]; (loss, w as f64 * loss, loss > 1e-12) }).collect();
        let n = r.len() as f64; let lw: f64 = r.iter().map(|x| x.1).sum();
        println!("  {name}: mean loss {:.3e} a decision, {:.3}% of decisions lose, largest {:.4}; mass-weighted loss {:.3e} a game over {mass:.3} visits a game",
            r.iter().map(|x| x.0).sum::<f64>() / n, 100.0 * r.iter().filter(|x| x.2).count() as f64 / n, r.iter().map(|x| x.0).fold(0f64, f64::max), lw); }
}
