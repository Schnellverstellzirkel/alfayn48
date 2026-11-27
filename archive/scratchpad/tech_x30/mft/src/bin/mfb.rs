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
        let r: Vec<f32> = (0..np * l.len()).into_par_iter().map(|i| { let b = board(i / l.len(), l[i % l.len()] as usize); let mut best = 0f64;
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; } best = best.max(after(&a2, &val[h + 1], &val[h + 2], l1, l2)); } best as f32 }).collect();
        val[h] = r; if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); } }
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
}
