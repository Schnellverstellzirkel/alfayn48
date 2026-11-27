//! f94resid WEIGHTS NET OUT TRACE...: rows for the residual of a value network against the realized win (Lean agent,
//! 2026-11-23). TRACE is a `luck --trace` file: games separated by a 0 word, each a board to move followed by its
//! afterstate. For every board to move B_t with a 16384 and no 32768 that is full (0 empty cells) or falls in a 1/8
//! sample (hash of game and move), one row of 40 bytes, little endian:
//!   u64 board, u32 game, u32 t, u32 moves left, u32 tile sum, f32 v1 = max over legal moves of r + V(after),
//!   f32 vc = r + V(after) of the move played, u8 file, u8 won (a 32768 made), u8 empty cells of B_t,
//!   u8 empty cells of the afterstate before (255 at t = 0), u8 flags (1 = in the sample, 2 = full), 3 bytes of 0.
//! v1 and vc are NaN when the board has no legal move. Run with the table rule of the networks in the environment.
use g2048::{board::*, net::Net};
use rayon::prelude::*;
use std::io::Write;
fn tsum(b: u64) -> u32 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u32 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let files: Vec<String> = a[4..].to_vec();
    let out: Vec<(Vec<u8>, u64, u64, u64)> = files.par_iter().enumerate().map(|(fi, f)| {
        let bytes = std::fs::read(f).expect("trace");
        let d: Vec<u64> = bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut buf: Vec<u8> = Vec::new(); let (mut games, mut skipped, mut rows) = (0u64, 0u64, 0u64);
        let mut st = 0usize;
        for e in 0..d.len() {
            if d[e] != 0 { continue; }
            let g = &d[st..e]; st = e + 1;
            if g.len() < 6 { continue; }
            if tsum(g[0]) != tsum(g[1]) { skipped += 1; continue; }
            let gid = (fi as u64) * 1_000_000 + games; games += 1;
            let won = g.iter().any(|&x| max_exp(x) >= 15) as u8;
            let nb = (g.len() + 1) / 2;
            for k in 0..nb {
                let b = g[2 * k];
                if max_exp(b) != 14 { continue; }
                let emp = count_empty(b) as u8;
                let h = (gid.wrapping_mul(0x9E3779B97F4A7C15) ^ (k as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)).wrapping_mul(0x165667B19E3779F9) >> 61;
                let samp = h == 0; let full = emp == 0;
                if !samp && !full { continue; }
                let mut v1 = f32::NEG_INFINITY; let mut vc = f32::NAN;
                let aft = if 2 * k + 1 < g.len() { Some(g[2 * k + 1]) } else { None };
                for dir in 0..4 { let (x, r) = t.mv(b, dir); if x == b { continue; }
                    let v = r as f32 + net.v(x); if v > v1 { v1 = v; }
                    if Some(x) == aft { vc = v; } }
                if v1 == f32::NEG_INFINITY { v1 = f32::NAN; }
                let pemp: u8 = if k == 0 { 255 } else { count_empty(g[2 * k - 1]) as u8 };
                buf.extend_from_slice(&b.to_le_bytes()); buf.extend_from_slice(&(gid as u32).to_le_bytes());
                buf.extend_from_slice(&(k as u32).to_le_bytes()); buf.extend_from_slice(&((nb - 1 - k) as u32).to_le_bytes());
                buf.extend_from_slice(&tsum(b).to_le_bytes()); buf.extend_from_slice(&v1.to_le_bytes()); buf.extend_from_slice(&vc.to_le_bytes());
                buf.extend_from_slice(&[fi as u8, won, emp, pemp, (samp as u8) | ((full as u8) << 1), 0, 0, 0]);
                rows += 1;
            }
        }
        eprintln!("{f}: {games} games, {skipped} skipped, {rows} rows");
        (buf, games, skipped, rows)
    }).collect();
    let mut w = std::io::BufWriter::new(std::fs::File::create(&a[3]).expect("out"));
    let (mut g, mut r) = (0, 0);
    for (b, gg, _, rr) in &out { w.write_all(b).unwrap(); g += gg; r += rr; }
    eprintln!("total {g} games, {r} rows");
}
