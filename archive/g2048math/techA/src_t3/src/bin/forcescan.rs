//! forcescan TRACE OUT [NSHOW] (techniques agent A, 2026-11-24, failure study). Streams a traced luck run (b x b x ... 0 per game,
//! games in OUT's order, OUT column 1 = won) and counts the moves where the top tile leaves its corner, split by stage (mid: a 16384
//! is on the board and the tile sum is under 31744; last: sum 31744 or more) and by kind: forced (the move was the only legal one)
//! or chosen (another legal move kept the top tile in place). For each exit it records whether the top tile is back in the same
//! corner within 40 moves. Prints the loss rate of games that reached the stage with and without a forced exit, and the first
//! NSHOW forced exits of lost games with the board, the moves before the death, the board two moves earlier and the two moves played.
use g2048::board::*; use std::io::Read;
fn maxpos(b: u64) -> (u32, usize) { let mut m = 0; let mut p = 0; for i in 0..16 { let e = ((b >> (4 * i)) & 15) as u32; if e > m { m = e; p = i; } } (m, p) }
fn corner(p: usize) -> bool { p == 0 || p == 3 || p == 12 || p == 15 }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let nshow: usize = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(30);
    let won: Vec<bool> = std::fs::read_to_string(&a[2]).unwrap().lines().map(|l| l.starts_with('1')).collect();
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    // counters [stage][kind] where stage 0 mid, 1 last; kind 0 forced, 1 chosen; per game class: 0 won, 1 lost
    let mut n_ex = [[[0u64; 2]; 2]; 2]; let mut n_back = [[[0u64; 2]; 2]; 2]; let mut n_boards = [[0u64; 2]; 2];
    let mut g_reach = [[0u64; 2]; 2]; let mut g_forced = [[0u64; 2]; 2]; let mut shown = 0; let mut gi = 0usize;
    let mut buf = [0u8; 8]; let mut g: Vec<u64> = Vec::with_capacity(1 << 16);
    loop {
        let eof = f.read_exact(&mut buf).is_err(); let w = if eof { 0 } else { u64::from_le_bytes(buf) };
        if w != 0 { g.push(w); continue; }
        if !g.is_empty() {
            let lost = !won.get(gi).copied().unwrap_or(true); let cl = lost as usize;
            let bs: Vec<u64> = g.iter().step_by(2).copied().collect(); let nb = bs.len();
            let mut reach = [false; 2]; let mut forced = [false; 2];
            for i in 0..nb { let b = bs[i]; let x = if 2 * i + 1 < g.len() { g[2 * i + 1] } else { 0 }; if x == 0 { continue; }
                let (m, p) = maxpos(b); if m < 14 { continue; } let s = g2048::blku::tile_sum(b); let st = if s >= 31744 { 1 } else { 0 };
                reach[st] = true; n_boards[cl][st] += 1; if !corner(p) { continue; }
                let legal: Vec<(usize, u64)> = (0..4).filter_map(|d| { let z = t.mv(b, d).0; if z != b { Some((d, z)) } else { None } }).collect();
                let (_, px) = maxpos(x); if px == p { continue; }
                let kind = if legal.len() == 1 { 0 } else if legal.iter().any(|&(_, z)| maxpos(z).1 == p) { 1 } else { 0 };
                n_ex[cl][st][kind] += 1; let back = (i + 1..(i + 41).min(nb)).any(|j| maxpos(bs[j]).1 == p); if back { n_back[cl][st][kind] += 1; }
                if kind == 0 { forced[st] = true; if lost && shown < nshow && st == 1 { shown += 1;
                    let pm = |j: usize| -> char { let bj = bs[j]; let xj = g[2 * j + 1]; (0..4).find(|&d| t.mv(bj, d).0 == xj).map(|d| "LRUD".as_bytes()[d] as char).unwrap_or('?') };
                    let e = if i >= 2 { format!("{:016x} {} {:016x} {}", bs[i - 2], pm(i - 2), bs[i - 1], pm(i - 1)) } else { String::new() };
                    println!("forced exit: game {} k {} {:016x} sum {} legal {} back40 {} | earlier {}", gi, nb - 1 - i, b, s, legal.len(), back, e); } } }
            for st in 0..2 { if reach[st] { g_reach[cl][st] += 1; if forced[st] { g_forced[cl][st] += 1; } } }
            gi += 1; g.clear(); }
        if eof { break; }
    }
    println!("forcescan: {} games ({} in OUT)", gi, won.len());
    for st in 0..2 { let sn = ["mid (16384 on board, sum < 31744)", "last (sum >= 31744)"][st];
        println!("{sn}: boards won {} lost {}", n_boards[0][st], n_boards[1][st]);
        for kind in 0..2 { let kn = ["forced", "chosen"][kind];
            println!("  {kn} exits: in won games {} (back within 40: {}), in lost games {} (back {})", n_ex[0][st][kind], n_back[0][st][kind], n_ex[1][st][kind], n_back[1][st][kind]); }
        let gw = g_forced[0][st]; let gl = g_forced[1][st]; let rw = g_reach[0][st] - gw; let rl = g_reach[1][st] - gl;
        println!("  games reaching the stage: {} won {} lost; with a forced exit {} won {} lost (loss rate {:.3}); without {} won {} lost (loss rate {:.3})",
            g_reach[0][st], g_reach[1][st], gw, gl, gl as f64 / (gw + gl).max(1) as f64, rw, rl, rl as f64 / (rw + rl).max(1) as f64); }
}
