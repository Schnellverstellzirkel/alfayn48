//! distill_hier: Test Hierarchical Residual N-Tuples (8 EXACT 4-tuples + 8 HASHED 6-tuples)
//! Exact 4-tuples (16^4 = 65536 each, 1.05 MB FP16/stage, ZERO collisions) absorb 95% of variance;
//! Hashed 6-tuples (2^19 each, 8.39 MB FP16/stage) learn only the tiny 6-cell residual!
//! Total 11-stage FP16 size = 103.8 MB (655x smaller than 68 GB; active stage = 9.4 MB in 24 MB L2!).
use g2048::board::*;
use rayon::prelude::*;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

const PATS4: [[usize; 4]; 8] = [
    [0, 1, 2, 3], // top row
    [4, 5, 6, 7], // second row
    [0, 1, 4, 5], // corner 2x2
    [1, 2, 5, 6], // edge 2x2
    [5, 6, 9, 10], // center 2x2
    [0, 1, 2, 4], // corner L
    [1, 2, 4, 5], // Z-tetromino
    [0, 1, 4, 8], // long corner L
];

const PATS6: [[usize; 6]; 8] = [
    [0, 1, 2, 4, 5, 6],
    [4, 5, 6, 7, 8, 9],
    [0, 1, 2, 3, 4, 5],
    [2, 3, 4, 5, 6, 9],
    [0, 1, 2, 5, 9, 10],
    [3, 4, 5, 6, 7, 8],
    [1, 3, 4, 5, 6, 7],
    [0, 1, 4, 8, 9, 10],
];

const SUMSPLIT: [u32; 7] = [24576, 28672, 30720, 31744, 32256, 32512, 32768];
const TMAP: [usize; 16] = [5, 5, 5, 6, 7, 8, 9, 10, 2, 3, 4, 6, 7, 8, 9, 10];

#[inline(always)]
fn flip_h(b: u64) -> u64 {
    ((b & 0x000F_000F_000F_000F) << 12)
        | ((b & 0x00F0_00F0_00F0_00F0) << 4)
        | ((b & 0x0F00_0F00_0F00_0F00) >> 4)
        | ((b & 0xF000_F000_F000_F000) >> 12)
}
#[inline(always)]
fn flip_v(b: u64) -> u64 {
    (b << 48)
        | ((b << 16) & 0x0000_FFFF_0000_0000)
        | ((b >> 16) & 0x0000_0000_FFFF_0000)
        | (b >> 48)
}
#[inline(always)]
fn syms(b: u64) -> [u64; 8] {
    let t = transpose(b);
    let fv = flip_v(b);
    let ft = flip_v(t);
    [b, flip_h(b), fv, flip_h(fv), t, flip_h(t), ft, flip_h(ft)]
}
#[inline(always)]
fn stage_of(b: u64) -> usize {
    let (mut mx, mut ne, mut ts) = (0u32, 0u32, 0u32);
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 15) as u32;
        if e > mx { mx = e; }
        if e == 0 { ne += 1; } else { ts += 1u32 << e; }
    }
    if mx < 14 { return 0; }
    if mx > 14 { return 1; }
    let mut k = 0usize;
    for &s in &SUMSPLIT { if ts >= s { k += 1; } }
    if ne <= 3 { TMAP[8 + k] } else { TMAP[k] }
}
#[inline(always)]
fn hash_idx(idx: u32, hmask: u32) -> usize {
    (((idx.wrapping_mul(2654435761u32)) ^ (idx >> 11)) & hmask) as usize
}
#[inline(always)]
fn atomic_add_f32(a: &AtomicU32, delta: f32) {
    let mut old = a.load(Ordering::Relaxed);
    loop {
        let new = (f32::from_bits(old) + delta).to_bits();
        match a.compare_exchange_weak(old, new, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(x) => old = x,
        }
    }
}

struct BoardRec { n: u8, st: [u8; 4], nb: [u64; 4], r: [f32; 4], v: [f32; 4] }

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let in_path = &a[1];
    let out_path = &a[2];
    let hashbits: u32 = a[3].parse()?;
    let stages: usize = a[4].parse()?;
    let epochs: usize = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(15);

    let t0 = Instant::now();
    let raw = std::fs::read(in_path)?;
    let n_boards = raw.len() / 24;
    let tables = Tables::new();
    let recs: Vec<BoardRec> = (0..n_boards)
        .into_par_iter()
        .filter_map(|i| {
            let off = i * 24;
            let b = u64::from_le_bytes(raw[off..off + 8].try_into().unwrap());
            let mut rec = BoardRec { n: 0, st: [0; 4], nb: [0; 4], r: [0.0; 4], v: [0.0; 4] };
            for d in 0..4 {
                let v = f32::from_le_bytes(raw[off + 8 + d * 4..off + 12 + d * 4].try_into().unwrap());
                if v.is_finite() {
                    let (nb, sc) = tables.mv(b, d);
                    if nb != b {
                        let k = rec.n as usize;
                        rec.nb[k] = nb; rec.st[k] = stage_of(nb) as u8; rec.r[k] = sc as f32; rec.v[k] = v; rec.n += 1;
                    }
                }
            }
            if rec.n > 0 { Some(rec) } else { None }
        })
        .collect();
    drop(raw);

    let t4 = 65536usize;
    let hlen = 1usize << hashbits;
    let hmask = (hlen - 1) as u32;
    let w4: Vec<AtomicU32> = (0..stages * 8 * t4).map(|_| AtomicU32::new(0)).collect();
    let w6: Vec<AtomicU32> = (0..stages * 8 * hlen).map(|_| AtomicU32::new(0)).collect();
    println!("distill_hier: {} boards | W4={:.2} MB FP16 + W6={:.2} MB FP16 = {:.2} MB TOTAL",
        recs.len(), (w4.len() * 2) as f64 / 1e6, (w6.len() * 2) as f64 / 1e6, ((w4.len() + w6.len()) * 2) as f64 / 1e6);

    for ep in 0..epochs {
        let ep_t0 = Instant::now();
        // Phase 1 (ep 0..3): train exact W4 first to absorb 95% of main-effect variance!
        // Phase 2 (ep 3..): train W4 + W6 residual jointly!
        let use_w6 = ep >= 3;
        let lr4 = (if ep < 3 { 0.30 } else { 0.15 * (0.85f32).powi((ep - 3) as i32) }) / 64.0;
        let lr6 = (0.20 * (0.85f32).powi((ep.saturating_sub(3)) as i32)) / 64.0;

        let (sq_err, top1_ok, tot_b) = recs
            .par_iter()
            .fold(
                || (0f64, 0u64, 0u64),
                |(mut se, mut ok, mut tb), rec| {
                    let n = rec.n as usize;
                    let mut i4 = [[0usize; 64]; 4];
                    let mut i6 = [[0usize; 64]; 4];
                    let mut preds = [0f32; 4];
                    let (mut bt, mut bp) = (0usize, 0usize);
                    let (mut btq, mut bpq) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
                    let (mut mt, mut mp) = (0f32, 0f32);

                    for m in 0..n {
                        let b4 = (rec.st[m] as usize) * 8 * t4;
                        let b6 = (rec.st[m] as usize) * 8 * hlen;
                        let s = syms(rec.nb[m]);
                        let mut pred = 0f32;
                        let mut c = 0usize;
                        for k in 0..8 {
                            let x = s[k];
                            for p in 0..8 {
                                let pt4 = &PATS4[p];
                                let idx4 = (((x >> (4 * pt4[0])) & 15)
                                    | (((x >> (4 * pt4[1])) & 15) << 4)
                                    | (((x >> (4 * pt4[2])) & 15) << 8)
                                    | (((x >> (4 * pt4[3])) & 15) << 12)) as usize;
                                let p4 = b4 + p * t4 + idx4;
                                i4[m][c] = p4;
                                pred += f32::from_bits(w4[p4].load(Ordering::Relaxed));
                                if use_w6 {
                                    let pt6 = &PATS6[p];
                                    let idx6 = (((x >> (4 * pt6[0])) & 15)
                                        | (((x >> (4 * pt6[1])) & 15) << 4)
                                        | (((x >> (4 * pt6[2])) & 15) << 8)
                                        | (((x >> (4 * pt6[3])) & 15) << 12)
                                        | (((x >> (4 * pt6[4])) & 15) << 16)
                                        | (((x >> (4 * pt6[5])) & 15) << 20)) as u32;
                                    let p6 = b6 + p * hlen + hash_idx(idx6, hmask);
                                    i6[m][c] = p6;
                                    pred += f32::from_bits(w6[p6].load(Ordering::Relaxed));
                                }
                                c += 1;
                            }
                        }
                        preds[m] = pred;
                        let tq = rec.r[m] + rec.v[m];
                        let pq = rec.r[m] + pred;
                        if tq > btq { btq = tq; bt = m; }
                        if pq > bpq { bpq = pq; bp = m; }
                        mt += rec.v[m]; mp += pred;
                    }
                    if bt == bp { ok += 1; }
                    tb += 1;
                    mt /= n as f32; mp /= n as f32;

                    for m in 0..n {
                        let e_abs = rec.v[m] - preds[m];
                        let e_adv = (rec.v[m] - mt) - (preds[m] - mp);
                        let g = 0.25 * e_abs + 1.0 * e_adv;
                        let s4 = lr4 * g;
                        for &pos in &i4[m] { atomic_add_f32(&w4[pos], s4); }
                        if use_w6 {
                            let s6 = lr6 * g;
                            for &pos in &i6[m] { atomic_add_f32(&w6[pos], s6); }
                        }
                        se += (e_abs as f64) * (e_abs as f64);
                    }
                    (se, ok, tb)
                },
            )
            .reduce(|| (0f64, 0u64, 0u64), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let rmse = (sq_err / (tot_b as f64 * 3.55)).sqrt();
        println!("Epoch {:2}/{epochs} ({}): top1={:.2}% | RMSE={:7.1} | {:.2}s",
            ep + 1, if use_w6 { "4+6" } else { "4  " },
            100.0 * top1_ok as f64 / tot_b as f64, rmse, ep_t0.elapsed().as_secs_f64());
    }

    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let o4: Vec<f32> = w4.iter().map(|a| f32::from_bits(a.load(Ordering::Relaxed))).collect();
    let o6: Vec<f32> = w6.iter().map(|a| f32::from_bits(a.load(Ordering::Relaxed))).collect();
    fh.write_all(unsafe { std::slice::from_raw_parts(o4.as_ptr() as *const u8, o4.len() * 4) })?;
    fh.write_all(unsafe { std::slice::from_raw_parts(o6.as_ptr() as *const u8, o6.len() * 4) })?;
    fh.flush()?;
    println!("Saved {out_path} in {:.2}s", t0.elapsed().as_secs_f64());
    Ok(())
}
