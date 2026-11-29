//! hash_fold: Smart Mode-Filtered Hash Projection of an unhashed 8x6 n-tuple file (e.g. weights/x19x.bin, 5.5 GB)
//! into an L2-resident hashed 8x6 weight file (e.g. HASHBITS=19 -> 92 MB FP16, HASHBITS=20 -> 184 MB FP16).
//! Usage: hash_fold IN.bin OUT.bin HASHBITS [STAGES]
use rayon::prelude::*;
use std::collections::HashMap;
use std::io::Write;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let in_path = &a[1];
    let out_path = &a[2];
    let hashbits: u32 = a[3].parse()?;
    let raw = std::fs::read(in_path)?;
    assert_eq!(raw.len() % 4, 0);
    let n_floats = raw.len() / 4;
    let t6 = 1usize << 24;
    let np = 8usize;
    let total_stages = n_floats / (np * t6);
    assert_eq!(total_stages * np * t6, n_floats, "input must be exact multiple of 8 * 16^6 floats");
    let stages: usize = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(total_stages);
    let hlen = 1usize << hashbits;
    let hmask = (hlen - 1) as u32;
    println!("hash_fold: {in_path} ({total_stages} stages) -> {out_path} ({stages} stages, HASHBITS={hashbits}, {:.2} MB FP32 / {:.2} MB FP16)",
             (stages * np * hlen * 4) as f64 / 1e6,
             (stages * np * hlen * 2) as f64 / 1e6);

    let floats: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, n_floats) };
    let mut out = vec![0f32; stages * np * hlen];

    // Process each (stage, tuple) in parallel!
    let results: Vec<(usize, usize, Vec<f32>, f64)> = (0..stages * np).into_par_iter().map(|sp| {
        let st = sp / np;
        let p = sp % np;
        let src = &floats[sp * t6..(sp + 1) * t6];

        // 1. Find the untouched sentinel value (mode of a 65536-stride sample)
        let mut counts: HashMap<u32, u32> = HashMap::new();
        for i in (0..t6).step_by(257) {
            *counts.entry(src[i].to_bits()).or_insert(0) += 1;
        }
        let (&mode_bits, &mode_cnt) = counts.iter().max_by_key(|&(_, &c)| c).unwrap();
        let has_mode = mode_cnt > 1000;
        let mode_val = f32::from_bits(mode_bits);

        let mut sum = vec![0f64; hlen];
        let mut wsum = vec![0f64; hlen];
        let mut touched = 0usize;

        for idx in 0..t6 {
            let v = src[idx];
            if has_mode && v.to_bits() == mode_bits {
                continue;
            }
            if !v.is_finite() {
                continue;
            }
            touched += 1;
            // Slight downweight of rare high-tile combinations (e.g. nibble==15) so common states dominate collisions
            let u = idx as u32;
            let mut has15 = false;
            let mut n_hi = 0u32;
            for j in 0..6 {
                let e = (u >> (4 * j)) & 15;
                if e == 15 { has15 = true; }
                if e >= 11 { n_hi += 1; }
            }
            let wt = if has15 && st >= 2 { 0.01 } else if n_hi >= 4 { 0.25 } else { 1.0 };
            let h = ((u.wrapping_mul(2654435761u32)) ^ (u >> 11)) & hmask;
            sum[h as usize] += (v as f64) * wt;
            wsum[h as usize] += wt;
        }

        let mut dst = vec![0f32; hlen];
        let fallback = if has_mode { mode_val } else { 0.0f32 };
        for h in 0..hlen {
            dst[h] = if wsum[h] > 0.0 { (sum[h] / wsum[h]) as f32 } else { fallback };
        }
        (st, p, dst, 100.0 * touched as f64 / t6 as f64)
    }).collect();

    let avg_touched: f64 = results.iter().map(|r| r.3).sum::<f64>() / results.len() as f64;
    for (st, p, dst, _) in results {
        let off = (st * np + p) * hlen;
        out[off..off + hlen].copy_from_slice(&dst);
    }

    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(out.as_ptr() as *const u8, out.len() * 4) };
    fh.write_all(bytes)?;
    fh.flush()?;
    println!("Done! Average touched entries in source: {avg_touched:.1}%. Wrote {out_path}");
    Ok(())
}
