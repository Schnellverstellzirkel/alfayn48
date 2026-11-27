//! mfb4 (techniques agent A, 2026-11-23): the 30720 stage on the real 4x4 board with temporary chain breaks.
//! Row 0 is fixed (16384 8192 4096 1024; it may not move). Four labelled blocks A = 512, B = 256, C = 128, D = 64 live in
//! rows 1 to 3; after every move at most BRK of the links A-B, B-C, C-D may be broken. The other 8 cells hold tiles
//! below 2^G (G = 6). Goal: a 64 made next to D while the chain is whole and A sits at (1,3) under the 1024, so the
//! cascade 64 -> ... -> 1024 can run into row 0. A move that changes row 0 is worth 0, as is a dead board.
//!   mfb4 G BRK [--probe FILE]   (FILE: one board per line, 16 exponents, canonical 14 13 12 10 / row 1 = 6 7 8 9)
use rayon::prelude::*;
use std::io::BufRead;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: usize = a[1].parse().unwrap(); let brk: usize = a[2].parse().unwrap();
    let nc = 16; let n = 8;
    let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
    let links = |p: &[usize; 4]| adj(p[0], p[1]) as usize + adj(p[1], p[2]) as usize + adj(p[2], p[3]) as usize;
    let mut pl: Vec<[usize; 4]> = Vec::new();
    for x0 in 4..nc { for x1 in 4..nc { if x1 == x0 { continue; } for x2 in 4..nc { if x2 == x0 || x2 == x1 { continue; } for x3 in 4..nc { if x3 == x0 || x3 == x1 || x3 == x2 { continue; }
        let p = [x0, x1, x2, x3]; if links(&p) + brk >= 3 { pl.push(p); } } } } }
    let np = pl.len();
    let key = |p: &[usize; 4]| p[0] | p[1] << 4 | p[2] << 8 | p[3] << 12;
    let mut pidx = vec![u32::MAX; 1 << 16]; for (i, p) in pl.iter().enumerate() { pidx[key(p)] = i as u32; }
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..4).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..4).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..4).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..4).rev().map(|r| 4 * r + c).collect()).collect() } };
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    const BA: u8 = 15; const R0: [u8; 4] = [11, 10, 9, 8]; // blocks 15 (A) .. 12 (D); row 0 as distinct non-merging values
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !merged && e < 8 && out[no - 1] == e { out[no - 1] = e + 1; merged = true; } else { out[no] = e; no += 1; merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
        o };
    const OUT: usize = usize::MAX;
    let code = |b: &[u8; 16]| -> Result<(usize, usize), f64> {
        if b[0..4] != R0 { return Ok((OUT, 0)); }
        let mut p = [0usize; 4]; let mut gt = None;
        for c in 4..nc { if b[c] >= 12 { p[(BA - b[c]) as usize] = c; } else if b[c] as usize >= g { gt = Some(c); } }
        let ok = links(&p) == 3;
        if let Some(c) = gt { return Err(if ok && adj(c, p[3]) && p[0] == 7 { 1.0 } else { 0.0 }); }
        let pi = pidx[key(&p)]; if pi == u32::MAX { return Ok((OUT, 0)); }
        let pm: u32 = p.iter().map(|&c| 1u32 << c).sum(); let mut x = 0usize; let mut j = 0;
        for c in 4..nc { if pm >> c & 1 == 1 { continue; } x += b[c] as usize * pw[j]; j += 1; }
        Ok((pi as usize, x)) };
    let board = |pi: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; b[0..4].copy_from_slice(&R0); for (i, &c) in pl[pi].iter().enumerate() { b[c] = BA - i as u8; }
        let pm: u32 = pl[pi].iter().map(|&c| 1u32 << c).sum(); let mut y = x; for c in 4..nc { if pm >> c & 1 == 1 { continue; } b[c] = (y % g) as u8; y /= g; } b };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    // probe boards: map to (placement, content, half-sum)
    let probe: Vec<[u8; 16]> = match a.iter().position(|x| x == "--probe") { Some(i) => std::io::BufReader::new(std::fs::File::open(&a[i + 1]).unwrap()).lines().map(|l| {
        let v: Vec<u8> = l.unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect(); let mut b = [0u8; 16]; b[0..4].copy_from_slice(&R0);
        for c in 4..16 { b[c] = match v[c] { 9 => 15, 8 => 14, 7 => 13, 6 => 12, x => x }; } b }).collect(), None => Vec::new() };
    let mut pv = vec![f32::NAN; probe.len()];
    let t0 = std::time::Instant::now();
    let after = |a2: &[u8; 16], v1: &[f32], v2: &[f32], l1: usize, l2: usize| -> f64 { match code(a2) { Err(v) => v, Ok((OUT, _)) => 0.0, Ok((m2, _)) => {
        let (mut s, mut ne) = (0f64, 0); let mut bb = *a2;
        for c in 4..nc { if a2[c] != 0 { continue; } ne += 1;
            bb[c] = 1; s += 0.9 * match code(&bb) { Ok((_, x)) => v1[m2 * l1 + pos[x] as usize] as f64, Err(v) => v };
            bb[c] = 2; s += 0.1 * match code(&bb) { Ok((_, x)) => v2[m2 * l2 + pos[x] as usize] as f64, Err(v) => v };
            bb[c] = 0; }
        if ne == 0 { 0.0 } else { s / ne as f64 } } } };
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; } let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let r: Vec<f32> = (0..np * l.len()).into_par_iter().map(|i| { let b = board(i / l.len(), l[i % l.len()] as usize); let mut best = 0f64;
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; } best = best.max(after(&a2, &val[h + 1], &val[h + 2], l1, l2)); } best as f32 }).collect();
        val[h] = r;
        for (k, pb) in probe.iter().enumerate() { if let Ok((pi, x)) = code(pb) { if pi != OUT && hof(pb, hv) == h { pv[k] = val[h][pi * l.len() + pos[x] as usize]; } } }
        if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); } }
    println!("4x4, row 0 fixed, G = {}, breaks {}, {} placements, {} states, {:.0} s", g, brk, np, np * per, t0.elapsed().as_secs_f64());
    let row = pidx[key(&[7, 6, 5, 4])] as usize;
    let b0 = board(row, 0); let (mut s, mut ne) = (0f64, 0);
    for c in 4..nc { if b0[c] != 0 { continue; } ne += 1; let mut bb = b0; bb[c] = 1; let (_, x) = code(&bb).unwrap(); s += 0.9 * val[1][row * lay[1].len() + pos[x] as usize] as f64;
        bb[c] = 2; let (_, x) = code(&bb).unwrap(); s += 0.1 * val[2][row * lay[2].len() + pos[x] as usize] as f64; }
    println!("from our frame (row 1 = D C B A = 64 128 256 512) with an empty region and one spawn: {:.5}", s / ne as f64);
    if !probe.is_empty() { let ok: Vec<f32> = pv.iter().cloned().filter(|x| !x.is_nan()).collect(); println!("probe: {} boards, {} in the model, mean value {:.5}", probe.len(), ok.len(), ok.iter().map(|&x| x as f64).sum::<f64>() / ok.len().max(1) as f64);
        if let Some(i) = a.iter().position(|x| x == "--out") { let mut f = String::new(); for x in &pv { f += &format!("{}\n", x); } std::fs::write(&a[i + 1], f).unwrap(); } }
}
fn hof(b: &[u8; 16], hv: impl Fn(usize) -> usize) -> usize { (4..16).map(|c| if b[c] >= 8 || b[c] == 0 { 0 } else { hv(b[c] as usize) }).sum() }
