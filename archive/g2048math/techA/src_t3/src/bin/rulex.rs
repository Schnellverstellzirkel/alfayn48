//! rulex TABLE START LEN OUT TRACE... (techniques agent A, 2026-11-24, round 4: learn the rule behind an exact masked table).
//! For every board to move of the traces (luck --trace format) with a 16384 and a tile sum in [START, START + LEN) that the
//! masked table covers, writes four u64 words (the fourth: list features, see below): the board turned into the table's frame (tb = fsym(b, t)), a packed word,
//! and the game number. Packed word: bits 0-3 the table's mask on the turned board (move d2 of tb is within eps of the best),
//! 4-7 the legal moves of tb, 8-11 the move played (one-hot, turned), 12-15 the turn t, 16-31 the arrangement j, 32-39 the
//! family f, 40 the game was won (a 32768 made), 48-63 the tile sum / 2.
use g2048::{board::*, blku::UMask, blkt::fsym};
use std::io::Write;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let um = UMask::open(&a[1]); let t = Tables::new(); let st: u64 = a[2].parse().unwrap(); let ln: u64 = a[3].parse().unwrap();
    let mut w = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let (mut n, mut nc, mut gid, mut odd) = (0u64, 0u64, 0u64, 0u64);
    for f in &a[5..] {
        let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        // games: b0 x0 b1 x1 ... b_last 0
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; }
            let won = max_exp(d[e - 1]) >= 15; let mut i = s0;
            while i + 1 < e { let b = d[i]; let x = d[i + 1]; let s = tsum(b);
                if max_exp(b) == 14 && s >= st && s < st + ln { n += 1;
                    if let Some(out) = um.advise(b, |dd| t.mv(b, dd).0) { nc += 1;
                        let (_, fam, _, j, _, tt) = um.t.locate(b).unwrap(); let tb = if tt == 0 { b } else { fsym(b, tt) };
                        let ok: Vec<u64> = (0..4).filter(|&dd| out[dd]).map(|dd| { let y = t.mv(b, dd).0; if tt == 0 { y } else { fsym(y, tt) } }).collect();
                        let xt = if tt == 0 { x } else { fsym(x, tt) };
                        let (mut m, mut l, mut p) = (0u64, 0u64, 0u64);
                        for d2 in 0..4 { let y = t.mv(tb, d2).0; if y == tb { continue; } l |= 1 << d2; if ok.contains(&y) { m |= 1 << d2; } if y == xt { p |= 1 << d2; } }
                        if p == 0 || m == 0 { odd += 1; }
                        let pk = m | l << 4 | p << 8 | (tt as u64) << 12 | (j as u64 & 0xffff) << 16 | (fam as u64 & 0xff) << 32 | (won as u64) << 40 | (s / 2) << 48;
                        // fourth word (list features, a small table: the 956 arrangements): per turned move d2, 16 bits: the afterstate is in the
                        // list (bit 0), spawns of a 2 that stay in the list (bits 1-5), of a 4 (bits 6-10), empty cells of the afterstate (bits 11-15)
                        let mut lw = 0u64; for d2 in 0..4 { let y = t.mv(tb, d2).0; if y == tb { continue; } let inl = um.t.locate(y).is_some() as u64;
                            let (mut n2, mut n4, mut ne) = (0u64, 0u64, 0u64); for c in 0..16 { if (y >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                                n2 += um.t.locate(y | 1u64 << (4 * c)).is_some() as u64; n4 += um.t.locate(y | 2u64 << (4 * c)).is_some() as u64; }
                            lw |= (inl | n2 << 1 | n4 << 6 | ne << 11) << (16 * d2); }
                        w.write_all(&tb.to_le_bytes()).unwrap(); w.write_all(&pk.to_le_bytes()).unwrap(); w.write_all(&gid.to_le_bytes()).unwrap(); w.write_all(&lw.to_le_bytes()).unwrap(); } }
                i += 2; }
            gid += 1; s0 = e + 1; }
    }
    eprintln!("rulex: {gid} games, {n} boards in range, {nc} covered, {odd} with no played or no masked move found in the turned frame");
}
