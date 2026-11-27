//! mfq16 (tech A, 2026-11-25): mfq with values stored as u16 (value * 65535), half the memory.
//!   MFQ_FIX=c,c,...: these cells must hold walls after every move (a move that empties one is worth 0), the form of the record's
//!   4442f (two walls fixed on a corner pair, the others free). Query boards outside the family are skipped.
//! mfq (tech A, 2026-11-25): minifree with query boards. The free table on a 4 by 4 board: K large tiles are anonymous
//! blocks that slide with the moves and never merge, the other cells hold tiles below 2^G. Value = the largest
//! probability, over all ways of playing, of making a tile 2^G. Same model and solve as minifree (layers of the
//! half-sum of the free cells, three layers live).
//!   mfq G K QUERY OUT
//! QUERY: one hex board a line (cell i = nibble i, real exponents), board to move (spawn done). Tiles of exponent G or
//! more become blocks; a board with another number of blocks is skipped. OUT: 'line q0 q1 q2 q3 k0 k1 k2 k3' with q = the
//! value of the move (-1 illegal) and k = 1 when the move keeps the blocks on the same cells. Directions as in
//! minifree: 0 left (toward column 0), 1 right, 2 up (toward row 0), 3 down; cell = 4 * row + column.
use rayon::prelude::*;
use std::io::Write;
const W: u8 = 15;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: usize = a[1].parse().unwrap(); let k: usize = a[2].parse().unwrap();
    let rows = 4usize; let nc = 16usize; let n = nc - k;
    let fix: u32 = std::env::var("MFQ_FIX").ok().map_or(0, |s| s.split(',').map(|c| 1u32 << c.parse::<u32>().unwrap()).fold(0, |x, y| x | y));
    let masks: Vec<u32> = (0u32..1 << nc).filter(|m| m.count_ones() as usize == k && m & fix == fix).collect(); let nm = masks.len();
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
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> { let (mut m, mut x, mut j) = (0u32, 0usize, 0usize);
        for c in 0..nc { if b[c] == W { m |= 1 << c; } else { if b[c] as usize >= g { return None; } x += b[c] as usize * pw[j]; j += 1; } }
        Some((midx[m as usize] as usize, x)) };
    const OUT: usize = u32::MAX as usize;
    let board = |mi: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; let mut y = x; for c in 0..nc { if masks[mi] >> c & 1 == 1 { b[c] = W; } else { b[c] = (y % g) as u8; y /= g; } } b };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    // query boards by layer
    let qtxt = std::fs::read_to_string(&a[3]).unwrap();
    let mut qs: Vec<Vec<(usize, [u8; 16])>> = vec![Vec::new(); hmax + 3]; let (mut nq, mut nskip) = (0usize, 0usize);
    for (li, l) in qtxt.lines().enumerate() { let t = l.split_whitespace().next().unwrap_or(""); if t.is_empty() { continue; }
        let v = u64::from_str_radix(t, 16).unwrap(); let mut b = [0u8; 16];
        for c in 0..16 { let e = (v >> (4 * c) & 15) as u8; b[c] = if e as usize >= g { W } else { e }; }
        if b.iter().filter(|&&e| e == W).count() != k { nskip += 1; continue; }
        { let mut m = 0u32; for c in 0..nc { if b[c] == W { m |= 1 << c; } } if midx[m as usize] == u32::MAX { nskip += 1; continue; } }
        let h: usize = (0..nc).map(|c| if b[c] == W { 0 } else { hv(b[c] as usize) }).sum();
        if h > hmax { nskip += 1; continue; }
        qs[h].push((li, b)); nq += 1; }
    eprintln!("mfq G {} K {} fix {:#x}: {} layouts, {} states, {} query boards ({} skipped)", g, k, fix, nm, nm * per, nq, nskip);
    let mut val: Vec<Vec<u16>> = vec![Vec::new(); hmax + 3];
    let qv = |b: &[u8; 16], v1: &[u16], v2: &[u16], l1: usize, l2: usize, d: usize| -> f64 { let a2 = mv(b, d); if a2 == *b { return -1.0; }
        match code(&a2) { None => if (0..nc).all(|c| fix >> c & 1 == 0 || a2[c] == W) { 1.0 } else { 0.0 }, Some((OUT, _)) => 0.0, Some((m2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
            for c in 0..nc { if a2[c] != 0 { continue; } ne += 1;
                bb[c] = 1; s += 0.9 * v1[m2 * l1 + pos[code(&bb).unwrap().1] as usize] as f64 / 65535.0;
                if g > 2 { bb[c] = 2; s += 0.1 * v2[m2 * l2 + pos[code(&bb).unwrap().1] as usize] as f64 / 65535.0; } else { s += 0.1; }
                bb[c] = 0; }
            if ne == 0 { 0.0 } else { s / ne as f64 } } } };
    let mut outl: Vec<(usize, String)> = Vec::new();
    let t0 = std::time::Instant::now();
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; }
        let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let (v1, v2) = (&val[h + 1], &val[h + 2]);
        let r: Vec<u16> = (0..nm * l.len()).into_par_iter().map(|i| { let b = board(i / l.len(), l[i % l.len()] as usize);
            let mut best = 0f64; for d in 0..4 { let v = qv(&b, v1, v2, l1, l2, d); if v > best { best = v; } } (best * 65535.0).round() as u16 }).collect();
        for (li, b) in &qs[h] { let m0 = code(b).unwrap().0; let mut s = format!("{}", li);
            let mut ks = String::new();
            for d in 0..4 { let v = qv(b, v1, v2, l1, l2, d); s += &format!(" {:.6}", v);
                let a2 = mv(b, d); let keep = match code(&a2) { Some((m2, _)) => m2 == m0, None => { let mut m = 0u32; for c in 0..nc { if a2[c] == W { m |= 1 << c; } } midx[m as usize] as usize == m0 } };
                ks += if keep { " 1" } else { " 0" }; }
            outl.push((*li, s + &ks)); }
        val[h] = r;
        if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); }
    }
    outl.sort();
    let mut f = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap());
    for (_, s) in &outl { writeln!(f, "{}", s).unwrap(); }
    eprintln!("solved in {:.0} s, {} answers", t0.elapsed().as_secs_f64(), outl.len());
}
