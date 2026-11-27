//! minitail (Lean agent, 2026-11-23): a copy of mini that keeps every layer and answers query boards.
//!   MINI_GOALCELL=c, MINI_WFAR=x: a pair next to the fixed 2^G counts 1 only when one of the two is on cell c, else x.
//!   MINI_Q=FILE (hex boards, cell i = nibble i) prints 'board value_to_move v_L v_R v_U v_D' per board in the family.
//! mini: exact families on a small board (R rows by 4 columns, R = 3 by default), a wind tunnel for the design of the
//! large tables. A family = a list of placements of the fixed tiles (all 2^G and above, pairwise distinct), the other
//! cells free below 2^G. The value of a state is the largest probability, over the policies that keep the fixed
//! tiles on a listed placement, of making a second tile 2^G next to the fixed 2^G (after which the cascade into the
//! fixed tiles is counted as won when W1 = 1; a second 2^G made elsewhere is worth W). A dead board and any other
//! exit are worth 0. Solved by layers of the tile sum of the free cells.
//!   mini ROWS G W PLACEMENT [PLACEMENT ...]
//! PLACEMENT = cell:exp,cell:exp,... (cells numbered row by row, 4 per row). Prints the value from the empty region
//! with one random spawn, for each placement, and the number of states.
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let w: f64 = a[3].parse().unwrap();
    let nc = rows * 4;
    let pls: Vec<Vec<(usize, u8)>> = a[4..].iter().map(|s| s.split(',').map(|x| { let (c, e) = x.split_once(':').unwrap(); (c.parse().unwrap(), e.parse().unwrap()) }).collect()).collect();
    let k = pls[0].len(); assert!(pls.iter().all(|p| p.len() == k && p.iter().all(|x| x.1 as usize >= g)));
    let n = nc - k; let np = pls.len();
    let free: Vec<Vec<usize>> = pls.iter().map(|p| (0..nc).filter(|c| !p.iter().any(|x| x.0 == *c)).collect()).collect();
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    // a board is an array of exponents. Lines for the four moves.
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),            // left
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),      // right
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),            // up
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };  // down
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out: Vec<u8> = Vec::with_capacity(4); let mut last_merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !last_merged && *out.last().unwrap() == e { *out.last_mut().unwrap() = e + 1; last_merged = true; } else { out.push(e); last_merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < out.len() { out[i] } else { 0 }; } }
        o };
    // code of a board in the family: (placement, base-g code of the free cells), None outside
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> {
        'p: for (p, pl) in pls.iter().enumerate() {
            for &(c, e) in pl { if b[c] != e { continue 'p; } }
            let mut x = 0usize; for (j, &c) in free[p].iter().enumerate() { if b[c] as usize >= g { continue 'p; } x += b[c] as usize * pw[j]; }
            return Some((p, x)); }
        None };
    let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
    // MINI_GOALCELL=c (2026-11-24): the pair counts 1 only when the fixed 2^g or the new one is on cell c (the cascade
    // into the row needs the merged tile there); other adjacent pairs are worth MINI_WFAR (default 0)
    let gcell: Option<usize> = std::env::var("MINI_GOALCELL").ok().map(|s| s.parse().unwrap());
    let wfar: f64 = std::env::var("MINI_WFAR").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    // value of an afterstate outside the family: a second 2^g next to the fixed 2^g (fixed tiles in place) = 1, a second 2^g elsewhere = w, else 0
    let exit = |b: &[u8; 16]| -> f64 {
        for pl in &pls { if pl.iter().any(|&(c, e)| b[c] != e) { continue; }
            let big: Vec<usize> = (0..nc).filter(|&c| b[c] as usize >= g && !pl.iter().any(|x| x.0 == c)).collect();
            if big.len() != 1 || b[big[0]] as usize != g { return 0.0; }
            return match pl.iter().find(|x| x.1 as usize == g) { Some(&(tc, _)) => if adj(tc, big[0]) { match gcell { Some(gc) if tc != gc && big[0] != gc => wfar, _ => 1.0 } } else { w }, None => w }; }
        0.0 };
    // layers: states by half-sum of the free cells
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    let hof: Vec<u16> = (0..per).into_par_iter().map(|x| { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } h as u16 }).collect();
    for x in 0..per { lay[hof[x] as usize].push(x as u32); }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let board = |p: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; for &(c, e) in &pls[p] { b[c] = e; } let mut y = x; for &c in &free[p] { b[c] = (y % g) as u8; y /= g; } b };
    let t0 = std::time::Instant::now();
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; }
        let (v1, v2) = (&val[h + 1], &val[h + 2]); let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let v0: Vec<f32> = (0..np * l.len()).into_par_iter().map(|i| { let (p, x) = (i / l.len(), l[i % l.len()] as usize); let b = board(p, x); let mut best = 0f64;
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; }
                let v = match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0);
                    let mut bb = a2;
                    for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                        bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * v1[p2 * l1 + pos[x1] as usize] as f64;
                        if g > 2 { bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * v2[p2 * l2 + pos[x2] as usize] as f64; }
                        bb[c] = 0; }
                    if ne == 0 { 0.0 } else { s / ne as f64 } } };
                if v > best { best = v; } }
            best as f32 }).collect();
        val[h] = v0;
    }
    println!("{} rows, G = {}, {} fixed tiles, {} free cells, {} placements: {} states, {:.0} s", rows, g, k, n, np, np * per, t0.elapsed().as_secs_f64());
    // value from the empty region with one spawn, per placement
    for p in 0..np { let (mut s, mut ne) = (0f64, 0); for (j, _) in free[p].iter().enumerate() { ne += 1;
        s += 0.9 * val[1][p * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * val[2][p * lay[2].len() + pos[2 * pw[j]] as usize] as f64; }
        println!("  placement {:<34} value from the empty region with one spawn: {:.5}", a[4 + p], s / ne as f64); }
    if let Ok(qf) = std::env::var("MINI_Q") {
        let mvq = |b: &[u8; 16], d: usize| -> f64 { let a2 = mv(b, d); if a2 == *b { return -1.0; }
            match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
                let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>();
                for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                    bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * val[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] as f64;
                    bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * val[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] as f64; bb[c] = 0; }
                if ne == 0 { 0.0 } else { s / ne as f64 } } } };
        for l in std::fs::read_to_string(&qf).unwrap().lines() { let x = u64::from_str_radix(l.split_whitespace().next().unwrap(), 16).unwrap();
            let mut b = [0u8; 16]; for i in 0..nc { b[i] = ((x >> (4 * i)) & 15) as u8; }
            if code(&b).is_none() { println!("{:016x} outside", x); continue; }
            let vs: Vec<f64> = (0..4).map(|d| mvq(&b, d)).collect(); let best = vs.iter().cloned().fold(0.0, f64::max);
            println!("{:016x} {:.6} {:.6} {:.6} {:.6} {:.6}", x, best, vs[0], vs[1], vs[2], vs[3]); }
    }
}
