//! envfit: supervised regression of an 8x6 n-tuple network on the exact win probabilities written by envit
//! (afterstate file: board u64, exact value f32, mass of the state f32 with the sign bit on the first record of a
//! state, reward f32). 10% of the states (hash of their first afterstate) are held out. The network has the shape and
//! the table rule of the score network (set G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP), its value is the win probability.
//!   envfit DATA F94_WEIGHTS OUT [key=value ...]
//! keys: passes=8  a0=0.5 a1=0.05 (total rate of the first and of the last pass, geometric in between; each of the
//!       64 weights moves by rate / 64 x error)  mode=0 unweighted records, 1 records drawn in proportion to the mass
//!       of their state, 2 half and half  tc=1 temporal-coherence rates (rate of a weight x |sum of errors| / sum of
//!       |errors|)  ntrain=N nhold=N (most records kept, by a hash of the states: nested subsets)  seed=1  fresh=1
//!       init=1 (start of every weight: init x mean target of its table / 64; 0 = a board with unseen features is
//!       worth less)  nprobe=2e6 (probe states made, a tenth is held out)
//! Metrics on the held-out states with 2 moves or more: agreement (the pick has the best exact value), regret (best
//! exact value minus exact value of the pick), both per state and weighted by the mass of the state.
use g2048::board::{max_exp, Rng, Tables};
use std::collections::HashMap;
use g2048::net::{idx8, load_f32_tables, syms, tile_sum, Net};
use rayon::prelude::*;
use std::io::{Read, Seek, SeekFrom, Write};

const TL: usize = 8 << 24;
const NT: usize = 11;
fn mix(mut x: u64) -> u64 { x ^= x >> 30; x = x.wrapping_mul(0xbf58476d1ce4e5b9); x ^= x >> 27; x = x.wrapping_mul(0x94d049bb133111eb); x ^ (x >> 31) }
fn n14(b: u64) -> u32 { (0..16).filter(|i| (b >> (4 * i)) & 15 == 14).count() as u32 }
/// band of a state (a move keeps the tile sum): 0 = tile sum below 32512, 1 = below 32768, 2 = 32768 or more with
/// one 16384 (no move can make the 32768), 3 = 32768 or more with two 16384
fn band(af: u64) -> usize { let s = tile_sum(af); if s < 32512 { 0 } else if s < 32768 { 1 } else if n14(af) < 2 { 2 } else { 3 } }

/// records of a set of states. g: index of the first record of each state, then the number of records
#[derive(Default)]
struct Set { af: Vec<u64>, v: Vec<f32>, m: Vec<f32>, r: Vec<f32>, g: Vec<u32> }

/// A probe: a state built as the best recorded afterstate of a group plus a new tile (cell and tile from a hash,
/// 2 at 90%), with all its legal moves. v: the exact value of each move when its afterstate has a record somewhere
/// in the file (NaN when it has none). m: the mass of the parent state. States with a move that makes the 32768
/// are not probes.
struct Probe { n: u8, af: [u64; 4], r: [f32; 4], v: [f32; 4], m: f32 }
fn probe_of(t: &Tables, af: u64, m: f32) -> Option<Probe> {
    let h = mix(af ^ 0x9d0be); let ne = (0..16).filter(|c| (af >> (4 * c)) & 15 == 0).count() as u64; if ne == 0 { return None; }
    let mut k = (h >> 20) % ne; let tile = if (h >> 8) % 10 == 0 { 2u64 } else { 1 }; let mut s = af;
    for c in 0..16 { if (af >> (4 * c)) & 15 == 0 { if k == 0 { s = af | tile << (4 * c); break; } k -= 1; } }
    let mut p = Probe { n: 0, af: [0; 4], r: [0.0; 4], v: [f32::NAN; 4], m };
    for d in 0..4 { let (a, r) = t.mv(s, d); if a == s { continue; } if max_exp(a) == 15 { return None; } p.af[p.n as usize] = a; p.r[p.n as usize] = r as f32; p.n += 1; }
    if p.n == 0 { None } else { Some(p) }
}
#[derive(Default)] struct Hx(u64);
impl std::hash::Hasher for Hx { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) { unreachable!() } fn write_u64(&mut self, x: u64) { self.0 = mix(x); } }
type Map = HashMap<u64, f32, std::hash::BuildHasherDefault<Hx>>;

/// One pass over the file: training set, held-out set, and the held-out probes (one group in `pdiv` gives a probe;
/// the records of its moves come later in the file, which is written by rising tile sum; a probe is held out when
/// the first of its moves with a record hashes to the held-out tenth, the rule of the groups).
fn read(path: &str, ntrain: f64, nhold: f64, sample: Option<&str>, t: &Tables, pdiv: u64) -> (Set, Set, u64, Vec<Probe>) {
    let mut map = Map::default(); let mut probes: Vec<Probe> = Vec::new(); let (mut gb, mut gv, mut gm) = (0u64, -1f32, 0f32);
    let mut smp = sample.map(|p| std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(p).unwrap()));
    let total = std::fs::metadata(path).expect("data").len() / 20;
    let pt = (ntrain / (0.9 * total as f64)).min(1.0); let ph = (nhold / (0.1 * total as f64)).min(1.0);
    let mut f = std::fs::File::open(path).unwrap();
    let (mut tr, mut ho) = (Set::default(), Set::default()); let mut buf = vec![0u8; 20 << 16]; let mut dest = 0u8;
    let cap = (ntrain.min(0.9 * total as f64) * 1.03) as usize + 1024;
    tr.af.reserve(cap); tr.v.reserve(cap); tr.m.reserve(cap);
    loop {
        let mut got = 0;
        while got < buf.len() { let k = f.read(&mut buf[got..]).unwrap(); if k == 0 { break; } got += k; }
        for c in buf[..got].chunks_exact(20) {
            let af = u64::from_le_bytes(c[0..8].try_into().unwrap()); let v = f32::from_le_bytes(c[8..12].try_into().unwrap());
            let m = f32::from_le_bytes(c[12..16].try_into().unwrap()); let r = f32::from_le_bytes(c[16..20].try_into().unwrap());
            if m.is_sign_negative() {
                if gv >= 0.0 && mix(gb ^ 0x77) % pdiv == 0 { if let Some(p) = probe_of(t, gb, gm) { for k in 0..p.n as usize { map.entry(p.af[k]).or_insert(f32::NAN); } probes.push(p); } }
                gv = -1.0; gm = m.abs();
                let h = mix(af); let u = (mix(h ^ 0x51ed) >> 11) as f64 / (1u64 << 53) as f64;
                dest = if h % 10 == 0 { if u < ph { 2 } else { 0 } } else if u < pt { 1 } else { 0 };
                if dest == 1 { tr.g.push(tr.af.len() as u32); } if dest == 2 { ho.g.push(ho.af.len() as u32); }
            }
            if v > gv { gv = v; gb = af; }
            if !map.is_empty() { if let Some(x) = map.get_mut(&af) { *x = v; } }
            if dest != 0 { if let Some(o) = smp.as_mut() { o.write_all(c).unwrap(); } }
            if dest == 1 { tr.af.push(af); tr.v.push(v); tr.m.push(m.abs()); }
            if dest == 2 { ho.af.push(af); ho.v.push(v); ho.m.push(m.abs()); ho.r.push(r); }
        }
        if got < buf.len() { break; }
    }
    tr.g.push(tr.af.len() as u32); ho.g.push(ho.af.len() as u32);
    let made = probes.len(); let mut norec = 0usize;
    for p in probes.iter_mut() { for k in 0..p.n as usize { p.v[k] = map[&p.af[k]]; } }
    probes.retain(|p| match (0..p.n as usize).find(|&k| !p.v[k].is_nan()) { None => { norec += 1; false }, Some(k) => mix(p.af[k]) % 10 == 0 });
    println!("probes: {} states made (1 group in {}), {} with no recorded move, {} held out with a recorded move", made, pdiv, norec, probes.len());
    (tr, ho, total, probes)
}

/// the 64 weight addresses of an afterstate (symmetry outer, pattern inner, as Net::v)
#[inline(always)] fn feat(rule: &Net, af: u64, out: &mut [u32]) {
    let base = rule.stage_base(af);
    for (s, x) in syms(af).into_iter().enumerate() { let i = idx8(x); for p in 0..8 { out[8 * s + p] = (base + ((p << 24) | i[p])) as u32; } }
}
#[inline(always)] fn val(rule: &Net, w: &[f32], af: u64) -> f32 {
    let mut ix = [0u32; 64]; feat(rule, af, &mut ix); let mut p = 0f32; for &i in &ix { p += unsafe { *w.get_unchecked(i as usize) }; } p
}
fn vals(rule: &Net, w: &[f32], afs: &[u64]) -> Vec<f32> { afs.par_iter().map(|&a| val(rule, w, a)).collect() }

/// temporal-coherence state: sum of the errors and sum of their absolute values, per weight
struct Tc { e: Vec<f32>, a: Vec<f32> }

/// one pass of n updates. `order(k)` gives the record of update k. Returns the sum of the squared errors.
fn pass(rule: &Net, w: &mut [f32], tr: &Set, order: &mut dyn FnMut(usize) -> usize, n: usize, rate: f32, mut tc: Option<&mut Tc>) -> f64 {
    use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
    const B: usize = 16; let mut idx = [0u32; 64 * B]; let mut rec = [0usize; B]; let (mut sse, mut k) = (0f64, 0usize);
    let wp = w.as_mut_ptr();
    while k < n {
        let nb = B.min(n - k);
        for j in 0..nb {
            rec[j] = order(k + j); feat(rule, tr.af[rec[j]], &mut idx[64 * j..64 * j + 64]);
            for q in 0..64 { unsafe { _mm_prefetch(wp.add(idx[64 * j + q] as usize) as *const i8, _MM_HINT_T0); } }
        }
        for j in 0..nb {
            let ix = &idx[64 * j..64 * j + 64]; let mut p = 0f32;
            for &i in ix { p += unsafe { *wp.add(i as usize) }; }
            let err = tr.v[rec[j]] - p; sse += (err as f64) * (err as f64);
            match tc.as_deref_mut() {
                None => { let d = rate * err; for &i in ix { unsafe { *wp.add(i as usize) += d; } } }
                Some(t) => for &i in ix { let i = i as usize; unsafe {
                    let (e, a) = (t.e.get_unchecked_mut(i), t.a.get_unchecked_mut(i));
                    let c = if *a == 0.0 { 1.0 } else { e.abs() / *a };
                    *wp.add(i) += rate * c * err; *e += err; *a += err.abs(); } },
            }
        }
        k += nb;
    }
    sse
}

const BN: [&str; 6] = ["32276..32512", "32512..32768", ">=32768 one 16384", ">=32768 two 16384", ">=32768 all", "all"];
/// rows of a state of band b in the tables: its band, the union of bands 2 and 3, and all
fn rows(b: usize) -> ([usize; 3], usize) { if b >= 2 { ([b, 4, 5], 3) } else { ([b, 5, 5], 2) } }

/// Held-out metrics of a picker. `score`: what the picker maximizes, per record. `pred`: its value as a win
/// probability, per record (None: no error column). `keep`: the states that count (None: all). Returns
/// (rmse, agreement, regret, weighted agreement, weighted regret) of the row "all".
fn metrics(name: &str, ho: &Set, score: &[f32], pred: Option<&[f32]>, keep: Option<&[bool]>, print: bool) -> [f64; 5] {
    // per row: 0 states, 1 agree, 2 regret, 3 regret of a random pick, 4 mass, 5 mass x agree, 6 mass x regret,
    // 7 records, 8 squared error, 9 mass of the records, 10 mass x squared error, 11 states with one move
    let mut a = [[0f64; 12]; 6];
    for s in 0..ho.g.len() - 1 {
        if keep.map_or(false, |k| !k[s]) { continue; }
        let (i0, i1) = (ho.g[s] as usize, ho.g[s + 1] as usize); let b = band(ho.af[i0]); let m = ho.m[i0] as f64;
        let (mut best, mut pick, mut sum) = (f32::NEG_INFINITY, i0, 0f64);
        for i in i0..i1 { best = best.max(ho.v[i]); sum += ho.v[i] as f64; if score[i] > score[pick] { pick = i; } }
        let reg = (best - ho.v[pick]) as f64; let rnd = best as f64 - sum / (i1 - i0) as f64;
        let (rs, nr) = rows(b);
        for &r in &rs[..nr] {
            let x = &mut a[r];
            if i1 - i0 >= 2 { x[0] += 1.0; x[1] += (reg <= 0.0) as u8 as f64; x[2] += reg; x[3] += rnd; x[4] += m; x[5] += m * (reg <= 0.0) as u8 as f64; x[6] += m * reg; } else { x[11] += 1.0; }
            if let Some(p) = pred { for i in i0..i1 { let e = (p[i] - ho.v[i]) as f64; x[7] += 1.0; x[8] += e * e; x[9] += m; x[10] += m * e * e; } }
        }
    }
    if print {
        println!("== {name}");
        println!("{:<20} {:>9} {:>8} {:>9} {:>9} {:>9} | {:>8} {:>9} {:>10} | {:>8} {:>8}", "band of tile sum", "states", "1 move", "agree", "regret", "random", "agree w", "regret w", "sum m*reg", "rmse", "rmse w");
        for r in 0..6 { let x = &a[r]; let n = x[0].max(1.0); let m = x[4].max(1e-300);
            println!("{:<20} {:>9} {:>8} {:>9.4} {:>9.5} {:>9.5} | {:>8.4} {:>9.5} {:>10.6} | {:>8.4} {:>8.4}", BN[r], x[0], x[11], x[1] / n, x[2] / n, x[3] / n, x[5] / m, x[6] / m, x[6],
                (x[8] / x[7].max(1.0)).sqrt(), (x[10] / x[9].max(1e-300)).sqrt()); }
    }
    let x = &a[5];
    [(x[8] / x[7].max(1.0)).sqrt(), x[1] / x[0].max(1.0), x[2] / x[0].max(1.0), x[5] / x[4].max(1e-300), x[6] / x[4].max(1e-300)]
}

/// how well a score predicts the exact value after the best affine map, per band: sd of the target, correlation,
/// rmse of the affine fit (per record, unweighted)
fn affine(name: &str, ho: &Set, score: &[f32]) {
    let mut a = [[0f64; 6]; 6];
    for i in 0..ho.af.len() { let b = band(ho.af[i]); let (x, y) = (score[i] as f64, ho.v[i] as f64);
        let (rs, nr) = rows(b);
        for &r in &rs[..nr] { let q = &mut a[r]; q[0] += 1.0; q[1] += x; q[2] += y; q[3] += x * x; q[4] += x * y; q[5] += y * y; } }
    println!("== {name}: value as a predictor of the exact win probability after the best affine map (records, unweighted)");
    println!("{:<20} {:>10} {:>10} {:>10} {:>10} {:>12}", "band of tile sum", "records", "mean", "sd target", "corr", "rmse of fit");
    for r in 0..6 { let q = &a[r]; let n = q[0].max(1.0); let (mx, my) = (q[1] / n, q[2] / n);
        let (vx, vy, cxy) = (q[3] / n - mx * mx, q[5] / n - my * my, q[4] / n - mx * my); let c = cxy / (vx * vy).sqrt().max(1e-300);
        println!("{:<20} {:>10} {:>10.4} {:>10.4} {:>10.4} {:>12.4}", BN[r], q[0], my, vy.max(0.0).sqrt(), c, (vy * (1.0 - c * c)).max(0.0).sqrt()); }
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let t0 = std::time::Instant::now();
    let key = |k: &str, d: f64| -> f64 { a.iter().skip(4).find_map(|s| s.strip_prefix(&format!("{k}=")).map(|v| v.parse::<f64>().expect("number"))).unwrap_or(d) };
    let (passes, a0, a1) = (key("passes", 8.0) as usize, key("a0", 0.5), key("a1", 0.05)); let mode = key("mode", 0.0) as u8; let tc_on = key("tc", 0.0) != 0.0;
    let (ntrain, nhold, seed) = (key("ntrain", 1e18), key("nhold", 2e7), key("seed", 1.0) as u64);
    println!("envfit {} | passes {passes} rate {a0} to {a1} mode {mode} tc {tc_on} ntrain {ntrain:e} nhold {nhold:e} seed {seed}", a[1]);
    // sample=PATH (an argument, not a number): the kept records are also written to PATH in the same format, then stop
    let sample: Option<&str> = a.iter().skip(4).find_map(|s| s.strip_prefix("sample="));
    let t = Tables::new(); let total0 = std::fs::metadata(&a[1]).expect("data").len() / 20;
    let pdiv = ((total0 as f64 / key("nprobe", 2e6)) as u64).max(1);
    let (tr, ho, total, pr) = read(&a[1], ntrain, nhold, sample, &t, pdiv);
    println!("{} records in the file | training: {} states, {} records | held out: {} states, {} records | {:.0} s", total, tr.g.len() - 1, tr.af.len(), ho.g.len() - 1, ho.af.len(), t0.elapsed().as_secs_f64());
    if sample.is_some() { println!("sample written | {:.0} s", t0.elapsed().as_secs_f64()); return; }
    let rule = { let mut n = Net::from_weights(vec![0.0f32; NT * TL], "8x6"); n.w = Vec::new().into(); n };
    // tables in use, mean target per table, mean target and mass per band
    let mut cnt = [0u64; NT]; let mut sum = [0f64; NT];
    for i in 0..tr.af.len() { let t = rule.stage_base(tr.af[i]) / TL; cnt[t] += 1; sum[t] += tr.v[i] as f64; }
    let tabs: Vec<usize> = (0..NT).filter(|&t| cnt[t] > 0).collect();
    for &t in &tabs { println!("table {t}: {} training records, mean target {:.4}", cnt[t], sum[t] / cnt[t] as f64); }
    for (i, &af) in ho.af.iter().enumerate() { assert!(cnt[rule.stage_base(af) / TL] > 0, "held-out record {i} reads a table without training records"); }
    let zero = tr.m.iter().filter(|&&m| m == 0.0).count(); let msum: f64 = tr.m.iter().map(|&m| m as f64).sum();
    println!("training records with mass 0: {} ({:.3}), sum of the masses of the training records {:.4}", zero, zero as f64 / tr.af.len().max(1) as f64, msum);

    // the score network as picker (reward + value), then its memory is given back
    let mut f94sc: Option<Vec<f32>> = None; let mut f94pr: Option<Vec<[f32; 4]>> = None;
    if a[2] != "-" {
        let f94 = Net::from_weights(load_f32_tables(&a[2], TL, &tabs), "8x6");
        let v: Vec<f32> = ho.af.par_iter().map(|&x| f94.v(x)).collect();
        let sc: Vec<f32> = v.iter().zip(&ho.r).map(|(v, r)| v + r).collect();
        metrics("RECORDED MOVES ONLY: f94 as picker (reward + value), held-out states", &ho, &sc, None, None, true);
        affine("f94 value", &ho, &v);
        let ex: Vec<f32> = ho.v.clone(); metrics("check: exact values as picker", &ho, &ex, Some(&ex), None, true);
        let ps = pscore(&pr, true, |x| f94.v(x)); pm("PROBES: f94 as picker (reward + value) over all legal moves", &pr, &ps, None, None, true); f94pr = Some(ps);
        println!("f94 done | {:.0} s", t0.elapsed().as_secs_f64()); f94sc = Some(sc);
    }
    // held-out states none of whose afterstates is a training record
    let fresh: Option<Vec<bool>> = if key("fresh", 1.0) != 0.0 && tr.af.len() <= 80_000_000 {
        let mut s = tr.af.clone(); s.par_sort_unstable();
        let seen: Vec<bool> = ho.af.par_iter().map(|x| s.binary_search(x).is_ok()).collect();
        let f: Vec<bool> = (0..ho.g.len() - 1).map(|k| !(ho.g[k] as usize..ho.g[k + 1] as usize).any(|i| seen[i])).collect();
        println!("held-out records whose afterstate is also a training record: {:.4} | held-out states with no such record: {:.4}",
            seen.iter().filter(|&&x| x).count() as f64 / seen.len().max(1) as f64, f.iter().filter(|&&x| x).count() as f64 / f.len().max(1) as f64);
        if let Some(sc) = &f94sc { metrics("f94 as picker, held-out states with no afterstate among the training records", &ho, sc, None, Some(&f), true); }
        Some(f) } else { None };
    let pfresh: Option<Vec<bool>> = if key("fresh", 1.0) != 0.0 && tr.af.len() <= 80_000_000 {
        let mut s = tr.af.clone(); s.par_sort_unstable();
        let f: Vec<bool> = pr.par_iter().map(|p| !(0..p.n as usize).any(|k| !p.v[k].is_nan() && s.binary_search(&p.af[k]).is_ok())).collect();
        println!("probes with no recorded move among the training records: {:.4}", f.iter().filter(|&&x| x).count() as f64 / f.len().max(1) as f64);
        Some(f) } else { None };

    // the network: every weight of a table in use starts at the mean target of the table / 64
    let mut w = vec![0.0f32; NT * TL]; g2048::net::advise_huge(w.as_mut_ptr(), w.len());
    let init = key("init", 1.0); println!("start of the weights: {init} x mean target of the table / 64");
    for &t in &tabs { let x = (init * sum[t] / cnt[t] as f64 / 64.0) as f32; w[t * TL..(t + 1) * TL].par_iter_mut().for_each(|y| *y = x); }
    let mut tc = if tc_on { Some(Tc { e: vec![0.0f32; NT * TL], a: vec![0.0f32; NT * TL] }) } else { None };
    let n = tr.af.len(); let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xfeed);
    let mut perm: Vec<u32> = if mode != 1 { (0..n as u32).collect() } else { Vec::new() };
    let cum: Vec<f64> = if mode != 0 { let mut c = 0f64; tr.m.iter().map(|&m| { c += m as f64; c }).collect() } else { Vec::new() };
    let p0 = vals(&rule, &w, &ho.af); let m0 = metrics("", &ho, &p0, Some(&p0), None, false);
    let q0 = pm("", &pr, &pscore(&pr, false, |x| val(&rule, &w, x)), None, None, false);
    println!("pass   rate    train rmse | held-out records: rmse, and among recorded moves agree   regret   agree w   regret w | probes: has   same   regret   same w   regret w | seconds");
    println!("{:4}   {:.4}   {:10} | {:.4}   {:.4}   {:.5}   {:.4}   {:.5} | {:.4}   {:.4}   {:.5}   {:.4}   {:.5} | {:.0}", 0, 0.0, "-", m0[0], m0[1], m0[2], m0[3], m0[4], q0[0], q0[1], q0[2], q0[3], q0[4], t0.elapsed().as_secs_f64());
    for ps in 0..passes {
        let rate = if passes > 1 { a0 * (a1 / a0).powf(ps as f64 / (passes - 1) as f64) } else { a0 };
        if mode != 1 { for i in (1..n).rev() { let j = (rng.next() % (i as u64 + 1)) as usize; perm.swap(i, j); } }
        let tot = cum.last().copied().unwrap_or(0.0);
        let mut order = |k: usize| -> usize {
            if mode == 0 || (mode == 2 && k % 2 == 0) { perm[k] as usize }
            else { let u = (rng.next() >> 11) as f64 / (1u64 << 53) as f64 * tot; cum.partition_point(|&c| c <= u).min(n - 1) } };
        let sse = pass(&rule, &mut w, &tr, &mut order, n, (rate / 64.0) as f32, tc.as_mut());
        let p = vals(&rule, &w, &ho.af); let m = metrics("", &ho, &p, Some(&p), None, false);
        let q = pm("", &pr, &pscore(&pr, false, |x| val(&rule, &w, x)), None, None, false);
        println!("{:4}   {:.4}   {:10.4} | {:.4}   {:.4}   {:.5}   {:.4}   {:.5} | {:.4}   {:.4}   {:.5}   {:.4}   {:.5} | {:.0}", ps + 1, rate, (sse / n as f64).sqrt(), m[0], m[1], m[2], m[3], m[4], q[0], q[1], q[2], q[3], q[4], t0.elapsed().as_secs_f64());
        std::io::stdout().flush().unwrap();
    }
    let p = vals(&rule, &w, &ho.af);
    metrics("RECORDED MOVES ONLY: supervised network as picker (value alone), held-out states", &ho, &p, Some(&p), None, true);
    if let Some(f) = &fresh { metrics("supervised network, held-out states with no afterstate among the training records", &ho, &p, Some(&p), Some(f), true); }
    let ps = pscore(&pr, false, |x| val(&rule, &w, x));
    pm("PROBES: supervised network as picker (value alone) over all legal moves", &pr, &ps, None, None, true);
    if let Some(fs) = &f94pr {
        pm("PROBES, common set (both picks have a record): f94", &pr, fs, Some(&ps), None, true);
        pm("PROBES, common set (both picks have a record): supervised network", &pr, &ps, Some(fs), None, true);
        if let Some(f) = &pfresh {
            pm("PROBES with no recorded move among the training records, common set: f94", &pr, fs, Some(&ps), Some(f), true);
            pm("PROBES with no recorded move among the training records, common set: supervised network", &pr, &ps, Some(fs), Some(f), true); }
    }
    if a[3] != "-" {
        let mut o = std::fs::File::create(&a[3]).unwrap(); o.set_len((4 * NT * TL) as u64).unwrap();
        for &t in &tabs { o.seek(SeekFrom::Start((4 * t * TL) as u64)).unwrap();
            o.write_all(unsafe { std::slice::from_raw_parts(w.as_ptr().add(t * TL) as *const u8, 4 * TL) }).unwrap(); }
        println!("wrote tables {tabs:?} of {NT} to {} (sparse file)", a[3]);
    }
    println!("done | {:.0} s", t0.elapsed().as_secs_f64());
}

fn pick(sc: &[f32; 4], n: usize) -> usize { let mut b = 0; for k in 1..n { if sc[k] > sc[b] { b = k; } } b }
/// scores of the moves of the probes: value of the afterstate, plus the reward when `reward`
fn pscore(pr: &[Probe], reward: bool, f: impl Fn(u64) -> f32 + Sync) -> Vec<[f32; 4]> {
    pr.par_iter().map(|p| { let mut s = [f32::NEG_INFINITY; 4]; for k in 0..p.n as usize { s[k] = f(p.af[k]) + if reward { p.r[k] } else { 0.0 }; } s }).collect()
}
/// Probe metrics of a picker that takes the best score over ALL legal moves. "has": its pick has a record. "same":
/// its pick is the best recorded move (a pick with no record counts as different). "counted": the states where its
/// pick has a record (and the pick of `other` too, when given: the common set of two pickers); agreement and
/// regret (best recorded value minus value of the pick) are means over the counted states. w: weighted by mass.
/// Returns (has, same, regret, same w, regret w) of the row "all".
fn pm(name: &str, pr: &[Probe], sc: &[[f32; 4]], other: Option<&[[f32; 4]]>, keep: Option<&[bool]>, print: bool) -> [f64; 5] {
    // 0 states, 1 has, 2 same, 3 counted, 4 agree, 5 regret, 6 mass, 7 mass has, 8 mass same, 9 mass counted, 10 mass agree, 11 mass regret, 12 moves, 13 records
    let mut a = [[0f64; 14]; 6];
    for (i, p) in pr.iter().enumerate() {
        if keep.map_or(false, |k| !k[i]) { continue; }
        let n = p.n as usize; let m = p.m as f64; let k = pick(&sc[i], n); let has = !p.v[k].is_nan();
        let oth = other.map_or(true, |o| !p.v[pick(&o[i], n)].is_nan());
        let nrec = (0..n).filter(|&j| !p.v[j].is_nan()).count();
        let best = (0..n).filter(|&j| !p.v[j].is_nan()).map(|j| p.v[j]).fold(f32::NEG_INFINITY, f32::max);
        let same = has && p.v[k] >= best; let (rs, nr) = rows(band(p.af[0]));
        for &r in &rs[..nr] {
            let x = &mut a[r]; x[0] += 1.0; x[6] += m; x[12] += n as f64; x[13] += nrec as f64;
            if has { x[1] += 1.0; x[7] += m; } if same { x[2] += 1.0; x[8] += m; }
            if has && oth { let reg = (best - p.v[k]) as f64; x[3] += 1.0; x[4] += same as u8 as f64; x[5] += reg; x[9] += m; x[10] += m * same as u8 as f64; x[11] += m * reg; }
        }
    }
    if print {
        println!("== {name}");
        println!("{:<20} {:>8} {:>6} {:>6} {:>7} {:>7} {:>8} {:>7} {:>9} | {:>7} {:>7} {:>8} {:>7} {:>9}", "band of tile sum", "states", "moves", "recs", "has", "same", "counted", "agree", "regret", "has w", "same w", "count w", "agree w", "regret w");
        for r in 0..6 { let x = &a[r]; let n = x[0].max(1.0); let c = x[3].max(1.0); let m = x[6].max(1e-300); let cm = x[9].max(1e-300);
            println!("{:<20} {:>8} {:>6.2} {:>6.2} {:>7.4} {:>7.4} {:>8} {:>7.4} {:>9.5} | {:>7.4} {:>7.4} {:>8.4} {:>7.4} {:>9.5}", BN[r], x[0], x[12] / n, x[13] / n, x[1] / n, x[2] / n, x[3], x[4] / c, x[5] / c,
                x[7] / m, x[8] / m, x[9] / m, x[10] / cm, x[11] / cm); }
    }
    let x = &a[5];
    [x[1] / x[0].max(1.0), x[2] / x[0].max(1.0), x[5] / x[3].max(1.0), x[8] / x[6].max(1e-300), x[11] / x[9].max(1e-300)]
}
