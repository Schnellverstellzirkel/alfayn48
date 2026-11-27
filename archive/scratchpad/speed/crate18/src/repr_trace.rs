//! repr_trace: a lossless form of the trace files of luck --trace (data agent, 2026-11-21).
//!
//! A raw trace is u64 words, game after game, a zero word after each game. With --trace the words of a game are the
//! boards to move; with --tracex they are b0 x0 b1 x1 ... bT xT b_last. In both forms every word after the first of a
//! game follows from the word before it by one move (x = the board after move d) or by one new tile (a 2 or a 4 on
//! an empty cell). So a game is its first board and one byte per word after it:
//!   0x00..0x03  the word is the board after move d (as Tables::mv)
//!   0x04 + s    the word is the word before plus a new tile, s = cell + 16 if the tile is a 4 (0x04..0x23)
//!   0x24 + 32 d + s  move d and then the new tile s (0x24..0xA3): the form of --trace, which has no x words
//!   0xFE        escape: the next 8 bytes are the word itself (anything that is not one of the above)
//!   0xFF        end of the game (the zero word)
//! File: magic "G2048RT1", u64 number of raw words, then the games. The first board of a game is written raw (8
//! bytes); a game with no board is written as 8 zero bytes followed by 0xFF.
//! Reading gives back the raw words bit for bit (the tool checks this before it keeps a file).
use crate::board::Tables;

pub const MAGIC: [u8; 8] = *b"G2048RT1";

#[inline] fn spawn_of(x: u64, y: u64) -> Option<u8> {
    // y = x plus one tile of exponent 1 or 2 on a cell that is empty in x
    let d = x ^ y; if d == 0 { return None; } let c = d.trailing_zeros() / 4;
    if d & !(0xFu64 << (4 * c)) != 0 || (x >> (4 * c)) & 15 != 0 { return None; }
    let e = (y >> (4 * c)) & 15; if e == 1 || e == 2 { Some((c as u8) | ((e as u8 - 1) << 4)) } else { None }
}

pub fn encode(t: &Tables, raw: &[u64]) -> Vec<u8> {
    let mut o = Vec::with_capacity(raw.len() + 64); o.extend_from_slice(&MAGIC); o.extend_from_slice(&(raw.len() as u64).to_le_bytes());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == 0 { o.extend_from_slice(&0u64.to_le_bytes()); o.push(0xFF); i += 1; continue; }
        o.extend_from_slice(&raw[i].to_le_bytes()); let mut p = raw[i]; i += 1;
        while i < raw.len() && raw[i] != 0 {
            let y = raw[i];
            let code = (0..4).find(|&d| t.mv(p, d).0 == y && y != p).map(|d| d as u8)
                .or_else(|| spawn_of(p, y).map(|s| 0x04 + s))
                .or_else(|| (0..4).find_map(|d| { let x = t.mv(p, d).0; if x == p { return None; } spawn_of(x, y).map(|s| 0x24 + 32 * d as u8 + s) }));
            match code { Some(c) => o.push(c), None => { o.push(0xFE); o.extend_from_slice(&y.to_le_bytes()); } }
            p = y; i += 1;
        }
        if i < raw.len() { o.push(0xFF); i += 1; }   // the zero word that closes the game
        else { o.push(0xFD); }                         // a file cut inside a game (no zero word at the end)
    }
    o
}

pub fn decode(t: &Tables, z: &[u8]) -> Vec<u64> {
    assert!(z.len() >= 16 && z[..8] == MAGIC, "not a G2048RT1 file");
    let n = u64::from_le_bytes(z[8..16].try_into().unwrap()) as usize; let mut o: Vec<u64> = Vec::with_capacity(n); let mut k = 16;
    let rd = |k: &mut usize| -> u64 { let v = u64::from_le_bytes(z[*k..*k + 8].try_into().unwrap()); *k += 8; v };
    while k < z.len() {
        let b0 = rd(&mut k); if b0 == 0 { assert_eq!(z[k], 0xFF); k += 1; o.push(0); continue; }
        o.push(b0); let mut p = b0;
        loop {
            let c = z[k]; k += 1;
            let y = match c { 0xFF => { o.push(0); break; } 0xFD => break, 0xFE => rd(&mut k),
                0..=3 => t.mv(p, c as usize).0,
                0x04..=0x23 => { let s = c - 0x04; p | (((s >> 4) as u64 + 1) << (4 * (s & 15) as u64)) }
                0x24..=0xA3 => { let (d, s) = ((c - 0x24) / 32, (c - 0x24) % 32); t.mv(p, d as usize).0 | (((s >> 4) as u64 + 1) << (4 * (s & 15) as u64)) }
                _ => panic!("bad code {c:#x} at byte {}", k - 1) };
            o.push(y); p = y;
        }
    }
    assert_eq!(o.len(), n, "word count"); o
}

/// "G2048RT2": magic, u64 length of the G2048RT1 bytes, then one zstd frame of them (22.7 times the raw trace at level 19)
pub const MAGIC2: [u8; 8] = *b"G2048RT2";
pub fn wrap(rt1: &[u8], level: i32) -> Vec<u8> { let mut o = MAGIC2.to_vec(); o.extend_from_slice(&(rt1.len() as u64).to_le_bytes()); o.extend_from_slice(&crate::zs::compress(rt1, level)); o }
pub fn unwrap(z: &[u8]) -> Vec<u8> { assert!(z[..8] == MAGIC2); let n = u64::from_le_bytes(z[8..16].try_into().unwrap()) as usize; let mut o = vec![0u8; n];
    assert_eq!(crate::zs::decompress(&z[16..], &mut o), n, "G2048RT2: length"); o }
/// the words of a trace file in any of its forms: raw u64 words (luck --trace), G2048RT1 or G2048RT2. Readers of traces
/// (luckcol, tdlines --lines and --pool) call this, so a coded copy reads as the raw file, word for word.
pub fn read_any(path: &str) -> Vec<u64> {
    let z = std::fs::read(path).unwrap();
    if z.len() >= 16 && z[..8] == MAGIC2 { decode(&Tables::new(), &unwrap(&z)) }
    else if z.len() >= 16 && z[..8] == MAGIC { decode(&Tables::new(), &z) }
    else { z.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() }
}
