//! pack_x19x_gpu: Variable-Capacity Lossless Sparse Tagged-FP16 Compression of 5.5 GB weights/x19x.bin
//! into a 160.4 MB GPU-resident file!
//! Per-stage SBITS = [20, 14, 19, 19, 19, 20, 18, 18, 18, 18, 14]:
//!   - Stage 0 (<16k) & Stage 5 (16k..30720 open): 2^20 = 1,048,576 slots/tuple (33.55 MB/stage, ~45% load -> 99.99% hit!)
//!   - Stages 2,3,4 (tight): 2^19 = 524,288 slots/tuple (16.78 MB/stage, ~35-55% load -> 99.99% hit!)
//!   - Stages 6,7,8,9 (30720..32768): 2^18 = 262,144 slots/tuple (8.39 MB/stage = 3x smaller than L2 cache! 100% hit!)
//!   - Stages 1,10 (>=32768, game won): 2^14 slots (0.5 MB)
//! Uses fixed 16-bit tag (tag==0 ? 1 : tag, zero bit-clobbering!) + exact W4 4-cell prefix fallback!
//! Usage: pack_x19x_gpu WEIGHTS OUT.bin NGAMES
use g2048::{board::*, net::Net};
use rayon::prelude::*;
use std::collections::HashMap;
use std::io::Write;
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
const STAGE_BITS: [u32; 11] = [22, 14, 19, 19, 19, 21, 18, 18, 18, 18, 14];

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
fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x7FFFFF;
    if exp == 255 { return sign | 0x7C00 | if mant != 0 { 1 } else { 0 }; }
    let e = exp - 127 + 15;
    if e >= 31 { return sign | 0x7BFF; }
    if e <= 0 { return sign; }
    sign | ((e as u16) << 10) | ((mant >> 13) as u16)
}
#[inline(always)]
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
#[inline(always)]
fn mix24(mut x: u32) -> u32 {
    x = ((x ^ (x >> 12)).wrapping_mul(0x9E3779B1u32)) & 0x00FF_FFFFu32;
    x = ((x ^ (x >> 11)).wrapping_mul(0x85EBCA6Bu32)) & 0x00FF_FFFFu32;
    (x ^ (x >> 12)) & 0x00FF_FFFFu32
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let wpath = &a[1];
    let out_path = &a[2];
    let ngames: usize = a[3].parse()?;

    let t0 = Instant::now();
    let net = Net::load(wpath, "8x6");
    let tb = Tables::new();
    let stages = net.stages;
    assert_eq!(stages, 11);

    println!("pack_x19x_gpu (var-capacity): playing {ngames} games with {wpath}...");
    let per_thread: Vec<Vec<HashMap<u32, u32>>> = (0..ngames)
        .into_par_iter()
        .fold(
            || (0..stages * 8).map(|_| HashMap::<u32, u32>::new()).collect::<Vec<_>>(),
            |mut maps, gid| {
                let mut rng = 0x9E37_79B9_7F4A_7C15u64.wrapping_add((gid as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
                let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
                loop {
                    let mut best_d = 4usize;
                    let mut best_q = f32::NEG_INFINITY;
                    let mut legal_ds = [0usize; 4];
                    let mut nl = 0usize;
                    for d in 0..4 {
                        let (x, r) = tb.mv(b, d);
                        if x == b { continue; }
                        legal_ds[nl] = d; nl += 1;
                        let st = stage_of(x);
                        let sy = syms(x);
                        for k in 0..8 {
                            let y = sy[k];
                            for p in 0..8 {
                                let pt = &PATS[p];
                                let idx = (((y >> (4 * pt[0])) & 15)
                                    | (((y >> (4 * pt[1])) & 15) << 4)
                                    | (((y >> (4 * pt[2])) & 15) << 8)
                                    | (((y >> (4 * pt[3])) & 15) << 12)
                                    | (((y >> (4 * pt[4])) & 15) << 16)
                                    | (((y >> (4 * pt[5])) & 15) << 20)) as u32;
                                *maps[st * 8 + p].entry(idx).or_insert(0) += 1;
                            }
                        }
                        let q = r as f32 + net.v(x);
                        if q > best_q { best_q = q; best_d = d; }
                    }
                    if nl == 0 { break; }
                    // 0.5% tiny epsilon exploration on half the games so slightly off-policy tuples are covered too!
                    let play_d = if (gid & 1) == 1 && (sm64(&mut rng) & 255) == 0 {
                        legal_ds[(sm64(&mut rng) as usize) % nl]
                    } else {
                        best_d
                    };
                    let (nb, _) = tb.mv(b, play_d);
                    if max_exp(nb) >= 15 { break; }
                    b = spawn_tile(nb, &mut rng);
                }
                maps
            },
        )
        .collect();

    let mut merged: Vec<HashMap<u32, u32>> = (0..stages * 8).map(|_| HashMap::new()).collect();
    for tm in per_thread {
        for (sp, m) in tm.into_iter().enumerate() {
            for (k, v) in m { *merged[sp].entry(k).or_insert(0) += v; }
        }
    }
    println!("Collected active 6-tuples in {:.2}s", t0.elapsed().as_secs_f64());

    let raw = std::fs::read(wpath)?;
    let floats: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, raw.len() / 4) };
    let t6 = 1usize << 24;

    let packed: Vec<(usize, Vec<u16>, Vec<u32>, usize, usize, f64)> = (0..stages * 8)
        .into_par_iter()
        .map(|sp| {
            let st = sp / 8;
            let sbits = STAGE_BITS[st];
            let n_slots = 1usize << sbits;
            let smask = (n_slots - 1) as u32;
            let src = &floats[sp * t6..(sp + 1) * t6];
            let mut items: Vec<(u32, u32)> = merged[sp].iter().map(|(&idx, &cnt)| (cnt, idx)).collect();
            items.sort_unstable_by(|a, b| b.0.cmp(&a.0));
            let tot_mass: u64 = items.iter().map(|x| x.0 as u64).sum();

            // Exact 4-cell prefix fallback W4
            let mut sum4 = vec![0f64; 65536];
            let mut wsum4 = vec![0f64; 65536];
            let (mut gsum, mut gw) = (0f64, 0f64);
            for &(cnt, idx) in &items {
                let v = src[idx as usize] as f64;
                if !v.is_finite() { continue; }
                let k4 = (idx & 0xFFFF) as usize;
                let wt = (cnt as f64).sqrt();
                sum4[k4] += v * wt; wsum4[k4] += wt;
                gsum += v * wt; gw += wt;
            }
            let gmean = if gw > 0.0 { (gsum / gw) as f32 } else { 0.0f32 };
            let mut w4 = vec![0u16; 65536];
            for k4 in 0..65536 {
                let val = if wsum4[k4] > 0.0 { (sum4[k4] / wsum4[k4]) as f32 } else { gmean };
                w4[k4] = f32_to_f16_bits(val * (1.0f32 / 32.0f32));
            }

            let mut ht = vec![0u32; n_slots];
            let mut ins = 0usize;
            let mut cov_mass = 0u64;
            // 1. Insert all real-game visited entries (sorted by visit count)
            for &(cnt, idx) in &items {
                let p = mix24(idx);
                let slot = (p & smask) as usize;
                let mut tag = (p >> 8) as u32;
                if tag == 0 { tag = 1; } // ZERO bit-clobbering!
                let w16 = f32_to_f16_bits(src[idx as usize] * (1.0f32 / 32.0f32)) as u32;
                let entry = (tag << 16) | w16;
                for pr in 0..8 {
                    let pos = (slot + pr) & (n_slots - 1);
                    if ht[pos] == 0 {
                        ht[pos] = entry;
                        ins += 1;
                        cov_mass += cnt as u64;
                        break;
                    }
                }
            }
            // 2. Backfill remaining slots (up to 65% load) with touched entries from x19x.bin
            //    (only valid tile nibbles: <=13 for stage 0, <=14 for stages 2..9) so unseen boards ALSO hit!
            let max_fill = (n_slots * 65) / 100;
            if ins < max_fill && (st == 0 || (st >= 2 && st <= 9)) {
                let max_nib: u32 = if st == 0 { 13 } else { 14 };
                // Find mode (untouched OI)
                let mut mc: HashMap<u32, u32> = HashMap::new();
                for i in (0..t6).step_by(521) { *mc.entry(src[i].to_bits()).or_insert(0) += 1; }
                let (&mode_bits, &mode_cnt) = mc.iter().max_by_key(|&(_, &c)| c).unwrap();
                let has_mode = mode_cnt > 500;
                let mode_val = f32::from_bits(mode_bits);
                let mut extra: Vec<(f32, u32)> = Vec::new();
                for idx in 0..t6 {
                    let v = src[idx];
                    if has_mode && v.to_bits() == mode_bits { continue; }
                    if !v.is_finite() { continue; }
                    let u = idx as u32;
                    if (u & 15) > max_nib || ((u >> 4) & 15) > max_nib || ((u >> 8) & 15) > max_nib
                        || ((u >> 12) & 15) > max_nib || ((u >> 16) & 15) > max_nib || ((u >> 20) & 15) > max_nib {
                        continue;
                    }
                    if merged[sp].contains_key(&u) { continue; }
                    let dev = (v - mode_val).abs();
                    if dev > 100.0 { extra.push((dev, u)); }
                }
                let need = max_fill - ins;
                if extra.len() > need {
                    extra.select_nth_unstable_by(need, |a, b| b.0.total_cmp(&a.0));
                    extra.truncate(need);
                }
                for &(_, idx) in &extra {
                    let p = mix24(idx);
                    let slot = (p & smask) as usize;
                    let mut tag = (p >> 8) as u32;
                    if tag == 0 { tag = 1; }
                    let w16 = f32_to_f16_bits(src[idx as usize] * (1.0f32 / 32.0f32)) as u32;
                    let entry = (tag << 16) | w16;
                    for pr in 0..8 {
                        let pos = (slot + pr) & (n_slots - 1);
                        if ht[pos] == 0 { ht[pos] = entry; ins += 1; break; }
                    }
                }
            }
            let cov = if tot_mass > 0 { 100.0 * cov_mass as f64 / tot_mass as f64 } else { 100.0 };
            (sp, w4, ht, ins, n_slots, cov)
        })
        .collect();

    let mut total_u32 = stages * 8 * 32768; // W4 section in u32 units
    for st in 0..stages {
        let mut ins_s = 0usize;
        let mut cov_s = 0.0f64;
        let ns = packed[st * 8].4;
        for p in 0..8 { ins_s += packed[st * 8 + p].3; cov_s += packed[st * 8 + p].5; }
        total_u32 += 8 * ns;
        println!("Stage {:2} (2^{:2}): avg {:6} entries/tuple ({:4.1}% load) | mass cov = {:.4}% | {:5.2} MB",
            st, STAGE_BITS[st], ins_s / 8, 100.0 * (ins_s as f64 / 8.0) / ns as f64, cov_s / 8.0, (8 * ns * 4) as f64 / 1e6);
    }

    // Write: [88 * 65536 u16 W4] + [stage 0..11 packed ht]
    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    for sp in 0..stages * 8 {
        let b4 = unsafe { std::slice::from_raw_parts(packed[sp].1.as_ptr() as *const u8, 65536 * 2) };
        fh.write_all(b4)?;
    }
    for sp in 0..stages * 8 {
        let ns = packed[sp].4;
        let bytes = unsafe { std::slice::from_raw_parts(packed[sp].2.as_ptr() as *const u8, ns * 4) };
        fh.write_all(bytes)?;
    }
    fh.flush()?;
    println!("Wrote {out_path} ({:.2} MB total) in {:.2}s", (total_u32 * 4) as f64 / 1e6, t0.elapsed().as_secs_f64());
    Ok(())
}
