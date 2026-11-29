//! dump_f94 WEIGHTS NET OUT NGAMES: play NGAMES greedy 1-ply f94 games and dump
//! (u64 board, f32 v0, f32 v1, f32 v2, f32 v3) = 24 bytes/board (f32::NAN for illegal moves)
//! so neural distillation can train with EXACT pairwise Q-difference + listwise ranking loss!
use g2048::{board::*, net::Net};
use rayon::prelude::*;
use std::io::Write;

fn sm64(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn spawn_tile(b: u64, rng: &mut u64) -> u64 {
    let mut emp = [0usize; 16];
    let mut ne = 0usize;
    for i in 0..16 { if ((b >> (4 * i)) & 15) == 0 { emp[ne] = i; ne += 1; } }
    if ne == 0 { return b; }
    let idx = emp[(sm64(rng) as usize) % ne];
    let tile = if (sm64(rng) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
    b | (tile << (4 * idx))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let weights = &a[1];
    let arch = &a[2];
    let out_path = &a[3];
    let ngames: usize = a[4].parse().unwrap();

    let net = Net::load(weights, arch);
    let t = Tables::new();

    let chunks: Vec<(Vec<u8>, u64, u64, u64)> = (0..ngames).into_par_iter().map(|gid| {
        let mut rng = 0x9E37_79B9_7F4A_7C15u64.wrapping_add((gid as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut buf: Vec<u8> = Vec::with_capacity(131072);
        let mut recs = 0u64;
        let mut step = 0u64;
        loop {
            let mut best_d = 4usize;
            let mut best_q = f32::NEG_INFINITY;
            let mut vs = [f32::NAN; 4];
            let mut nl = 0usize;
            for d in 0..4 {
                let (x, r) = t.mv(b, d);
                if x == b { continue; }
                let v = net.v(x);
                let q = r as f32 + v;
                vs[d] = v;
                nl += 1;
                if q > best_q { best_q = q; best_d = d; }
            }
            if nl == 0 { break; }
            let ts = g2048::net::tile_sum(b);
            // Keep ALL early boards (<2048) AND all late boards (>=16384), 1/2 of mid!
            let keep = ts < 2048 || ts >= 16384 || (step & 1) == 0;
            if keep {
                buf.extend_from_slice(&b.to_le_bytes());
                for d in 0..4 { buf.extend_from_slice(&vs[d].to_le_bytes()); }
                recs += 1;
            }
            b = spawn_tile(t.mv(b, best_d).0, &mut rng);
            step += 1;
            if max_exp(b) >= 15 { break; }
        }
        (buf, recs, (max_exp(b) >= 14) as u64, (max_exp(b) >= 15) as u64)
    }).collect();

    let mut f = std::io::BufWriter::new(std::fs::File::create(out_path).expect("out"));
    let (mut total_r, mut total_16, mut total_32) = (0u64, 0u64, 0u64);
    for (buf, r, w16, w32) in chunks {
        f.write_all(&buf).unwrap();
        total_r += r;
        total_16 += w16;
        total_32 += w32;
    }
    eprintln!("dump_f94: {ngames} games | 16k: {total_16} ({:.1}%) | 32k: {total_32} ({:.1}%) | {total_r} boards -> {out_path}",
        100.0 * total_16 as f64 / ngames as f64, 100.0 * total_32 as f64 / ngames as f64);
}
