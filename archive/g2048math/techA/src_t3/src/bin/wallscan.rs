//! wallscan TRACE OUT [NSHOW] (techniques agent A, 2026-11-24, failure study; coordinator: "merge toward the wall").
//! Streams a traced luck run (b x b x ... 0 per game, games in OUT's order, OUT column 1 = won). Event: the top tile (2^m) sits in
//! a corner, the two opposite moves across its wall line (the corner's row or column, whichever holds more besides the corner;
//! U and D across a row, L and R across a column) are both legal and
//! both merge, and exactly one of them lifts a chain tile off the wall line: the sum of the tiles of 2^(m-5) or more on that line
//! falls. Counts per stage how often the lifting move, the other one, or a third move was played, in won and lost games, the loss
//! rate of games by whether they ever played the lift in the stage, and prints the first NSHOW lifts played in lost games.
use g2048::board::*; use std::io::Read;
fn cell(b: u64, i: usize) -> u32 { ((b >> (4 * i)) & 15) as u32 }
fn maxpos(b: u64) -> (u32, usize) { let mut m = 0; let mut p = 0; for i in 0..16 { let e = cell(b, i); if e > m { m = e; p = i; } } (m, p) }
fn line_sum(b: u64, cells: &[usize], lo: u32) -> u64 { cells.iter().map(|&i| { let e = cell(b, i); if e >= lo { 1u64 << e } else { 0 } }).sum() }
fn row(b: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = cell(b, 4 * r + c); if e == 0 { ".".to_string() } else { (1u64 << e).to_string() } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn stage(m: u32, s: u64) -> usize { if m >= 14 { if s >= 31744 { 3 } else { 2 } } else if m == 13 { 1 } else { 0 } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let nshow: usize = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(30);
    let won: Vec<bool> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    let sn = ["top 2048 to 4096 (m 11-12)", "top 8192", "top 16384, sum < 31744", "top 16384, sum >= 31744"];
    // ev[cl][st][0 lift played, 1 other merge played, 2 third move]
    let mut ev = [[[0u64; 3]; 4]; 2]; let mut glift = [[0u64; 4]; 2]; let mut gev = [[0u64; 4]; 2]; let mut shown = 0; let mut gi = 0usize;
    let mut buf = [0u8; 8]; let mut g: Vec<u64> = Vec::with_capacity(1 << 16);
    loop {
        let eof = f.read_exact(&mut buf).is_err(); let w = if eof { 0 } else { u64::from_le_bytes(buf) };
        if w != 0 { g.push(w); continue; }
        if !g.is_empty() {
            let lost = !won.get(gi).copied().unwrap_or(true); let cl = lost as usize; let nb = (g.len() + 1) / 2;
            let mut hl = [false; 4]; let mut he = [false; 4];
            for i in 0..nb { let b = g[2 * i]; let x = if 2 * i + 1 < g.len() { g[2 * i + 1] } else { 0 }; if x == 0 { continue; }
                let (m, p) = maxpos(b); if m < 11 || !(p == 0 || p == 3 || p == 12 || p == 15) { continue; }
                let (r, c) = (p / 4, p % 4); let lo = m.saturating_sub(5);
                let rowc: Vec<usize> = (0..4).map(|k| 4 * r + k).collect(); let colc: Vec<usize> = (0..4).map(|k| 4 * k + c).collect();
                let st = stage(m, g2048::blku::tile_sum(b));
                let osum = |cs: &Vec<usize>| -> u64 { cs.iter().filter(|&&i| i != p).map(|&i| { let e = cell(b, i); if e > 0 { 1u64 << e } else { 0 } }).sum() };
                let wall_is_row = osum(&rowc) >= osum(&colc);   // the wall line: the corner's row or column, whichever holds more besides the corner
                for (pair, cells) in [([2usize, 3usize], &rowc), ([0, 1], &colc)] {   // U,D across the corner's row; L,R across its column
                    if (pair[0] == 2) != wall_is_row { continue; }
                    let (z0, s0) = t.mv(b, pair[0]); let (z1, s1) = t.mv(b, pair[1]); if z0 == b || z1 == b || s0 == 0 || s1 == 0 { continue; }
                    let before = line_sum(b, cells, lo); let l0 = line_sum(z0, cells, lo) < before; let l1 = line_sum(z1, cells, lo) < before;
                    if l0 == l1 { continue; }
                    let (zl, dl) = if l0 { (z0, pair[0]) } else { (z1, pair[1]) }; let zk = if l0 { z1 } else { z0 };
                    let k = if x == zl { 0 } else if x == zk { 1 } else { 2 }; ev[cl][st][k] += 1; he[st] = true; if k == 0 { hl[st] = true; }
                    if k == 0 && lost && st >= 2 && shown < nshow { shown += 1;
                        println!("lift played: game {gi} k {} {:016x} sum {} played {} | {}", nb - 1 - i, b, g2048::blku::tile_sum(b), "LRUD".as_bytes()[dl] as char, row(b)); } } }
            for st in 0..4 { if he[st] { gev[cl][st] += 1; if hl[st] { glift[cl][st] += 1; } } }
            gi += 1; g.clear(); }
        if eof { break; }
    }
    println!("wallscan: {} games ({} in OUT)", gi, won.len());
    for st in 0..4 { println!("{}: won games: lift {} other {} third {} | lost games: lift {} other {} third {}", sn[st], ev[0][st][0], ev[0][st][1], ev[0][st][2], ev[1][st][0], ev[1][st][1], ev[1][st][2]);
        let (wl, ll) = (glift[0][st], glift[1][st]); let (wn, ln) = (gev[0][st] - wl, gev[1][st] - ll);
        println!("   games with an event: {} won {} lost; that played a lift: {wl} won {ll} lost (loss rate {:.3}); never: {wn} won {ln} lost (loss rate {:.3})",
            gev[0][st], gev[1][st], ll as f64 / (wl + ll).max(1) as f64, ln as f64 / (wn + ln).max(1) as f64); }
}
