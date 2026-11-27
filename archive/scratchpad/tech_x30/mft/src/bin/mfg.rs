//! mfo (techniques agent A, 2026-11-23): minifree with chain order. R rows by 4 columns, 4 labelled blocks A > B > C > D
//! that slide and never merge, the other cells hold tiles below 2^G. The blocks must stay a chain: A next to B, B next
//! to C, C next to D, after every move (a move that breaks the chain is worth 0). Goal: a tile 2^G made next to D (value 1)
//! or made elsewhere (value W). A dead board is worth 0.
//!   mfo ROWS G W [--only A,B,C,D;A,B,C,D;...]
//! Prints the value from the empty region with one spawn for the row (A B C D on cells 0 1 2 3), the best placements,
//! and the frozen row (with --only 0,1,2,3).
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let wv: f64 = a[3].parse().unwrap();
    let nc = rows * 4; let k = 4; let n = nc - k;
    let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
    // labelled chain placements: (a, b, c, d) cells with a-b, b-c, c-d adjacent
    let brk: usize = a.iter().position(|x| x == "--breaks").map_or(0, |i| a[i + 1].parse().unwrap());
    let links = |p: &[usize; 4]| adj(p[0], p[1]) as usize + adj(p[1], p[2]) as usize + adj(p[2], p[3]) as usize;
    let mut pl: Vec<[usize; 4]> = Vec::new();
    if let Some(i) = a.iter().position(|x| x == "--only") { for p in a[i + 1].split(';') { let v: Vec<usize> = p.split(',').map(|x| x.parse().unwrap()).collect(); pl.push([v[0], v[1], v[2], v[3]]); } }
    else { for x0 in 0..nc { for x1 in 0..nc { if x1 == x0 { continue; } for x2 in 0..nc { if x2 == x0 || x2 == x1 { continue; } for x3 in 0..nc { if x3 == x0 || x3 == x1 || x3 == x2 { continue; } let p = [x0, x1, x2, x3]; if links(&p) + brk >= 3 { pl.push(p); } } } } } }
    let np = pl.len();
    let key = |p: &[usize; 4]| p[0] | p[1] << 4 | p[2] << 8 | p[3] << 12;
    let mut pidx = vec![u32::MAX; 1 << 16]; for (i, p) in pl.iter().enumerate() { pidx[key(p)] = i as u32; }
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    const BA: u8 = 15; // blocks are exponents 15 (A), 14 (B), 13 (C), 12 (D): distinct, never merge
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !merged && e < 12 && out[no - 1] == e { out[no - 1] = e + 1; merged = true; } else { out[no] = e; no += 1; merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
        o };
    const OUT: usize = usize::MAX;
    // (placement index or OUT, code of the free cells); Err(v) when a 2^g tile exists (value of that exit)
    let code = |b: &[u8; 16]| -> Result<(usize, usize), f64> { let mut p = [0usize; 4]; let mut gt = None;
        for c in 0..nc { if b[c] >= 12 { p[(BA - b[c]) as usize] = c; } else if b[c] as usize >= g { gt = Some(c); } }
        let ok = adj(p[0], p[1]) && adj(p[1], p[2]) && adj(p[2], p[3]);
        if let Some(c) = gt { return Err(if !ok { 0.0 } else if adj(c, p[3]) { 1.0 } else { wv }); }
        let pi = pidx[key(&p)]; if pi == u32::MAX { return Ok((OUT, 0)); }
        let mut x = 0usize; let mut j = 0; let pm: u32 = p.iter().map(|&c| 1u32 << c).sum();
        for c in 0..nc { if pm >> c & 1 == 1 { continue; } x += b[c] as usize * pw[j]; j += 1; }
        Ok((pi as usize, x)) };
    let board = |pi: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; for (i, &c) in pl[pi].iter().enumerate() { b[c] = BA - i as u8; }
        let pm: u32 = pl[pi].iter().map(|&c| 1u32 << c).sum(); let mut y = x; for c in 0..nc { if pm >> c & 1 == 1 { continue; } b[c] = (y % g) as u8; y /= g; } b };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    let mut pol: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    let t0 = std::time::Instant::now();
    let after = |a2: &[u8; 16], v1: &[f32], v2: &[f32], l1: usize, l2: usize| -> f64 { match code(a2) { Err(v) => v, Ok((OUT, _)) => 0.0, Ok((m2, _)) => {
        let (mut s, mut ne) = (0f64, 0); let mut bb = *a2;
        for c in 0..nc { if a2[c] != 0 { continue; } ne += 1;
            bb[c] = 1; s += 0.9 * match code(&bb) { Ok((_, x)) => v1[m2 * l1 + pos[x] as usize] as f64, Err(v) => v };
            bb[c] = 2; s += 0.1 * match code(&bb) { Ok((_, x)) => v2[m2 * l2 + pos[x] as usize] as f64, Err(v) => v };
            bb[c] = 0; }
        if ne == 0 { 0.0 } else { s / ne as f64 } } } };
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; } let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let r: Vec<(f32, u8)> = (0..np * l.len()).into_par_iter().map(|i| { let b = board(i / l.len(), l[i % l.len()] as usize); let (mut best, mut bd) = (-1f64, 0u8);
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; } let v = after(&a2, &val[h + 1], &val[h + 2], l1, l2); if v > best { best = v; bd = d as u8; } } (best.max(0.0) as f32, bd) }).collect();
        let mut pk = vec![0u8; (r.len() + 3) / 4]; for (i, x) in r.iter().enumerate() { pk[i / 4] |= x.1 << (2 * (i % 4)); } pol[h] = pk;
        val[h] = r.iter().map(|x| x.0).collect(); if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); } }
    println!("{} rows, G = {}, W = {}, breaks {}, {} placements, {} states, {:.0} s", rows, g, wv, brk, np, np * per, t0.elapsed().as_secs_f64());
    let start = |pi: usize| -> f64 { let b0 = board(pi, 0); let (mut s, mut ne) = (0f64, 0);
        for c in 0..nc { if b0[c] != 0 { continue; } ne += 1; let mut bb = b0; bb[c] = 1; let (_, x) = code(&bb).unwrap(); s += 0.9 * val[1][pi * lay[1].len() + pos[x] as usize] as f64;
            bb[c] = 2; let (_, x) = code(&bb).unwrap(); s += 0.1 * val[2][pi * lay[2].len() + pos[x] as usize] as f64; } s / ne as f64 };
    let show = |p: &[usize; 4]| (0..rows).map(|r| (0..4).map(|c| { let cell = 4 * r + c; match p.iter().position(|&x| x == cell) { Some(i) => ['A', 'B', 'C', 'D'][i], None => '.' } }).collect::<String>()).collect::<Vec<_>>().join("/");
    let mut v: Vec<(f64, usize)> = (0..np).map(|i| (start(i), i)).collect(); v.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    println!("value from the empty region with one spawn: best {:.5}, median {:.5}, worst {:.5}", v[0].0, v[np / 2].0, v[np - 1].0);
    for (x, i) in v.iter().take(10) { println!("   {:.5}  {}", x, show(&pl[*i])); }
    for (nm, p) in [("row ABCD", [0usize, 1, 2, 3]), ("snake ABC/D under C", [0, 1, 2, 6]), ("2x2 block AB/DC", [0, 1, 5, 4]), ("column-plus-one A/B/C, D right of C", [0, 4, 8, 9])] {
        let i = pidx[key(&p)]; if i != u32::MAX { let i = i as usize; println!("   {:<36} {}  {:.5}  (rank {} of {})", nm, show(&p), start(i), v.iter().position(|x| x.1 == i).unwrap() + 1, np); } }

    // games by the optimal policy from the row: which link breaks, when, for how long, and the outcome
    let games: usize = a.iter().position(|x| x == "--games").map_or(0, |i| a[i + 1].parse().unwrap());
    if games > 0 {
        let row = pidx[key(&[0, 1, 2, 3])] as usize; let mut rng = 0x9E3779B97F4A7C15u64; let mut next = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
        let lk = |p: &[usize; 4]| -> usize { if !adj(p[0], p[1]) { 1 } else if !adj(p[1], p[2]) { 2 } else if !adj(p[2], p[3]) { 3 } else { 0 } };
        let mut wins = 0; let mut brk_by = [[0u64; 9]; 4]; let mut dur = vec![0u64; 60]; let mut gw = [[0u64; 2]; 2]; let mut lays = std::collections::HashMap::new(); let mut firstb = vec![0u64; 201];
        let mut ex: Vec<String> = Vec::new();
        for _ in 0..games { let mut b = board(row, 0); let mut step = 0; let mut broke = false; let mut won = false; let mut since = 0usize; let mut cur = 0usize;
            loop { let e: Vec<usize> = (0..nc).filter(|&c| b[c] == 0).collect(); if e.is_empty() { break; }
                let c = e[(next() % e.len() as u64) as usize]; b[c] = if next() % 10 == 0 { 2 } else { 1 }; step += 1;
                let (pi, x) = match code(&b) { Ok((pi, x)) if pi != OUT => (pi, x), _ => break };
                let h: usize = (0..nc).map(|c| if b[c] >= 12 { 0 } else { hv(b[c] as usize) }).sum(); let ln = lay[h].len(); let i = pi * ln + pos[x] as usize;
                let d = (pol[h][i / 4] >> (2 * (i % 4)) & 3) as usize; let a2 = mv(&b, d); if a2 == b { break; }
                let ne = (0..nc).filter(|&c| b[c] == 0).count();
                match code(&a2) { Err(v) => { if v >= 1.0 { won = true; wins += 1; } break; } Ok((OUT, _)) => break, Ok((p2, _)) => {
                    let l2 = lk(&pl[p2]); *lays.entry(p2).or_insert(0u64) += 1;
                    if l2 != 0 && cur == 0 { brk_by[l2][ne.min(8)] += 1; since = step; if !broke { broke = true; firstb[step.min(200)] += 1; if ex.len() < 6 { ex.push(format!("{} -> {} (move {}, {} empty)", show(&pl[pi]), show(&pl[p2]), step, ne)); } } }
                    if l2 == 0 && cur != 0 { dur[(step - since).min(59)] += 1; }
                    cur = l2; } }
                b = a2; }
            gw[broke as usize][won as usize] += 1; }
        println!("{} games from the row by the optimal policy: {:.2}% reach the goal", games, 100.0 * wins as f64 / games as f64);
        println!("games that never break a link: {} won {:.2}% | that break one: {} won {:.2}%", gw[0][0] + gw[0][1], 100.0 * gw[0][1] as f64 / (gw[0][0] + gw[0][1]).max(1) as f64, gw[1][0] + gw[1][1], 100.0 * gw[1][1] as f64 / (gw[1][0] + gw[1][1]).max(1) as f64);
        for (l, nm) in [(1, "A-B"), (2, "B-C"), (3, "C-D")] { println!("breaks of link {}: by empty cells before the move 0..8: {:?}", nm, brk_by[l]); }
        let mut acc = 0u64; print!("first break by move (cumulative share of games): "); for st in 0..=200 { acc += firstb[st]; if [3, 5, 8, 12, 20, 40, 80, 200].contains(&st) { print!("{}:{:.1}% ", st, 100.0 * acc as f64 / games as f64); } } println!();
        let tot: u64 = dur.iter().sum(); print!("moves until the chain is whole again (share of repairs): "); for (i, n_) in dur.iter().enumerate().take(12) { print!("{}:{:.1}% ", i, 100.0 * *n_ as f64 / tot.max(1) as f64); } println!("(repairs {})", tot);
        let mut lv: Vec<_> = lays.iter().collect(); lv.sort_by(|x, y| y.1.cmp(x.1)); let lt: u64 = lays.values().sum(); println!("placements after the moves:");
        for (p, n_) in lv.iter().take(12) { println!("   {:6.2}%  {}  {}", 100.0 * **n_ as f64 / lt as f64, show(&pl[**p]), if lk(&pl[**p]) == 0 { "chain" } else { "one link broken" }); }
        println!("first breaks, examples:"); for e in &ex { println!("   {}", e); }
    }
}
