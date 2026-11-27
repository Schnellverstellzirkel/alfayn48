//! recx START LEN OUT TABLES TRACE... (techniques agent A, 2026-11-24, round 4): the moves a player made, for rule learning.
//! TABLES = comma-separated masked tables (in the player's order) or "-". For every board to move of the traces with a tile sum in
//! [START, START + LEN), writes three u64 words: the board in a canonical frame (of the 8 turns, the one whose cells 0, 1, 2, ...
//! read as the largest number, so the largest tile sits in cell 0), a packed word, and the game number. Packed word: bits 0-3 the
//! move played (one-hot, in the canonical frame), 4-7 the legal moves, 8-11 the first table that covers the board (15 = none),
//! 12-15 the turn, 16-19 the mask of that table's allowed moves in the canonical frame, 40 the game was won, 48-63 the tile sum / 2.
use g2048::{board::*, blku::UMask, blkt::fsym};
use std::io::Write;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn key(b: u64) -> u64 { let mut k = 0u64; for i in 0..16 { k = (k << 4) | ((b >> (4 * i)) & 15); } k }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let st: u64 = a[1].parse().unwrap(); let ln: u64 = a[2].parse().unwrap();
    let ums: Vec<UMask> = if a[4] == "-" { vec![] } else { a[4].split(',').map(UMask::open).collect() };
    let mut w = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap()); let (mut n, mut gid) = (0u64, 0u64); let mut cov = vec![0u64; ums.len() + 1];
    for f in &a[5..] {
        let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; }
            let won = max_exp(d[e - 1]) >= 15; let mut i = s0;
            while i + 1 < e { let b = d[i]; let x = d[i + 1]; let s = tsum(b);
                if s >= st && s < st + ln { n += 1;
                    let tt = (0..8).max_by_key(|&k| (key(fsym(b, k)), std::cmp::Reverse(k))).unwrap(); let tb = fsym(b, tt); let xt = fsym(x, tt);
                    let mut ci = 15u64; let mut cm = 0u64;
                    for (k, um) in ums.iter().enumerate() { if let Some(out) = um.advise(b, |dd| t.mv(b, dd).0) { ci = k as u64;
                        let ok: Vec<u64> = (0..4).filter(|&dd| out[dd]).map(|dd| fsym(t.mv(b, dd).0, tt)).collect();
                        for d2 in 0..4 { let y = t.mv(tb, d2).0; if y != tb && ok.contains(&y) { cm |= 1 << d2; } } break; } }
                    cov[if ci == 15 { ums.len() } else { ci as usize }] += 1;
                    let (mut l, mut p) = (0u64, 0u64); for d2 in 0..4 { let y = t.mv(tb, d2).0; if y == tb { continue; } l |= 1 << d2; if y == xt { p |= 1 << d2; } }
                    let pk = p | l << 4 | ci << 8 | (tt as u64) << 12 | cm << 16 | (won as u64) << 40 | (s / 2) << 48;
                    w.write_all(&tb.to_le_bytes()).unwrap(); w.write_all(&pk.to_le_bytes()).unwrap(); w.write_all(&gid.to_le_bytes()).unwrap(); }
                i += 2; }
            gid += 1; s0 = e + 1; }
    }
    eprintln!("recx: {gid} games, {n} boards in range, first covering table counts {:?} (last = none)", cov);
}
