//! offrate TABLE PROBE|- TRACE... (techniques agent A, 2026-11-24, coordinator: is the floor driving the moves?). On boards to move of our
//! games whose gap image (STRATEGY 12:20 map, h = 12 or 13, a 16384 on the board) is in TABLE's solved range (tile sum 14336 and up): how
//! often our played move leaves the table (the image of the afterstate is not won and not located: outside the list or past the cap),
//! and, for the first such exit of each game and gap level, the share of games that later fill the gap (make the 2^h). That is the honest
//! floor for off-list leaves. With a PROBE file (blku --probe on the images): the share of roots whose best move under the probe's values
//! leaves the table, and the share whose best move value equals the floor (0.99) within 1e-4.
use g2048::{board::*, blku::UMask, blkt::fsym}; use std::collections::HashMap;
fn shift(b: u64, h: u64) -> u64 { let mut y = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; y |= (if v > h { v - 1 } else { v }) << (4 * c); } y }
fn gap(b: u64) -> Option<u64> { let mut lv = 0u32; let mut top = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v > 0 { lv |= 1 << v; top = top.max(v); } } (1..top).rev().find(|&g| lv >> g & 1 == 0) }
fn won(y: u64) -> bool { let mut n = [0u8; 16]; for c in 0..16 { n[((y >> (4 * c)) & 15) as usize] += 1; } n[14..].iter().any(|&k| k > 0) || (10..14).any(|v| n[v] >= 2) }
fn has(b: u64, e: u64) -> bool { (0..16).any(|c| (b >> (4 * c)) & 15 == e) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let inn = |y: u64| -> bool { g2048::blku::tile_sum(y) >= 14336 && um.t.locate(y).is_some() };
    let (mut roots, mut leave) = ([0u64; 2], [0u64; 2]); let mut ev = [[0u64; 2]; 2];
    for f in &a[3..] { let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; } let mut first: [Option<usize>; 2] = [None, None]; let mut i = s0;
            while i + 1 < e { let (b, x) = (d[i], d[i + 1]);
                if max_exp(b) == 14 { if let Some(h) = gap(b) { if h == 12 || h == 13 { let k = (13 - h) as usize; let y = shift(b, h);
                    if inn(y) { roots[k] += 1; let ya = shift(x, h); if !has(x, h) && !won(ya) && !inn(ya) { leave[k] += 1; if first[k].is_none() { first[k] = Some(i); } } } } } }
                i += 2; }
            for k in 0..2 { if let Some(i0) = first[k] { let h = 13 - k as u64; ev[k][0] += 1; if (i0..e).step_by(2).any(|j| has(d[j], h)) { ev[k][1] += 1; } } }
            s0 = e + 1; } }
    for k in 0..2 { println!("offrate h {}: {} roots in the table, our move leaves it on {} ({:.2}%); first exits in {} games, gap filled after {} ({:.2}%)", 13 - k, roots[k], leave[k], 100.0 * leave[k] as f64 / roots[k].max(1) as f64, ev[k][0], ev[k][1], 100.0 * ev[k][1] as f64 / ev[k][0].max(1) as f64); }
    if a[2] != "-" { let (mut n, mut bl, mut bf) = (0u64, 0u64, 0u64); let mut seen: HashMap<u64, ()> = HashMap::new();
        for l in std::fs::read_to_string(&a[2]).unwrap().lines() { let p: Vec<&str> = l.split_whitespace().collect(); let y = u64::from_str_radix(p[0], 16).unwrap(); if seen.insert(y, ()).is_some() { continue; }
            let m: Vec<f32> = p[2..6].iter().map(|x| x.parse().unwrap()).collect(); let tn: usize = p[6].parse().unwrap(); if m.iter().all(|&q| q < 0.0) { continue; }
            let ti = fsym(y, tn); let (e, vb) = (0..4).map(|e| (e, m[e])).max_by(|p, q| p.1.partial_cmp(&q.1).unwrap()).unwrap(); let ta = t.mv(ti, e).0; n += 1;
            if !won(ta) && !inn(ta) { bl += 1; } if (vb - 0.99).abs() < 1e-4 { bf += 1; } }
        println!("offrate probe {}: {} distinct roots, the best move leaves the table on {} ({:.2}%), best value at the floor on {} ({:.2}%)", a[2], n, bl, 100.0 * bl as f64 / n.max(1) as f64, bf, 100.0 * bf as f64 / n.max(1) as f64); }
}
