//! strayband TRACE OUT DUMP LO HI (techniques agent A, 2026-11-24; THEORY 11.26 and Lean's next shape). Boards of tile sum LO..=HI with
//! the top tile (2^m) in a corner p; the wall line is p's row or column, whichever holds more besides p; the second line is the
//! parallel line next to it. Two shapes, both with the pair of opposite moves across the wall line (U,D for a row wall), both legal
//! and both merging, exactly one of which moves the stray cell (the clear) while the other leaves it (the keep):
//!   shape 1 (far end of the wall line): the stray sits at the wall line's far end, it is 2^(m-5) or less, the two middle wall cells
//!     hold 2^(m-5) or more, and the stray's column (across the wall line) holds an adjacent equal pair (gaps skipped);
//!   shape 2 (end of the second line, Lean 2026-11-24): the stray sits in the second line next to p (r1c0 under a corner at r0c0),
//!     it is 4 or less, all four wall cells hold 2^(m-5) or more, and p's column (across the wall line) holds an adjacent equal pair.
//! DUMP lines: shape game won k sum board clear keep played(0 clear, 1 keep, 2 third) stepout(the clear moves the top tile).
use g2048::board::*; use std::io::{Read, Write};
fn cell(b: u64, i: usize) -> u32 { ((b >> (4 * i)) & 15) as u32 }
fn maxpos(b: u64) -> (u32, usize) { let mut m = 0; let mut p = 0; for i in 0..16 { let e = cell(b, i); if e > m { m = e; p = i; } } (m, p) }
fn pair_in(b: u64, cs: &[usize]) -> bool { let v: Vec<u32> = cs.iter().map(|&i| cell(b, i)).filter(|&v| v > 0).collect(); v.windows(2).any(|w| w[0] == w[1]) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let lo: u64 = a[4].parse().unwrap(); let hi: u64 = a[5].parse().unwrap();
    let won: Vec<bool> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    let mut dump = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap());
    let mut ev = [[[0u64; 3]; 2]; 2]; let mut nband = [0u64; 2]; let mut gi = 0usize;
    let mut buf = [0u8; 8]; let mut g: Vec<u64> = Vec::with_capacity(1 << 16);
    loop {
        let eof = f.read_exact(&mut buf).is_err(); let w = if eof { 0 } else { u64::from_le_bytes(buf) };
        if w != 0 { g.push(w); continue; }
        if !g.is_empty() {
            let lost = !won.get(gi).copied().unwrap_or(true); let cl = lost as usize; let nb = (g.len() + 1) / 2;
            for i in 0..nb { let b = g[2 * i]; let x = if 2 * i + 1 < g.len() { g[2 * i + 1] } else { 0 }; if x == 0 { continue; }
                let s = g2048::blku::tile_sum(b); if s < lo || s > hi { continue; } nband[cl] += 1;
                let (m, p) = maxpos(b); if !(p == 0 || p == 3 || p == 12 || p == 15) { continue; }
                let (r, c) = (p / 4, p % 4);
                let rowc: Vec<usize> = (0..4).map(|k| 4 * r + k).collect(); let colc: Vec<usize> = (0..4).map(|k| 4 * k + c).collect();
                let osum = |cs: &Vec<usize>| -> u64 { cs.iter().filter(|&&i| i != p).map(|&i| { let e = cell(b, i); if e > 0 { 1u64 << e } else { 0 } }).sum() };
                let wall_is_row = osum(&rowc) >= osum(&colc);
                let wall = if wall_is_row { &rowc } else { &colc };
                let pair = if wall_is_row { [2usize, 3usize] } else { [0, 1] };
                let (z0, s0) = t.mv(b, pair[0]); let (z1, s1) = t.mv(b, pair[1]); if z0 == b || z1 == b || s0 == 0 || s1 == 0 { continue; }
                let far = if wall[0] == p { wall[3] } else { wall[0] };
                let across = |q: usize| -> Vec<usize> { if wall_is_row { (0..4).map(|k| 4 * k + q % 4).collect() } else { (0..4).map(|k| 4 * (q / 4) + k).collect() } };
                // the second line's cell next to p: one step from p across the wall line, toward the board's inside
                let q2 = if wall_is_row { if r == 0 { p + 4 } else { p - 4 } } else { if c == 0 { p + 1 } else { p - 1 } };
                for shape in 0..2 {
                    let (q, ok) = if shape == 0 {
                        let e = cell(b, far); let mid_ok = wall.iter().filter(|&&i| i != p && i != far).all(|&i| cell(b, i) + 5 >= m);
                        (far, e > 0 && e + 5 <= m && mid_ok && pair_in(b, &across(far)))
                    } else {
                        let e = cell(b, q2); let wall_ok = wall.iter().all(|&i| cell(b, i) + 5 >= m);
                        (q2, e > 0 && e <= 2 && wall_ok && pair_in(b, &across(p)))
                    };
                    if !ok { continue; }
                    let e = cell(b, q); let m0 = cell(z0, q) != e; let m1 = cell(z1, q) != e; if m0 == m1 { continue; }
                    let (zc, zk) = if m0 { (z0, z1) } else { (z1, z0) };
                    let so = (cell(zc, p) != m) as u8; let k = if x == zc { 0 } else if x == zk { 1 } else { 2 };
                    ev[shape][cl][k] += 1;
                    writeln!(dump, "{} {gi} {} {} {s} {:016x} {:016x} {:016x} {k} {so}", shape + 1, (!lost) as u8, nb - 1 - i, b, zc, zk).unwrap(); } }
            gi += 1; g.clear(); }
        if eof { break; }
    }
    println!("strayband: {} games, tile sum {lo} to {hi}: {} boards in won games, {} in lost games", gi, nband[0], nband[1]);
    for sh in 0..2 { println!("shape {}: won games clear {} keep {} third {} | lost games clear {} keep {} third {}", sh + 1, ev[sh][0][0], ev[sh][0][1], ev[sh][0][2], ev[sh][1][0], ev[sh][1][1], ev[sh][1][2]); }
}
