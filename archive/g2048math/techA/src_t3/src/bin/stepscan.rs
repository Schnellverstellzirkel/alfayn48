//! stepscan TRACE OUT DUMP [MINSTAGE] (techniques agent A, 2026-11-24; THEORY 11.26, "clear the far end of the wall line").
//! Event: the top tile (2^m, m >= 11) in a corner; the wall line is the corner's row or column, whichever holds more besides the
//! corner; the far end is the wall line's cell at the other end from the corner. A stray: a tile of 2^(m-5) or less there. The two
//! opposite moves across the wall line are both legal and both merge, and exactly one of them moves the stray (the clear) while the
//! other leaves it (the keep). Counts per stage the clear, the keep or a third move played, split by whether the clear also moves
//! the top tile (the step-out), in won and lost games. Writes every event where the clear was not played, stage >= MINSTAGE, to
//! DUMP (strict events only: middle wall cells hold chain tiles, and the far end's column holds an equal pair): game won stage k board clear keep played(1 keep, 2 third) stepout.
use g2048::board::*; use std::io::{Read, Write};
fn cell(b: u64, i: usize) -> u32 { ((b >> (4 * i)) & 15) as u32 }
fn maxpos(b: u64) -> (u32, usize) { let mut m = 0; let mut p = 0; for i in 0..16 { let e = cell(b, i); if e > m { m = e; p = i; } } (m, p) }
fn stage(m: u32, s: u64) -> usize { if m >= 14 { if s >= 31744 { 3 } else { 2 } } else if m == 13 { 1 } else { 0 } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let minst: usize = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(2);
    let won: Vec<bool> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    let mut dump = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap());
    let sn = ["top 2048 to 4096 (m 11-12)", "top 8192", "top 16384, sum < 31744", "top 16384, sum >= 31744"];
    // ev[stepout][cl][st][0 clear played, 1 keep played, 2 third move]
    let mut ev = [[[[0u64; 3]; 4]; 2]; 2]; let mut sv = [[[[0u64; 3]; 4]; 2]; 2]; let mut gi = 0usize; let mut nb_st = [[0u64; 4]; 2];
    let mut buf = [0u8; 8]; let mut g: Vec<u64> = Vec::with_capacity(1 << 16);
    loop {
        let eof = f.read_exact(&mut buf).is_err(); let w = if eof { 0 } else { u64::from_le_bytes(buf) };
        if w != 0 { g.push(w); continue; }
        if !g.is_empty() {
            let lost = !won.get(gi).copied().unwrap_or(true); let cl = lost as usize; let nb = (g.len() + 1) / 2;
            for i in 0..nb { let b = g[2 * i]; let x = if 2 * i + 1 < g.len() { g[2 * i + 1] } else { 0 }; if x == 0 { continue; }
                let (m, p) = maxpos(b); if m < 11 { continue; }
                let st = stage(m, g2048::blku::tile_sum(b)); nb_st[cl][st] += 1;
                if !(p == 0 || p == 3 || p == 12 || p == 15) { continue; }
                let (r, c) = (p / 4, p % 4);
                let rowc: Vec<usize> = (0..4).map(|k| 4 * r + k).collect(); let colc: Vec<usize> = (0..4).map(|k| 4 * k + c).collect();
                let osum = |cs: &Vec<usize>| -> u64 { cs.iter().filter(|&&i| i != p).map(|&i| { let e = cell(b, i); if e > 0 { 1u64 << e } else { 0 } }).sum() };
                let wall_is_row = osum(&rowc) >= osum(&colc);
                let wall = if wall_is_row { &rowc } else { &colc };
                let far = if wall[0] == p { wall[3] } else { wall[0] };
                let e = cell(b, far); if e == 0 || e + 5 > m { continue; }
                let pair = if wall_is_row { [2usize, 3usize] } else { [0, 1] };   // U,D across a row; L,R across a column
                let (z0, s0) = t.mv(b, pair[0]); let (z1, s1) = t.mv(b, pair[1]); if z0 == b || z1 == b || s0 == 0 || s1 == 0 { continue; }
                let m0 = cell(z0, far) != e; let m1 = cell(z1, far) != e; if m0 == m1 { continue; }
                let (zc, zk) = if m0 { (z0, z1) } else { (z1, z0) };
                let so = (cell(zc, p) != m) as usize;
                let k = if x == zc { 0 } else if x == zk { 1 } else { 2 }; ev[so][cl][st][k] += 1;
                // strict: the two middle cells of the wall line hold chain tiles (2^(m-5) or more), so the stray is all that blocks the
                // chain's next slot, and the far end's column (across the wall line) holds an adjacent equal pair (gaps skipped)
                let mid: Vec<usize> = wall.iter().copied().filter(|&i| i != p && i != far).collect();
                if mid.iter().any(|&i| cell(b, i) + 5 < m) { continue; }
                let fcol: Vec<usize> = if wall_is_row { (0..4).map(|k| 4 * k + far % 4).collect() } else { (0..4).map(|k| 4 * (far / 4) + k).collect() };
                let fv: Vec<u32> = fcol.iter().map(|&i| cell(b, i)).filter(|&v| v > 0).collect();
                if !fv.windows(2).any(|w| w[0] == w[1]) { continue; }
                sv[so][cl][st][k] += 1;
                if k > 0 && st >= minst { writeln!(dump, "{gi} {} {st} {} {:016x} {:016x} {:016x} {k} {so}", (!lost) as u8, nb - 1 - i, b, zc, zk).unwrap(); } }
            gi += 1; g.clear(); }
        if eof { break; }
    }
    println!("stepscan: {} games ({} in OUT)", gi, won.len());
    for st in 0..4 { println!("{}: boards played {} won games, {} lost games", sn[st], nb_st[0][st], nb_st[1][st]);
        for so in 0..2 { let lab = if so == 1 { "clear steps the top tile out" } else { "clear leaves the top tile" };
            println!("   {lab}: won games clear {} keep {} third {} | lost games clear {} keep {} third {}", ev[so][0][st][0], ev[so][0][st][1], ev[so][0][st][2], ev[so][1][st][0], ev[so][1][st][1], ev[so][1][st][2]);
            println!("      strict: won games clear {} keep {} third {} | lost games clear {} keep {} third {}", sv[so][0][st][0], sv[so][0][st][1], sv[so][0][st][2], sv[so][1][st][0], sv[so][1][st][1], sv[so][1][st][2]); } }
}
