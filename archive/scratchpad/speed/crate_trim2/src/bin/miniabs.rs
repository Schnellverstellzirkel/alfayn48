//! miniabs: do the small tiles matter? On the small free-table game of minifree (R rows by 4 columns, K anonymous
//! blocks that slide and never merge, the other cells hold tiles below 2^G, the goal is a tile 2^G), solved exactly,
//! it measures how much the value and the best move change when one small tile changes or moves (A1), how well
//! abstractions that forget the small tiles group the states that optimal play visits (A2), how well the policy of
//! an abstraction plays the real game (A3) and how much an abstraction shrinks the envelope of visited states (A4).
//!   miniabs ROWS G K [--f32] [--wmin 1e-12] [--emin E] [--a2 a1,a2,..] [--a3 x,a2,a2q,a2v,..] [--a4 x,a2,c2,..]
//! --wmin: A1 uses the states with a visit probability above it (1 = skip A1). --a2, --a3, --a4: the abstractions of each
//! part ('' = skip). In --a3, a2 = majority move of the class, a2q = move with the best mean value, a2v = table of class values
//! (the v policies keep the value table in memory: small models only, or one policy at a time).
//! Values of all layers are kept as u16 (steps of 1.5e-5), or as f32 with --f32. Best moves are kept exactly.
//! An abstraction is a letter and the largest small tile exponent: a2 = kind a with tiles 2 and 4 small.
//!   a: cells of the blocks and of the large tiles, and the count of each small tile (their cells are forgotten)
//!   b: cells of the blocks and of the large tiles, and the count of empty cells
//!   c: every cell, all small tiles seen as one tile
//!   d: cells of the blocks and of the large tiles, and the number of small tiles in each row and in each column
//!   x: the board itself (no abstraction)
//! A capital letter (A2) applies the abstraction only to the boards with at least --emin empty cells.
use rayon::prelude::*;
use std::collections::HashMap;
const W: u8 = 15;
#[derive(Default, Clone, Copy)] struct H64(u64);
impl std::hash::Hasher for H64 { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u64(&mut self, x: u64) { let z = (x ^ x >> 31).wrapping_mul(0x9E3779B97F4A7C15); self.0 = z ^ z >> 29; } }
type Map<V> = HashMap<u64, V, std::hash::BuildHasherDefault<H64>>;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let k: usize = a[3].parse().unwrap();
    let flag = |f: &str| a.iter().any(|x| x == f); let opt = |f: &str| a.iter().position(|x| x == f).map(|i| a[i + 1].clone());
    let emin: usize = opt("--emin").map_or(0, |x| x.parse().unwrap()); let f32mode = flag("--f32"); let wmin: f64 = opt("--wmin").map_or(1e-12, |x| x.parse().unwrap());
    let nc = rows * 4; let n = nc - k; assert!(g >= 3 && g <= 7 && nc <= 12);
    let masks: Vec<u32> = (0u32..1 << nc).filter(|m| m.count_ones() as usize == k).collect(); let nm = masks.len();
    let mut midx = vec![u32::MAX; 1 << nc]; for (i, &m) in masks.iter().enumerate() { midx[m as usize] = i as u32; }
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !merged && e != W && out[no - 1] == e { out[no - 1] = e + 1; merged = true; } else { out[no] = e; no += 1; merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
        o };
    // (mask index, code of the free cells in increasing cell order), None when a tile 2^g or above exists
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> { let (mut m, mut x, mut j) = (0u32, 0usize, 0usize);
        for c in 0..nc { if b[c] == W { m |= 1 << c; } else { if b[c] as usize >= g { return None; } x += b[c] as usize * pw[j]; j += 1; } }
        Some((midx[m as usize] as usize, x)) };
    let board = |mi: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; let mut y = x; for c in 0..nc { if masks[mi] >> c & 1 == 1 { b[c] = W; } else { b[c] = (y % g) as u8; y /= g; } } b };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    let t0 = std::time::Instant::now();
    // the spawns after the afterstate a2 of code x: (position in the next layer with a 2, position two layers up with a 4)
    let spawns = |a2: &[u8; 16], x: usize| -> ([(u32, u32); 12], usize) { let mut s = [(0u32, 0u32); 12]; let (mut ne, mut j) = (0, 0);
        for c in 0..nc { if a2[c] == W { continue; } if a2[c] == 0 { s[ne] = (pos[x + pw[j]], pos[x + 2 * pw[j]]); ne += 1; } j += 1; }
        (s, ne) };
    let eval = |b: &[u8; 16], v1: &[f32], v2: &[f32], l1: usize, l2: usize| -> (f32, u8) { let (mut best, mut bd) = (-1f64, 0u8);
        for d in 0..4 { let a2 = mv(b, d); if a2 == *b { continue; }
            let v = match code(&a2) { None => 1.0, Some((m2, x2)) => { let (s, ne) = spawns(&a2, x2); let mut t = 0f64;
                for &(i1, i2) in &s[..ne] { t += 0.9 * v1[m2 * l1 + i1 as usize] as f64 + 0.1 * v2[m2 * l2 + i2 as usize] as f64; } t / ne as f64 } };
            if v > best { best = v; bd = d as u8; } }
        (best.max(0.0) as f32, bd) };
    // vq: the values of every layer in steps of 1/65535, pp: the best moves, four states per byte
    let mut vq: Vec<Vec<u16>> = vec![Vec::new(); hmax + 3]; let mut pp: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; }
        let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let r: Vec<(f32, u8)> = (0..nm * l.len()).into_par_iter().map(|i| eval(&board(i / l.len(), l[i % l.len()] as usize), &val[h + 1], &val[h + 2], l1, l2)).collect();
        val[h] = r.iter().map(|x| x.0).collect(); pp[h] = r.par_chunks(4).map(|c| c.iter().enumerate().map(|(j, x)| x.1 << (2 * j)).sum::<u8>()).collect();
        if !f32mode { vq[h] = r.par_iter().map(|x| (x.0 as f64 * 65535.0).round() as u16).collect(); if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); } }
    }
    let states = nm * per; let el = || t0.elapsed().as_secs_f64();
    println!("{} rows, G = {}, {} blocks, {} free cells, {} layouts: {} states, largest layer {} states, solved in {:.0} s", rows, g, k, n, nm, states, nm * lay.iter().map(|l| l.len()).max().unwrap(), el());
    let show = |m: u32| (0..rows).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/");
    let start = |mi: usize| -> f64 { (0..n).map(|j| 0.9 * val[1][mi * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * val[2][mi * lay[2].len() + pos[2 * pw[j]] as usize] as f64).sum::<f64>() / n as f64 };
    let mut v: Vec<(f64, usize)> = (0..nm).map(|mi| (start(mi), mi)).collect(); v.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    let (opt_v, mi0) = v[0]; println!("best start layout {} with one spawn: optimum {:.6}", show(masks[mi0]), opt_v);
    let getv = |h: usize, i: usize| -> f64 { if f32mode { val[h][i] as f64 } else { vq[h][i] as f64 / 65535.0 } };
    let getp = |h: usize, i: usize| -> u8 { pp[h][i >> 2] >> (2 * (i & 3)) & 3 };
    // --- forward: exact visit probabilities from the start layout with one spawn, for `ns` players at once -------------
    // layer(h, mass) is called once per layer with the masses of its states (ns per state). It may remove mass (a state
    // outside a table) and returns the move of each player in each state (255: no legal move, the board is dead).
    const NONE: u32 = u32::MAX; const WIN: u32 = u32::MAX - 1;
    let forward = |ns: usize, layer: &mut dyn FnMut(usize, &mut [f64]) -> Vec<u8>| -> (Vec<f64>, Vec<f64>) {
        let mut am: Vec<Vec<f64>> = vec![Vec::new(); hmax + 3]; am[0] = vec![0.0; nm * ns]; for s in 0..ns { am[0][mi0 * ns + s] = 1.0; }
        let (mut win, mut dead) = (vec![0f64; ns], vec![0f64; ns]);
        for h in 1..=hmax { let len = lay[h].len(); if len == 0 { continue; }
            let a1 = &am[h - 1]; let a2: &[f64] = if h >= 2 { &am[h - 2] } else { &[] }; let (l1, l2) = (lay[h - 1].len(), if h >= 2 { lay[h - 2].len() } else { 0 });
            let mut mass = vec![0f64; nm * len * ns];
            mass.par_chunks_mut(ns).enumerate().for_each(|(i, o)| { let (mi, x) = (i / len, lay[h][i % len] as usize);
                let (mut y, mut ne) = (x, 1usize); let mut t = [0f64; 8];
                for j in 0..n { let e = y % g; y /= g;
                    if e == 0 { ne += 1; } else if e == 1 { if !a1.is_empty() { let p = (mi * l1 + pos[x - pw[j]] as usize) * ns; for s in 0..ns { t[s] += 0.9 * a1[p + s]; } } }
                    else if e == 2 && !a2.is_empty() { let p = (mi * l2 + pos[x - 2 * pw[j]] as usize) * ns; for s in 0..ns { t[s] += 0.1 * a2[p + s]; } } }
                for s in 0..ns { o[s] = t[s] / ne as f64; } });
            let mvs = layer(h, &mut mass);
            let mut a = vec![0f64; nm * len * ns]; const BLK: usize = 1 << 20;
            for i0 in (0..nm * len).step_by(BLK) { let i1 = (i0 + BLK).min(nm * len);
                let tg: Vec<[u32; 4]> = (i0..i1).into_par_iter().map(|i| { let mut t = [NONE; 4]; let mut need = 0u8;
                    for s in 0..ns { if mass[i * ns + s] > 0.0 && mvs[i * ns + s] < 4 { need |= 1 << mvs[i * ns + s]; } } if need == 0 { return t; }
                    let b = board(i / len, lay[h][i % len] as usize);
                    for d in 0..4 { if need >> d & 1 == 0 { continue; } let a2 = mv(&b, d);
                        t[d] = match code(&a2) { None => WIN, Some((m2, x2)) => (m2 * len) as u32 + pos[x2] }; }
                    t }).collect();
                for i in i0..i1 { for s in 0..ns { let m = mass[i * ns + s]; if m == 0.0 { continue; } let d = mvs[i * ns + s];
                    if d >= 4 { dead[s] += m; continue; } let t = tg[i - i0][d as usize];
                    if t == WIN { win[s] += m; } else { a[t as usize * ns + s] += m; } } } }
            am[h] = a; if h >= 2 { am[h - 2] = Vec::new(); } }
        (win, dead) };
    // the best move of a state, 255 when the board is dead
    let bestmv = |h: usize, i: usize, b: &[u8; 16]| -> u8 { let d = getp(h, i); if mv(b, d as usize) == *b { 255 } else { d } };
    // --- A1: one sample = (state, cell with a tile 2^e, variant). Variants: the tile one step up, one step down, moved to
    // the nearest empty cell in reading order, moved to a random empty cell. Statistics index ((e - 1) * 4 + variant) * 2 + weighting
    const NB: usize = 64;
    #[derive(Clone, Copy)] struct St { w: f64, s: f64, df: f64, il: f64, rg: f64, rb: f64, h: [f64; NB] }
    let st0 = St { w: 0.0, s: 0.0, df: 0.0, il: 0.0, rg: 0.0, rb: 0.0, h: [0.0; NB] };
    let bin = |x: f64| -> usize { if x < 1e-6 { 0 } else { (1 + ((x.log10() + 6.0) * 10.0) as usize).min(NB - 1) } };
    // exact value of the move d on the board b of layer h, -1 when the move is not legal
    let qv = |b: &[u8; 16], h: usize, d: usize| -> f64 { let a2 = mv(b, d); if a2 == *b { return -1.0; }
        match code(&a2) { None => 1.0, Some((m2, x2)) => { let (s, ne) = spawns(&a2, x2); let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len()); let mut t = 0f64;
            for &(i1, i2) in &s[..ne] { t += 0.9 * getv(h + 1, m2 * l1 + i1 as usize) + 0.1 * getv(h + 2, m2 * l2 + i2 as usize); } t / ne as f64 } } };
    let a1 = |h: usize, i: usize, m: f64, acc: &mut Vec<St>| { let len = lay[h].len(); let b = board(i / len, lay[h][i % len] as usize);
        let p = bestmv(h, i, &b); if p == 255 { return; } let v = getv(h, i);
        let emp: Vec<usize> = (0..nc).filter(|&c| b[c] == 0).collect();
        for c in 0..nc { let e = b[c] as usize; if e == 0 || b[c] == W || e > 5 { continue; }
            for var in 0..4 { let mut b2 = b; let mut h2 = h;
                match var { 0 => { if e + 1 >= g { continue; } b2[c] = e as u8 + 1; h2 = h + hv(e + 1) - hv(e); }
                    1 => { if e < 2 { continue; } b2[c] = e as u8 - 1; h2 = h + hv(e - 1) - hv(e); }
                    _ => { if emp.is_empty() { continue; }
                        let c2 = if var == 2 { *emp.iter().min_by_key(|&&x| (x as i64 - c as i64).abs()).unwrap() } else {
                            let mut z = ((h as u64) << 40 | (i as u64) << 4 | c as u64).wrapping_mul(0x9E3779B97F4A7C15); z = (z ^ z >> 29).wrapping_mul(0xBF58476D1CE4E5B9); emp[((z >> 33) % emp.len() as u64) as usize] };
                        b2[c] = 0; b2[c2] = e as u8; } }
                let (m2, x2) = code(&b2).unwrap(); let i2 = m2 * lay[h2].len() + pos[x2] as usize; let v2 = getv(h2, i2); let p2 = bestmv(h2, i2, &b2);
                let dv = (v - v2).abs(); let (mut il, mut rg) = (0.0, 0.0);
                if p2 != p && p2 != 255 { let q = qv(&b2, h2, p as usize); if q < 0.0 { il = 1.0; } else { rg = (v2 - q).max(0.0); } }
                for wt in 0..2 { if wt == 1 && m <= 1e-9 { continue; } let w = if wt == 0 { m } else { 1.0 }; let s = &mut acc[((e - 1) * 4 + var) * 2 + wt];
                    s.w += w; s.s += w * dv; if p2 != p { s.df += w; } s.il += w * il; s.rg += w * rg; if rg > 1e-3 { s.rb += w; } s.h[bin(dv)] += w; } } } };
    let mut st = vec![st0; 40];
    // --- pass 1: the optimal policy. Envelope = the states with a visit probability above 1e-9 ---------------------------
    const TH: [f64; 3] = [1e-7, 1e-8, 1e-9];
    let mut envl: Vec<(u16, u32, f64)> = Vec::new(); let mut cnt = [0u64; 4]; let mut msum = [0f64; 4];
    let r = forward(1, &mut |h, mass| { let len = lay[h].len();
        for (i, &m) in mass.iter().enumerate() { if m > 0.0 { cnt[3] += 1; msum[3] += m; for t in 0..3 { if m > TH[t] { cnt[t] += 1; msum[t] += m; } } if m > TH[2] { envl.push((h as u16, i as u32, m)); } } }
        let part = mass.par_iter().enumerate().filter(|x| *x.1 > wmin).fold(|| vec![st0; 40], |mut acc, (i, &m)| { a1(h, i, m, &mut acc); acc })
            .reduce(|| vec![st0; 40], |mut x, y| { for (p, q) in x.iter_mut().zip(&y) { p.w += q.w; p.s += q.s; p.df += q.df; p.il += q.il; p.rg += q.rg; p.rb += q.rb; for j in 0..NB { p.h[j] += q.h[j]; } } x });
        for (p, q) in st.iter_mut().zip(&part) { p.w += q.w; p.s += q.s; p.df += q.df; p.il += q.il; p.rg += q.rg; p.rb += q.rb; for j in 0..NB { p.h[j] += q.h[j]; } }
        mass.par_iter().enumerate().map(|(i, &m)| if m > 0.0 { bestmv(h, i, &board(i / len, lay[h][i % len] as usize)) } else { 255 }).collect() });
    println!("pass 1, optimal policy: win {:.6} + dead {:.6} = {:.9}; {} states visited, {:.2} moves per game, {:.0} s", r.0[0], r.1[0], r.0[0] + r.1[0], cnt[3], msum[3], el());
    for t in 0..3 { println!("   concrete envelope t = {:.0e}: {} states, {:.4}% of the visits outside", TH[t], cnt[t], 100.0 * (1.0 - msum[t] / msum[3])); }
    let pctl = |s: &St, q: f64| -> f64 { let mut c = 0.0; for j in 0..NB { c += s.h[j]; if c >= q * s.w { return if j == 0 { 0.0 } else { 10f64.powf(-6.0 + (j as f64 - 0.5) / 10.0) }; } } 1.0 };
    println!("A1. Change of the value when one tile changes. V of the changed board against V of the board. Values are stored in steps of {}.", if f32mode { "f32" } else { "1.5e-5" });
    println!("    regret = loss, on the changed board, of the move that is best on the board (0 when the best move is the same). Percentiles: 0 = below 1e-6, else +-12%.");
    for wt in 0..2 { println!("  {}", if wt == 0 { format!("weighted by the visit probability (states above {:e})", wmin) } else { "unweighted, states with a visit probability above 1e-9".to_string() });
        println!("  tile  change                 {}   mean|dV|    median       p90       p99   best move differs      not legal there   mean regret   regret > 0.001", if wt == 0 { "weight (tiles per game)" } else { "                samples" });
        for e in 1..=5usize { for var in 0..4 { let s = &st[((e - 1) * 4 + var) * 2 + wt]; if s.w == 0.0 { continue; }
            let lab = match var { 0 => format!("becomes {}", 1 << (e + 1)), 1 => format!("becomes {}", 1 << (e - 1)), 2 => "to nearest empty cell".to_string(), _ => "to random empty cell".to_string() };
            println!("  {:4}  {:<22} {:>23}   {:.6}   {:.1e}   {:.1e}   {:.1e}   {:16.2}%   {:17.2}%   {:.6}      {:8.2}%", 1 << e, lab, if wt == 0 { format!("{:.3}", s.w) } else { format!("{:.0}", s.w) },
                s.s / s.w, pctl(s, 0.5), pctl(s, 0.9), pctl(s, 0.99).min(1.0), 100.0 * s.df / s.w, 100.0 * s.il / s.w, s.rg / s.w, 100.0 * s.rb / s.w); } } }
    println!("A1 done, {:.0} s", el());
    // --- A2: abstractions on the envelope (visit probability above 1e-9) ------------------------------------------------
    let key = |kind: u8, sm: usize, b: &[u8; 16]| -> u64 { let mut big = 0u64; let mut cnt = [0u64; 8]; let mut rc = [0u64; 7]; let (mut ne, mut smk, mut all) = (0u64, 0u64, 0u64);
        for c in 0..nc { let e = b[c] as usize; all |= (e as u64) << (4 * c);
            if b[c] == W { big |= 7 << (3 * c); } else if e > sm { big |= ((e - sm) as u64) << (3 * c); } else if e == 0 { ne += 1; } else { cnt[e] += 1; rc[c / 4] += 1; rc[3 + c % 4] += 1; smk |= 1 << c; } }
        // capital letter: the abstraction applies only to boards with at least --emin empty cells, the other boards stay whole
        let kind = if kind.is_ascii_uppercase() { if (ne as usize) < emin { return all | 1 << 60; } kind.to_ascii_lowercase() } else { kind };
        match kind { b'a' => big | cnt[1] << 36 | cnt[2] << 40 | cnt[3] << 44 | cnt[4] << 48 | cnt[5] << 52, b'b' => big | ne << 36, b'c' => big | smk << 36,
            b'd' => big | rc[0] << 36 | rc[1] << 39 | rc[2] << 42 | rc[3] << 45 | rc[4] << 48 | rc[5] << 51 | rc[6] << 54, _ => all } };
    struct Rec { b: [u8; 16], m: f64, v: f32, p: u8, q: [f32; 4] }
    let recs: Vec<Rec> = envl.par_iter().map(|&(h, i, m)| { let (h, i) = (h as usize, i as usize); let len = lay[h].len(); let b = board(i / len, lay[h][i % len] as usize);
        let mut q = [0f32; 4]; for d in 0..4 { q[d] = qv(&b, h, d) as f32; } Rec { b, m, v: getv(h, i) as f32, p: bestmv(h, i, &b), q } }).collect();
    let mtot: f64 = recs.iter().map(|r| r.m).sum(); drop(envl);
    let a3l: Vec<(u8, usize, u8)> = opt("--a3").unwrap_or("x,a2,a2q,a2v,b2,b2q,b2v,c2,c2q,c2v,d2,d2q,d2v".to_string()).split(',').filter(|x| !x.is_empty())
        .map(|x| (x.as_bytes()[0], x[1..].trim_end_matches(|c| c == 'q' || c == 'v').parse().unwrap_or(0), if x.len() > 2 { x.as_bytes()[2] } else { b' ' })).collect();
    // the passes below need the best moves only, except the value tables (v), which read exact values outside the classes
    if !f32mode && !a3l.iter().any(|x| x.2 == b'v') { drop(std::mem::take(&mut vq)); }
    let getv2 = |h: usize, i: usize| -> f64 { if f32mode { val[h][i] as f64 } else { vq[h][i] as f64 / 65535.0 } };
    #[derive(Clone, Copy, Default)] struct Cl { w: f64, wv: f64, n: u32, mw: [f64; 4], wq: [f64; 4], vmin: f32, vmax: f32, p0: u8, mixed: bool }
    let build = |kind: u8, sm: usize| -> Map<Cl> { let mut mp: Map<Cl> = Map::default();
        for r in &recs { let c = mp.entry(key(kind, sm, &r.b)).or_insert(Cl { vmin: 2.0, vmax: -1.0, p0: 255, ..Default::default() });
            c.w += r.m; c.wv += r.m * r.v as f64; c.n += 1; c.vmin = c.vmin.min(r.v); c.vmax = c.vmax.max(r.v);
            if r.p < 4 { c.mw[r.p as usize] += r.m; if c.p0 == 255 { c.p0 = r.p; } else if c.p0 != r.p { c.mixed = true; }
                for d in 0..4 { c.wq[d] += r.m * (if r.q[d] >= 0.0 { r.q[d] } else { r.q[r.p as usize] }) as f64; } } }
        mp };
    let argmax = |x: &[f64; 4]| -> u8 { let mut bd = 0; for d in 1..4 { if x[d] > x[bd] { bd = d; } } bd as u8 };
    let plist = |f: &str, def: &str| -> Vec<(u8, usize)> { opt(f).unwrap_or(def.to_string()).split(',').filter(|x| !x.is_empty()).map(|x| (x.as_bytes()[0], x[1..].parse().unwrap_or(0))).collect() };
    println!("A2. Abstractions on the envelope: {} states with a visit probability above 1e-9, {:.3} visits per game. aN: kind a, tiles up to 2^N are small.", recs.len(), mtot);
    println!("    spread = |V - mean of the class| weighted by the visit probability. Loss estimate = sum over the visits of (best value - value of the class move), first order.");
    println!("  abs    classes  compression  mean spread  max spread  max range   classes with 2+ best moves   their mass   mass not on the majority move   loss est. majority   loss est. best mean value");
    for &(kind, sm) in &plist("--a2", "a1,a2,a3,a4,b1,b2,b3,b4,c2,c3,c4,d1,d2,d3,d4") { let mp = build(kind, sm);
        let (mut mad, mut maxdev, mut maxrg, mut mixm, mut nonmaj, mut rgm, mut rgq) = (0f64, 0f64, 0f32, 0f64, 0f64, 0f64, 0f64);
        for r in &recs { let c = &mp[&key(kind, sm, &r.b)]; let dev = (r.v as f64 - c.wv / c.w).abs(); mad += r.m * dev; if dev > maxdev { maxdev = dev; }
            if c.mixed { mixm += r.m; }
            if r.p < 4 { let vb = r.q[r.p as usize]; let (mj, mq) = (argmax(&c.mw) as usize, argmax(&c.wq) as usize); if mj != r.p as usize { nonmaj += r.m; }
                if r.q[mj] >= 0.0 { rgm += r.m * (vb - r.q[mj]).max(0.0) as f64; } if r.q[mq] >= 0.0 { rgq += r.m * (vb - r.q[mq]).max(0.0) as f64; } } }
        let nmix = mp.values().filter(|c| c.mixed).count(); for c in mp.values() { maxrg = maxrg.max(c.vmax - c.vmin); }
        println!("  {}{}  {:9}  {:11.2}  {:11.6}  {:10.4}  {:9.4}   {:25.2}%   {:9.2}%   {:28.2}%   {:18.6}   {:25.6}", kind as char, sm, mp.len(), recs.len() as f64 / mp.len() as f64, mad / mtot, maxdev, maxrg,
            100.0 * nmix as f64 / mp.len() as f64, 100.0 * mixm / mtot, 100.0 * nonmaj / mtot, rgm, rgq); }
    println!("A2 done, {:.0} s", el());
    // --- A3: the policy of an abstraction, evaluated exactly on the real game. aN: majority move of the class (by visit
    // probability), aNq: move with the best mean value over the class (a member where the move is not legal counts with its
    // best value). A class holds the order of the four moves, a board plays the first legal move of its class. A board whose
    // class was never seen plays its own best move.
    // aNv: a table of values in place of a table of moves. The value of a class is the mean value of its members (by visit
    // probability). A board scores each legal move by the mean, over the spawns, of the class value of the board after the spawn
    // (the exact value of that board when its class was never seen) and plays the best one.
    println!("A3. Exact win probability of the policy of an abstraction (classes from the envelope above 1e-9). Optimum {:.6}", opt_v);
    println!("  policy   classes   win probability       loss   visits per game   visits with an unseen class   visits where the first class move is not legal    (v: visits where the move is not the best move | visits that read an exact value)");
    for ch in a3l.chunks(4) { let ns = ch.len();
        let pm: Vec<Option<Map<u8>>> = ch.iter().map(|&(kind, sm, q)| if kind == b'x' || q == b'v' { None } else { Some(build(kind, sm).iter().map(|(k, c)| { let w = if q == b'q' { &c.wq } else { &c.mw };
            let mut o = [0u8, 1, 2, 3]; o.sort_by(|&x, &y| w[y as usize].partial_cmp(&w[x as usize]).unwrap()); (*k, o[0] | o[1] << 2 | o[2] << 4 | o[3] << 6) }).collect()) }).collect();
        let vm: Vec<Option<Map<f32>>> = ch.iter().map(|&(kind, sm, q)| if q == b'v' { Some(build(kind, sm).iter().map(|(k, c)| (*k, (c.wv / c.w) as f32)).collect()) } else { None }).collect();
        let mut fb = vec![[0f64; 3]; ns];
        let r = forward(ns, &mut |h, mass| { let len = lay[h].len(); let mut mvs = vec![255u8; mass.len()];
            let part = mvs.par_chunks_mut(ns).zip(mass.par_chunks(ns)).enumerate().fold(|| vec![[0f64; 3]; ns], |mut acc, (i, (o, m))| {
                if m.iter().all(|&x| x == 0.0) { return acc; } let b = board(i / len, lay[h][i % len] as usize); let own = bestmv(h, i, &b);
                for s in 0..ns { if m[s] == 0.0 { continue; } acc[s][0] += m[s]; o[s] = own; if own == 255 { continue; }
                    if let Some(vmap) = &vm[s] { let (mut best, mut bd, mut unr) = (-1f64, 255u8, false);
                        for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; }
                            let q = if code(&a2).is_none() { 1.0 } else { let (mut num, mut den) = (0f64, 0f64); let mut bb = a2;
                                for c in 0..nc { if a2[c] != 0 { continue; }
                                    for (tl, pr) in [(1u8, 0.9), (2u8, 0.1)] { bb[c] = tl; den += pr;
                                        num += pr * match vmap.get(&key(ch[s].0, ch[s].1, &bb)) { Some(&x) => x as f64,
                                            None => { unr = true; let (m2, x2) = code(&bb).unwrap(); let h2 = h + tl as usize; getv2(h2, m2 * lay[h2].len() + pos[x2] as usize) } }; } bb[c] = 0; }
                                num / den };
                            if q > best { best = q; bd = d as u8; } }
                        o[s] = bd; if bd != own { acc[s][1] += m[s]; } if unr { acc[s][2] += m[s]; } }
                    if let Some(mp) = &pm[s] { match mp.get(&key(ch[s].0, ch[s].1, &b)) { None => acc[s][1] += m[s], Some(&rk) => { let mut j = 0; while mv(&b, (rk >> (2 * j) & 3) as usize) == b { j += 1; } o[s] = rk >> (2 * j) & 3; if j > 0 { acc[s][2] += m[s]; } } } } }
                acc }).reduce(|| vec![[0f64; 3]; ns], |mut x, y| { for s in 0..ns { for j in 0..3 { x[s][j] += y[s][j]; } } x });
            for s in 0..ns { for j in 0..3 { fb[s][j] += part[s][j]; } }
            mvs });
        for s in 0..ns { println!("  {}{}{:<2}  {:9}   {:.6}          {:9.6}   {:15.2}   {:26.4}%   {:38.4}%", ch[s].0 as char, ch[s].1, ch[s].2 as char, pm[s].as_ref().map_or(vm[s].as_ref().map_or(0, |m| m.len()), |m| m.len()),
            r.0[s], opt_v - r.0[s], fb[s][0], 100.0 * fb[s][1] / fb[s][0], 100.0 * fb[s][2] / fb[s][0]); }
        println!("     ({:.0} s)", el()); }
    // --- A4: the envelope in abstract form. Per layer, a class is kept when the total visit probability of its states is
    // above t. Slot 0 of the forward pass is the optimal play, slots 1 to 3 lose the mass that enters a state outside the kept classes.
    println!("A4. Envelope of classes (per layer: classes whose total visit probability is above t), optimal play. x = the concrete envelope.");
    println!("  abs       t   classes kept   visited states inside   states above t inside   visits outside   P(game leaves the kept classes)   win inside");
    for &(kind, sm) in &plist("--a4", "x,a2,c2,d2") { let (mut left, mut ncl, mut nin, mut nab, mut vout, mut vtot) = ([0f64; 3], [0u64; 3], [0u64; 3], [0u64; 3], [0f64; 3], 0f64);
        let r = forward(4, &mut |h, mass| { let len = lay[h].len();
            let ks: Vec<u64> = mass.par_chunks(4).enumerate().map(|(i, m)| if m[0] > 0.0 { key(kind, sm, &board(i / len, lay[h][i % len] as usize)) } else { u64::MAX }).collect();
            let mut cm: Map<f64> = Map::default(); for (i, &kk) in ks.iter().enumerate() { if kk != u64::MAX { *cm.entry(kk).or_insert(0.0) += mass[4 * i]; } }
            for t in 0..3 { ncl[t] += cm.values().filter(|&&x| x > TH[t]).count() as u64; }
            for (i, &kk) in ks.iter().enumerate() { if kk == u64::MAX { continue; } let c = cm[&kk]; let m0 = mass[4 * i]; vtot += m0;
                for t in 0..3 { if c > TH[t] { nin[t] += 1; if m0 > TH[t] { nab[t] += 1; } } else { vout[t] += m0; left[t] += mass[4 * i + 1 + t]; mass[4 * i + 1 + t] = 0.0; } } }
            let mut mvs = vec![255u8; mass.len()];
            mvs.par_chunks_mut(4).zip(mass.par_chunks(4)).enumerate().for_each(|(i, (o, m))| if m[0] > 0.0 { let d = bestmv(h, i, &board(i / len, lay[h][i % len] as usize)); for s in 0..4 { o[s] = d; } });
            mvs });
        for t in 0..3 { println!("  {}{}  {:6.0e}   {:12}   {:21}   {:21}   {:13.4}%   {:30.4}%   {:.6}", kind as char, sm, TH[t], ncl[t], nin[t], nab[t], 100.0 * vout[t] / vtot, 100.0 * left[t], r.0[1 + t]); }
        println!("     (optimal play in slot 0: win {:.6}, {:.0} s)", r.0[0], el()); }
    let _ = states;
}
