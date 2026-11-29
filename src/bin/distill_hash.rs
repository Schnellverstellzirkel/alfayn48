//! distill_hash: Advantage-Weighted Hash Distillation of f94 (5.5 GB) into L2-resident
//! hashed 8x6 (92 MB FP16 for H=19, 184 MB FP16 for H=20).
//! Minimizes BOTH absolute value MSE AND 8x-weighted within-board Q-advantage MSE
//! so the exact move ordering of f94 is preserved!
//! Usage: distill_hash F94_BOARDS.bin OUT.bin HASHBITS STAGES [EPOCHS] [LR]
use g2048::board::*;
use rayon::prelude::*;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

const PATS: [[usize; 6]; 8] = [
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
    let mut mx = 0u32;
    let mut ne = 0u32;
    let mut ts = 0u32;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 15) as u32;
        if e > mx { mx = e; }
        if e == 0 { ne += 1; } else { ts += 1u32 << e; }
    }
    if mx < 14 { return 0; }
    if mx > 14 { return 1; }
    let mut k = 0usize;
    for &s in &SUMSPLIT {
        if ts >= s { k += 1; }
    }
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

struct BoardRec {
    n: u8,
    st: [u8; 4],
    nb: [u64; 4],
    r: [f32; 4],
    v: [f32; 4],
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let in_path = &a[1];
    let out_path = &a[2];
    let hashbits: u32 = a[3].parse()?;
    let stages: usize = a[4].parse()?;
    let epochs: usize = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(15);
    let lr0: f32 = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(0.20);

    let t0 = Instant::now();
    let raw = std::fs::read(in_path)?;
    assert_eq!(raw.len() % 24, 0);
    let n_boards = raw.len() / 24;
    let tables = Tables::new();

    println!("distill_hash (advantage-weighted): unpacking {n_boards} boards from {in_path}...");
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
                        rec.nb[k] = nb;
                        rec.st[k] = stage_of(nb) as u8;
                        rec.r[k] = sc as f32;
                        rec.v[k] = v;
                        rec.n += 1;
                    }
                }
            }
            if rec.n > 0 { Some(rec) } else { None }
        })
        .collect();
    drop(raw);
    println!("Unpacked {} boards in {:.2}s", recs.len(), t0.elapsed().as_secs_f64());

    let hlen = 1usize << hashbits;
    let hmask = (hlen - 1) as u32;
    let total_w = stages * 8 * hlen;
    let w: Vec<AtomicU32> = (0..total_w).map(|_| AtomicU32::new(0)).collect();

    for ep in 0..epochs {
        let ep_t0 = Instant::now();
        let lr = lr0 * (0.80f32).powi(ep as i32) / 64.0;
        let (sq_err, top1_ok, tot_b) = recs
            .par_iter()
            .fold(
                || (0f64, 0u64, 0u64),
                |(mut se, mut ok, mut tb), rec| {
                    let n = rec.n as usize;
                    let mut idxs = [[0usize; 64]; 4];
                    let mut preds = [0f32; 4];
                    let mut best_t = 0usize;
                    let mut best_p = 0usize;
                    let mut best_tq = f32::NEG_INFINITY;
                    let mut best_pq = f32::NEG_INFINITY;
                    let mut mean_t = 0f32;
                    let mut mean_p = 0f32;

                    for m in 0..n {
                        let base = (rec.st[m] as usize) * 8 * hlen;
                        let s = syms(rec.nb[m]);
                        let mut pred = 0f32;
                        let mut c = 0usize;
                        for k in 0..8 {
                            let x = s[k];
                            for p in 0..8 {
                                let pt = &PATS[p];
                                let mut idx = 0u32;
                                for j in 0..6 {
                                    idx |= (((x >> (4 * pt[j])) & 15) as u32) << (4 * j);
                                }
                                let pos = base + p * hlen + hash_idx(idx, hmask);
                                idxs[m][c] = pos;
                                c += 1;
                                pred += f32::from_bits(w[pos].load(Ordering::Relaxed));
                            }
                        }
                        preds[m] = pred;
                        let tq = rec.r[m] + rec.v[m];
                        let pq = rec.r[m] + pred;
                        if tq > best_tq { best_tq = tq; best_t = m; }
                        if pq > best_pq { best_pq = pq; best_p = m; }
                        mean_t += rec.v[m];
                        mean_p += pred;
                    }
                    if best_t == best_p { ok += 1; }
                    tb += 1;
                    mean_t /= n as f32;
                    mean_p /= n as f32;

                    // Combined absolute MSE (0.25) + within-board Q-advantage MSE (1.0)
                    for m in 0..n {
                        let err_abs = rec.v[m] - preds[m];
                        let err_adv = (rec.v[m] - mean_t) - (preds[m] - mean_p);
                        let step = lr * (0.25 * err_abs + 1.0 * err_adv);
                        for &pos in &idxs[m] {
                            atomic_add_f32(&w[pos], step);
                        }
                        se += (err_abs as f64) * (err_abs as f64);
                    }
                    (se, ok, tb)
                },
            )
            .reduce(|| (0f64, 0u64, 0u64), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let rmse = (sq_err / (tot_b as f64 * 3.55)).sqrt();
        println!(
            "Epoch {:2}/{epochs}: top1={:.2}% | RMSE={:7.1} | {:.2}s",
            ep + 1,
            100.0 * top1_ok as f64 / tot_b as f64,
            rmse,
            ep_t0.elapsed().as_secs_f64()
        );
    }

    let out_f32: Vec<f32> = w.iter().map(|a| f32::from_bits(a.load(Ordering::Relaxed))).collect();
    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(out_f32.as_ptr() as *const u8, out_f32.len() * 4) };
    fh.write_all(bytes)?;
    fh.flush()?;
    println!("Saved {out_path} in {:.2}s", t0.elapsed().as_secs_f64());
    Ok(())
}
