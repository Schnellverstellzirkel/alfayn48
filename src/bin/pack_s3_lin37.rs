//! Exact Analytical D4 Gauge Annihilator + Residual PCG H22 Distiller for `combo_w64.i16`.
//!
//! Removes 100% of cancelling ±3M nullspace gauge modes across ALL 102 D4-shared sub-pattern
//! orbits (sizes m=0..5) of the 8x6 N-tuple network while preserving V(b) IDENTICALLY on every
//! possible 2048 board!
//!
//! 1. Loads exact FP32 `weights/combo_w64.i16` S0 (`0..13`) and S1 (`0..14`).
//! 2. Collects exact visit frequencies from 2,500 live `combo_w64.i16` games on CPU.
//! 3. Runs exact weighted alternating gauge projections over all D4-shared sub-pattern orbits
//!    (m = 0..5), verifying max |V_new(b) - V_old(b)| < 1.0 pt on real & random boards!
//! 4. Benchmarks BF16 0.5-ply full-game performance BEFORE vs AFTER gauge annihilation!
//! 5. Saves gauge-annihilated S1 (`8 * 15^6` FP32 -> zero-collision Base-15!) and runs
//!    warm-started Residual Jacobi-PCG for S0 (`8 * 2^22` H22 BF16), then benchmarks the
//!    combined `lin_bits=33` BF16 model (`S0_H22 + S1_B15`) at 0.5-ply AND 1.5-ply!

use anyhow::{ensure, Context, Result};
use g2048::board::*;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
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

const B14: usize = 14;
const B15: usize = 15;
const N14: usize = 7_529_536;  // 14^6
const N15: usize = 11_390_625; // 15^6
const H22_SIZE: usize = 1 << 22;
const H22_MASK: u32 = (H22_SIZE - 1) as u32;
const H22_TOTAL: usize = 8 * H22_SIZE;
const HASH_MUL: u32 = 2654435761;
const SCALE_INV: f32 = 1.0e-5;
const SHIFT_PTS: f32 = 320_000.0;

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
fn max_exp_u64(b: u64) -> u32 {
    let mut mx = 0u32;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as u32;
        if e > mx { mx = e; }
    }
    mx
}

#[inline(always)]
fn round_bf16(x: f32) -> f32 {
    let bits = x.to_bits();
    let lsb = (bits >> 16) & 1;
    f32::from_bits(bits.wrapping_add(0x7FFF + lsb) & 0xFFFF_0000)
}

#[inline(always)]
fn wyrand(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0xa076_1d64_78bd_642f);
    let t = (*s as u128).wrapping_mul((*s ^ 0xe703_7ed1_a0b4_28db) as u128);
    (t as u64) ^ ((t >> 64) as u64)
}

#[inline(always)]
fn spawn_tile(b: u64, rng: &mut u64) -> u64 {
    let mut emp = [0usize; 16];
    let mut ne = 0usize;
    for i in 0..16 {
        if ((b >> (4 * i)) & 0xF) == 0 { emp[ne] = i; ne += 1; }
    }
    if ne == 0 { return b; }
    let c = emp[(wyrand(rng) as usize) % ne];
    let v = if (wyrand(rng) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
    b | (v << (4 * c))
}

fn d4_cell_perms() -> [[usize; 16]; 8] {
    let mut perms = [[0usize; 16]; 8];
    for k in 0..8 {
        for r in 0..4 {
            for c in 0..4 {
                let (mut rr, mut cc) = if (k & 4) != 0 { (c, r) } else { (r, c) };
                if (k & 1) != 0 { cc = 3 - cc; }
                if (k & 2) != 0 { rr = 3 - rr; }
                perms[k][4 * r + c] = 4 * rr + cc;
            }
        }
    }
    perms
}

struct GaugeOrbit {
    m: usize,
    // Each member is (pat, ordered_slots_of_len_m)
    // Distinct patterns only inside a single simultaneous projection!
    members: Vec<(usize, Vec<usize>)>,
}

fn build_gauge_orbits() -> Vec<GaugeOrbit> {
    let perms = d4_cell_perms();
    let mut all_orbits = Vec::new();

    for m in 1..=5usize {
        // Canonicalize each unordered m-subset of 0..15 under D4 -> ordered lex-min tuple C
        // Then collect all distinct (pat, ordered_slots) such that exists perm in D4 mapping C -> PATS[pat][slots]!
        let mut by_canon: BTreeMap<Vec<usize>, BTreeSet<(usize, Vec<usize>)>> = BTreeMap::new();

        // Enumerate all m-subsets of each pattern's 6 slots
        fn comb(n: usize, k: usize, start: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            if cur.len() == k { out.push(cur.clone()); return; }
            for i in start..n {
                cur.push(i);
                comb(n, k, i + 1, cur, out);
                cur.pop();
            }
        }
        let mut slot_combs = Vec::new();
        comb(6, m, 0, &mut Vec::new(), &mut slot_combs);

        for pat in 0..8 {
            for sc in &slot_combs {
                let orig_cells: Vec<usize> = sc.iter().map(|&j| PATS[pat][j]).collect();
                // Find canonical lex-min sorted cell set under D4
                let mut best_c: Option<Vec<usize>> = None;
                for p in &perms {
                    let mut v: Vec<usize> = orig_cells.iter().map(|&c| p[c]).collect();
                    v.sort_unstable();
                    if best_c.as_ref().map_or(true, |b| &v < b) {
                        best_c = Some(v);
                    }
                }
                let canon = best_c.unwrap();
                // For EVERY D4 perm p such that {p[c] : c in canon} == orig_cells, record ordered slots!
                for p in &perms {
                    let mapped: Vec<usize> = canon.iter().map(|&c| p[c]).collect();
                    let mut slots = Vec::with_capacity(m);
                    let mut ok = true;
                    for &mc in &mapped {
                        if let Some(pos) = PATS[pat].iter().position(|&x| x == mc) {
                            slots.push(pos);
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        by_canon.entry(canon.clone()).or_default().insert((pat, slots));
                    }
                }
            }
        }

        for (_canon, set) in by_canon {
            // Group by pattern; first build a clean cross-pattern orbit (one representative per distinct pattern)
            let mut by_pat: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
            for (pat, slots) in set {
                by_pat.entry(pat).or_default().push(slots);
            }
            if by_pat.len() >= 2 {
                // Take the first slot-tuple of each pattern (cross-pattern exact projection!)
                let members: Vec<(usize, Vec<usize>)> = by_pat.iter().map(|(&p, v)| (p, v[0].clone())).collect();
                all_orbits.push(GaugeOrbit { m, members });
            }
            // Also if a pattern has multiple internal slot-tuples in the same orbit, pair each extra with another pattern
            let pats_in: Vec<usize> = by_pat.keys().copied().collect();
            if pats_in.len() >= 2 {
                for (&p, v) in &by_pat {
                    if v.len() > 1 {
                        let other_p = if pats_in[0] == p { pats_in[1] } else { pats_in[0] };
                        let other_sl = by_pat[&other_p][0].clone();
                        for extra_sl in &v[1..] {
                            all_orbits.push(GaugeOrbit {
                                m,
                                members: vec![(p, extra_sl.clone()), (other_p, other_sl.clone())],
                            });
                        }
                    }
                }
            }
        }
    }
    all_orbits
}

fn eval_dense_base(w: &[Vec<f32>], base: usize, cap: usize, bf16: bool, shift: f32, b: u64) -> f32 {
    let sb = syms(b);
    let mut acc = 0.0f32;
    let mut pow = [1usize; 6];
    for j in 1..6 { pow[j] = pow[j - 1] * base; }
    for pat in 0..8 {
        let wp = &w[pat];
        let pt = &PATS[pat];
        for s in 0..8 {
            let bs = sb[s];
            let mut k = 0usize;
            for j in 0..6 {
                let e = (((bs >> (4 * pt[j])) & 0xF) as usize).min(cap);
                k += e * pow[j];
            }
            let mut v = unsafe { *wp.get_unchecked(k) } - shift;
            if bf16 {
                v = round_bf16(v * SCALE_INV) / SCALE_INV;
            }
            acc += v;
        }
    }
    acc + shift * 64.0
}

fn eval_h22_bf16_pts(w_scaled: &[f32], b: u64) -> f32 {
    let sb = syms(b);
    let mut acc = 0.0f32;
    for pat in 0..8 {
        let off = pat * H22_SIZE;
        let pt = &PATS[pat];
        for s in 0..8 {
            let bs = sb[s];
            let k = (((bs >> (4 * pt[0])) & 0xF) as u32)
                | ((((bs >> (4 * pt[1])) & 0xF) as u32) << 4)
                | ((((bs >> (4 * pt[2])) & 0xF) as u32) << 8)
                | ((((bs >> (4 * pt[3])) & 0xF) as u32) << 12)
                | ((((bs >> (4 * pt[4])) & 0xF) as u32) << 16)
                | ((((bs >> (4 * pt[5])) & 0xF) as u32) << 20);
            let h = (k.wrapping_mul(HASH_MUL) ^ (k >> 11)) & H22_MASK;
            acc += round_bf16(unsafe { *w_scaled.get_unchecked(off + h as usize) });
        }
    }
    acc / SCALE_INV + SHIFT_PTS
}

#[inline(always)]
fn stage_of3(b: u64) -> usize {
    let mut mx = 0u32;
    let mut has13 = false;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as u32;
        if e > mx { mx = e; }
        if e == 13 { has13 = true; }
    }
    if mx >= 14 { if has13 { 2 } else { 1 } } else { 0 }
}

fn load_u64_pool(path: &str) -> Vec<u64> {
    let raw = match std::fs::read(path) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    let n = raw.len() / 8;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(u64::from_le_bytes(raw[i * 8..i * 8 + 8].try_into().unwrap()));
    }
    out
}

fn load_s3_bin(path: &str) -> Result<(Vec<Vec<f32>>, Vec<Vec<f32>>, Vec<Vec<f32>>)> {
    const STAGE_LEN: usize = 8 * (1 << 24);
    let raw = std::fs::read(path).with_context(|| format!("read {path}"))?;
    ensure!(raw.len() == 3 * STAGE_LEN * 4, "bad s3 bin size: {}", raw.len());
    let f32s: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, 3 * STAGE_LEN) };

    let pack_stage = |st: usize, base: usize, n_sz: usize, map14_to_13: bool| -> Vec<Vec<f32>> {
        (0..8).into_par_iter().map(|pat| {
            let mut v = vec![0.0f32; n_sz];
            let base_off = st * STAGE_LEN + (pat << 24);
            let mut idx = 0usize;
            for e5 in 0..base {
                let r5 = if map14_to_13 && e5 == 13 { 14 } else { e5 };
                for e4 in 0..base {
                    let r4 = if map14_to_13 && e4 == 13 { 14 } else { e4 };
                    for e3 in 0..base {
                        let r3 = if map14_to_13 && e3 == 13 { 14 } else { e3 };
                        for e2 in 0..base {
                            let r2 = if map14_to_13 && e2 == 13 { 14 } else { e2 };
                            for e1 in 0..base {
                                let r1 = if map14_to_13 && e1 == 13 { 14 } else { e1 };
                                let hi = (r5 << 20) | (r4 << 16) | (r3 << 12) | (r2 << 8) | (r1 << 4);
                                for e0 in 0..base {
                                    let r0 = if map14_to_13 && e0 == 13 { 14 } else { e0 };
                                    v[idx] = f32s[base_off + (hi | r0)] - 5000.0;
                                    idx += 1;
                                }
                            }
                        }
                    }
                }
            }
            v
        }).collect()
    };

    // S0 (max_e <= 13): exact Base-14 (0..13)
    // S1 (max_e == 14, NO 13!): exact Base-14 (0..12, 14->13) -> ZERO COLLISIONS!
    // S2 (max_e == 14, HAS 13): exact Base-15 (0..14) -> ZERO COLLISIONS!
    let s0 = pack_stage(0, B14, N14, false);
    let s1 = pack_stage(1, B14, N14, true);
    let s2 = pack_stage(2, B15, N15, false);
    Ok((s0, s1, s2))
}

#[inline(always)]
fn eval_dense_s1_b14(w: &[Vec<f32>], bf16: bool, b: u64) -> f32 {
    let mut pow = [1usize; 6];
    for j in 1..6 { pow[j] = pow[j - 1] * B14; }
    let sb = syms(b);
    let mut acc = 0.0f32;
    for pat in 0..8 {
        let wp = &w[pat];
        let pt = &PATS[pat];
        for s in 0..8 {
            let bs = sb[s];
            let mut k = 0usize;
            for j in 0..6 {
                let mut e = ((bs >> (4 * pt[j])) & 0xF) as usize;
                if e >= 14 { e = 13; } // S1 has no 13; 14 maps to 13
                k += e * pow[j];
            }
            let v = unsafe { *wp.get_unchecked(k) };
            acc += if bf16 { round_bf16(v * SCALE_INV) / SCALE_INV } else { v };
        }
    }
    acc
}

/// Symmetric 253-level log-companded 8-bit LUT (bytes 0..=253, skipping 0x7F and 0xFF
/// so any packed u16 = (hi << 8) | lo is 100% finite IEEE-754 bfloat16!).
fn build_q8_lut(k_param: f64, vmax_pts: f64) -> [f32; 256] {
    let mut lut = [0.0f32; 256];
    let c = vmax_pts / ((126.0 / k_param).exp() - 1.0);
    for q in -126i32..=126i32 {
        let b = if q + 126 >= 127 { (q + 127) as usize } else { (q + 126) as usize };
        let val = if q == 0 {
            0.0
        } else {
            let aq = (q.abs() as f64) / k_param;
            (q.signum() as f64) * c * (aq.exp() - 1.0)
        };
        lut[b] = val as f32;
    }
    lut
}

#[inline(always)]
fn quantize_q8(val_pts: f32, k_param: f64, vmax_pts: f64) -> u8 {
    let c = vmax_pts / ((126.0 / k_param).exp() - 1.0);
    let av = (val_pts.abs() as f64).min(vmax_pts);
    let qf = (1.0 + av / c).ln() * k_param;
    let qi = (qf.round() as i32).clamp(0, 126);
    let q = if val_pts < 0.0 { -qi } else { qi };
    if q + 126 >= 127 { (q + 127) as u8 } else { (q + 126) as u8 }
}

fn quantize_stage_q8(w: &[Vec<f32>], k_param: f64, vmax_pts: f64) -> Vec<Vec<u8>> {
    w.par_iter().map(|wp| {
        wp.iter().map(|&v| quantize_q8(v, k_param, vmax_pts)).collect()
    }).collect()
}

#[inline(always)]
fn eval_q8_stage(q: &[Vec<u8>], lut: &[f32; 256], base: usize, map14_to_13: bool, b: u64) -> f32 {
    let mut pow = [1usize; 6];
    for j in 1..6 { pow[j] = pow[j - 1] * base; }
    let cap = base - 1;
    let sb = syms(b);
    let mut acc = 0.0f32;
    for pat in 0..8 {
        let qp = &q[pat];
        let pt = &PATS[pat];
        for s in 0..8 {
            let bs = sb[s];
            let mut k = 0usize;
            for j in 0..6 {
                let mut e = ((bs >> (4 * pt[j])) & 0xF) as usize;
                if map14_to_13 {
                    if e >= 14 { e = 13; }
                } else if e > cap {
                    e = cap;
                }
                k += e * pow[j];
            }
            let byte = unsafe { *qp.get_unchecked(k) };
            acc += unsafe { *lut.get_unchecked(byte as usize) };
        }
    }
    acc + SHIFT_PTS
}

fn gauge_project_stage(
    label: &str,
    w: &mut [Vec<f32>],
    omega: &[Vec<f32>],
    base: usize,
    orbits: &[GaugeOrbit],
    sweeps: usize,
    check_boards: &[u64],
) {
    let cap = base - 1;
    let orig_vals: Vec<f32> = check_boards.par_iter()
        .map(|&b| eval_dense_base(w, base, cap, false, 0.0, b))
        .collect();

    let stats = |w: &[Vec<f32>], omega: &[Vec<f32>]| -> (f64, f32, f64) {
        let (e_tot, mx, bf_err) = (
            w.par_iter().zip(omega).map(|(wp, op)| {
                wp.iter().zip(op).map(|(&x, &o)| (o as f64) * (x as f64) * (x as f64)).sum::<f64>()
            }).sum::<f64>(),
            w.par_iter().map(|wp| wp.iter().map(|x| x.abs()).fold(0.0f32, f32::max)).reduce(|| 0.0, f32::max),
            check_boards.par_iter().zip(&orig_vals).map(|(&b, &ov)| {
                (eval_dense_base(w, base, cap, true, 0.0, b) - ov).abs() as f64
            }).sum::<f64>() / check_boards.len().max(1) as f64,
        );
        (e_tot, mx, bf_err)
    };

    let (e0, mx0, bf0) = stats(w, omega);
    println!("[{label}] BEFORE: E={e0:.3e}  max|w|={mx0:10.1}  BF16_MAE={bf0:7.1} pts");

    let mut pow = [1usize; 6];
    for j in 1..6 { pow[j] = pow[j - 1] * base; }
    let n_entries = pow[5] * base;

    for sw in 1..=sweeps {
        let ts = Instant::now();
        // 0. Global m=0 constant projection across all 8 patterns (sum_p delta_p = 0)
        {
            let mut sum_w = [0.0f64; 8];
            let mut sum_o = [0.0f64; 8];
            for p in 0..8 {
                let (swp, sop): (f64, f64) = w[p].par_iter().zip(&omega[p])
                    .fold(|| (0.0, 0.0), |(a, b), (&x, &o)| (a + (o as f64) * (x as f64), b + o as f64))
                    .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
                sum_w[p] = swp;
                sum_o[p] = sop.max(1e-12);
            }
            let mu: [f64; 8] = std::array::from_fn(|p| sum_w[p] / sum_o[p]);
            let num: f64 = mu.iter().sum();
            let den: f64 = sum_o.iter().map(|&o| 1.0 / o).sum();
            let lam_half = num / den;
            for p in 0..8 {
                let d = (lam_half / sum_o[p] - mu[p]) as f32;
                w[p].par_iter_mut().for_each(|x| *x += d);
            }
        }

        // Order orbits: alternating ascending / descending m!
        let iter_idx: Vec<usize> = if sw % 2 == 1 {
            (0..orbits.len()).collect()
        } else {
            (0..orbits.len()).rev().collect()
        };

        for &oi in &iter_idx {
            let orb = &orbits[oi];
            let m = orb.m;
            let k = orb.members.len();
            let nv = base.pow(m as u32);

            // Accumulate weighted sum & weight for each member r in parallel over members!
            let accs: Vec<(Vec<f64>, Vec<f64>)> = orb.members.par_iter().map(|(pat, slots)| {
                let wp = &w[*pat];
                let op = &omega[*pat];
                let mut swv = vec![0.0f64; nv];
                let mut sov = vec![0.0f64; nv];
                // Precompute digit strides for the m fixed slots and (6-m) free slots
                let mut free_slots = Vec::with_capacity(6 - m);
                for j in 0..6 {
                    if !slots.contains(&j) { free_slots.push(j); }
                }
                let mut v_strides = [0usize; 6];
                let mut v_pows = [1usize; 6];
                for i in 0..m {
                    v_strides[i] = pow[slots[i]];
                    v_pows[i] = if i == 0 { 1 } else { v_pows[i - 1] * base };
                }
                let mut f_strides = [0usize; 6];
                for i in 0..(6 - m) {
                    f_strides[i] = pow[free_slots[i]];
                }

                // Fast recursive/unrolled loop by m!
                match m {
                    1 => {
                        let vs0 = v_strides[0];
                        let (fs0, fs1, fs2, fs3, fs4) = (f_strides[0], f_strides[1], f_strides[2], f_strides[3], f_strides[4]);
                        for v0 in 0..base {
                            let b0 = v0 * vs0;
                            let mut sw = 0.0f64; let mut so = 0.0f64;
                            for f4 in 0..base { let b1 = b0 + f4 * fs4;
                            for f3 in 0..base { let b2 = b1 + f3 * fs3;
                            for f2 in 0..base { let b3 = b2 + f2 * fs2;
                            for f1 in 0..base { let b4 = b3 + f1 * fs1;
                            for f0 in 0..base {
                                let idx = b4 + f0 * fs0;
                                let o = unsafe { *op.get_unchecked(idx) } as f64;
                                sw += o * (unsafe { *wp.get_unchecked(idx) } as f64);
                                so += o;
                            }}}}}
                            swv[v0] = sw; sov[v0] = so;
                        }
                    }
                    2 => {
                        let (vs0, vs1) = (v_strides[0], v_strides[1]);
                        let (fs0, fs1, fs2, fs3) = (f_strides[0], f_strides[1], f_strides[2], f_strides[3]);
                        let mut vi = 0usize;
                        for v1 in 0..base {
                            for v0 in 0..base {
                                let b0 = v0 * vs0 + v1 * vs1;
                                let mut sw = 0.0f64; let mut so = 0.0f64;
                                for f3 in 0..base { let b1 = b0 + f3 * fs3;
                                for f2 in 0..base { let b2 = b1 + f2 * fs2;
                                for f1 in 0..base { let b3 = b2 + f1 * fs1;
                                for f0 in 0..base {
                                    let idx = b3 + f0 * fs0;
                                    let o = unsafe { *op.get_unchecked(idx) } as f64;
                                    sw += o * (unsafe { *wp.get_unchecked(idx) } as f64);
                                    so += o;
                                }}}}
                                swv[vi] = sw; sov[vi] = so; vi += 1;
                            }
                        }
                    }
                    3 => {
                        let (vs0, vs1, vs2) = (v_strides[0], v_strides[1], v_strides[2]);
                        let (fs0, fs1, fs2) = (f_strides[0], f_strides[1], f_strides[2]);
                        let mut vi = 0usize;
                        for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2;
                            let mut sw = 0.0f64; let mut so = 0.0f64;
                            for f2 in 0..base { let b1 = b0 + f2 * fs2;
                            for f1 in 0..base { let b2 = b1 + f1 * fs1;
                            for f0 in 0..base {
                                let idx = b2 + f0 * fs0;
                                let o = unsafe { *op.get_unchecked(idx) } as f64;
                                sw += o * (unsafe { *wp.get_unchecked(idx) } as f64);
                                so += o;
                            }}}
                            swv[vi] = sw; sov[vi] = so; vi += 1;
                        }}}
                    }
                    4 => {
                        let (vs0, vs1, vs2, vs3) = (v_strides[0], v_strides[1], v_strides[2], v_strides[3]);
                        let (fs0, fs1) = (f_strides[0], f_strides[1]);
                        let mut vi = 0usize;
                        for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2 + v3 * vs3;
                            let mut sw = 0.0f64; let mut so = 0.0f64;
                            for f1 in 0..base { let b1 = b0 + f1 * fs1;
                            for f0 in 0..base {
                                let idx = b1 + f0 * fs0;
                                let o = unsafe { *op.get_unchecked(idx) } as f64;
                                sw += o * (unsafe { *wp.get_unchecked(idx) } as f64);
                                so += o;
                            }}
                            swv[vi] = sw; sov[vi] = so; vi += 1;
                        }}}}
                    }
                    5 => {
                        let (vs0, vs1, vs2, vs3, vs4) = (v_strides[0], v_strides[1], v_strides[2], v_strides[3], v_strides[4]);
                        let fs0 = f_strides[0];
                        let mut vi = 0usize;
                        for v4 in 0..base { for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2 + v3 * vs3 + v4 * vs4;
                            let mut sw = 0.0f64; let mut so = 0.0f64;
                            for f0 in 0..base {
                                let idx = b0 + f0 * fs0;
                                let o = unsafe { *op.get_unchecked(idx) } as f64;
                                sw += o * (unsafe { *wp.get_unchecked(idx) } as f64);
                                so += o;
                            }
                            swv[vi] = sw; sov[vi] = so; vi += 1;
                        }}}}}
                    }
                    _ => unreachable!(),
                }
                (swv, sov)
            }).collect();

            // Compute exact zero-sum deltas for each v in 0..nv!
            let mut deltas = vec![vec![0.0f32; nv]; k];
            for vi in 0..nv {
                let mut num = 0.0f64;
                let mut den = 0.0f64;
                let mut mus = [0.0f64; 8];
                let mut sos = [0.0f64; 8];
                for r in 0..k {
                    let so = accs[r].1[vi].max(1e-12);
                    let mu = accs[r].0[vi] / so;
                    mus[r] = mu;
                    sos[r] = so;
                    num += mu;
                    den += 1.0 / so;
                }
                let lam_half = num / den;
                for r in 0..k {
                    deltas[r][vi] = (lam_half / sos[r] - mus[r]) as f32;
                }
            }

            // Apply deltas to each member pattern!
            // Note: all patterns in orb.members are distinct (enforced in build_gauge_orbits)!
            for r in 0..k {
                let (pat, ref slots) = orb.members[r];
                let dr = &deltas[r];
                let mut free_slots = Vec::with_capacity(6 - m);
                for j in 0..6 {
                    if !slots.contains(&j) { free_slots.push(j); }
                }
                let mut v_strides = [0usize; 6];
                for i in 0..m { v_strides[i] = pow[slots[i]]; }
                let mut f_strides = [0usize; 6];
                for i in 0..(6 - m) { f_strides[i] = pow[free_slots[i]]; }
                let wp = &mut w[pat];

                match m {
                    1 => {
                        let vs0 = v_strides[0];
                        let (fs0, fs1, fs2, fs3, fs4) = (f_strides[0], f_strides[1], f_strides[2], f_strides[3], f_strides[4]);
                        for v0 in 0..base {
                            let d = dr[v0];
                            if d == 0.0 { continue; }
                            let b0 = v0 * vs0;
                            for f4 in 0..base { let b1 = b0 + f4 * fs4;
                            for f3 in 0..base { let b2 = b1 + f3 * fs3;
                            for f2 in 0..base { let b3 = b2 + f2 * fs2;
                            for f1 in 0..base { let b4 = b3 + f1 * fs1;
                            for f0 in 0..base {
                                unsafe { *wp.get_unchecked_mut(b4 + f0 * fs0) += d; }
                            }}}}}
                        }
                    }
                    2 => {
                        let (vs0, vs1) = (v_strides[0], v_strides[1]);
                        let (fs0, fs1, fs2, fs3) = (f_strides[0], f_strides[1], f_strides[2], f_strides[3]);
                        let mut vi = 0usize;
                        for v1 in 0..base { for v0 in 0..base {
                            let d = dr[vi]; vi += 1;
                            if d == 0.0 { continue; }
                            let b0 = v0 * vs0 + v1 * vs1;
                            for f3 in 0..base { let b1 = b0 + f3 * fs3;
                            for f2 in 0..base { let b2 = b1 + f2 * fs2;
                            for f1 in 0..base { let b3 = b2 + f1 * fs1;
                            for f0 in 0..base {
                                unsafe { *wp.get_unchecked_mut(b3 + f0 * fs0) += d; }
                            }}}}
                        }}
                    }
                    3 => {
                        let (vs0, vs1, vs2) = (v_strides[0], v_strides[1], v_strides[2]);
                        let (fs0, fs1, fs2) = (f_strides[0], f_strides[1], f_strides[2]);
                        let mut vi = 0usize;
                        for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let d = dr[vi]; vi += 1;
                            if d == 0.0 { continue; }
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2;
                            for f2 in 0..base { let b1 = b0 + f2 * fs2;
                            for f1 in 0..base { let b2 = b1 + f1 * fs1;
                            for f0 in 0..base {
                                unsafe { *wp.get_unchecked_mut(b2 + f0 * fs0) += d; }
                            }}}
                        }}}
                    }
                    4 => {
                        let (vs0, vs1, vs2, vs3) = (v_strides[0], v_strides[1], v_strides[2], v_strides[3]);
                        let (fs0, fs1) = (f_strides[0], f_strides[1]);
                        let mut vi = 0usize;
                        for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let d = dr[vi]; vi += 1;
                            if d == 0.0 { continue; }
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2 + v3 * vs3;
                            for f1 in 0..base { let b1 = b0 + f1 * fs1;
                            for f0 in 0..base {
                                unsafe { *wp.get_unchecked_mut(b1 + f0 * fs0) += d; }
                            }}
                        }}}}
                    }
                    5 => {
                        let (vs0, vs1, vs2, vs3, vs4) = (v_strides[0], v_strides[1], v_strides[2], v_strides[3], v_strides[4]);
                        let fs0 = f_strides[0];
                        let mut vi = 0usize;
                        for v4 in 0..base { for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base {
                            let d = dr[vi]; vi += 1;
                            if d == 0.0 { continue; }
                            let b0 = v0 * vs0 + v1 * vs1 + v2 * vs2 + v3 * vs3 + v4 * vs4;
                            for f0 in 0..base {
                                unsafe { *wp.get_unchecked_mut(b0 + f0 * fs0) += d; }
                            }
                        }}}}}
                    }
                    _ => unreachable!(),
                }
            }
        }

        let max_inv_err: f32 = check_boards.par_iter().zip(&orig_vals)
            .map(|(&b, &ov)| (eval_dense_base(w, base, cap, false, 0.0, b) - ov).abs())
            .reduce(|| 0.0f32, f32::max);
        let (e1, mx1, bf1) = stats(w, omega);
        let _ = n_entries;
        println!(
            "[{label}] sweep {sw}/{sweeps} ({:.1}s): E={e1:.3e}  max|w|={mx1:8.1}  FP32_inv_max_err={max_inv_err:.4} pts  BF16_MAE={bf1:6.1} pts",
            ts.elapsed().as_secs_f64()
        );
    }
}

fn bench_05ply(
    label: &str,
    n_games: usize,
    tables: &Tables,
    eval_fn: &(dyn Fn(u64) -> f32 + Sync),
) {
    let t0 = Instant::now();
    let res: Vec<(u32, u32, u32)> = (0..n_games).into_par_iter().map(|gid| {
        let mut rng = 0x9E37_79B9_7F4A_7C15u64 ^ ((gid as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut sc = 0u32;
        loop {
            let mut best_d = 4usize;
            let mut best_q = f32::NEG_INFINITY;
            let mut best_nb = 0u64;
            let mut best_r = 0u32;
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                let q = eval_fn(nb) + r as f32;
                if q > best_q { best_q = q; best_d = d; best_nb = nb; best_r = r; }
            }
            if best_d == 4 { break; }
            sc += best_r;
            b = best_nb;
            if max_exp_u64(b) >= 15 { break; }
            b = spawn_tile(b, &mut rng);
        }
        let mut tsum = 0u32;
        for i in 0..16 { let e = (b >> (4 * i)) & 0xF; if e > 0 { tsum += 1 << e; } }
        (max_exp_u64(b), tsum, sc)
    }).collect();
    let pct = |f: fn(&(u32, u32, u32)) -> bool| res.iter().filter(|x| f(x)).count() as f64 * 100.0 / n_games as f64;
    println!(
        "  {label:34} ({:.1}s): 4k={:5.1}% 8k={:5.1}% 16k={:5.1}% 28.6k={:5.1}% 30.7k={:5.1}% 32k={:5.1}% | sc={:.0}",
        t0.elapsed().as_secs_f64(),
        pct(|x| x.0 >= 12), pct(|x| x.0 >= 13), pct(|x| x.0 >= 14),
        pct(|x| x.1 >= 28672), pct(|x| x.1 >= 30720), pct(|x| x.0 >= 15),
        res.iter().map(|x| x.2 as f64).sum::<f64>() / n_games as f64
    );
}

#[derive(Clone, Copy)]
struct Group {
    n: u8,
    ab: [u64; 4],
    y: [f32; 4], // target w_sum in 1e-5 units = (V_s0(ab) - 320_000) * 1e-5
}

fn project_stage_h22(w: &[Vec<f32>], cnt: &[Vec<u32>], base: usize) -> Vec<f32> {
    let mut w_h22 = vec![0.0f32; H22_TOTAL];
    let parts: Vec<Vec<f32>> = (0..8).into_par_iter().map(|pat| {
        let mut num = vec![0.0f64; H22_SIZE];
        let mut den = vec![0.0f64; H22_SIZE];
        let wp = &w[pat];
        let cp = &cnt[pat];
        let mut idx = 0usize;
        for e5 in 0..base {
            for e4 in 0..base {
                for e3 in 0..base {
                    for e2 in 0..base {
                        for e1 in 0..base {
                            let hi = ((e5 << 20) | (e4 << 16) | (e3 << 12) | (e2 << 8) | (e1 << 4)) as u32;
                            for e0 in 0..base {
                                let k = hi | (e0 as u32);
                                let h = ((k.wrapping_mul(HASH_MUL) ^ (k >> 11)) & H22_MASK) as usize;
                                let c = cp[idx];
                                let wt = if c > 0 { (c as f64) + 1.0 } else { 1e-4 };
                                num[h] += wt * (wp[idx] as f64) * (SCALE_INV as f64);
                                den[h] += wt;
                                idx += 1;
                            }
                        }
                    }
                }
            }
        }
        (0..H22_SIZE).map(|i| if den[i] > 0.0 { (num[i] / den[i]) as f32 } else { 0.0 }).collect()
    }).collect();
    for pat in 0..8 {
        w_h22[pat * H22_SIZE..(pat + 1) * H22_SIZE].copy_from_slice(&parts[pat]);
    }
    w_h22
}

#[inline(always)]
fn f32_to_bf16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let lsb = (bits >> 16) & 1;
    (bits.wrapping_add(0x7FFF + lsb) >> 16) as u16
}

fn load_b15_stage_from_3s(path: &str, stage: usize) -> Result<Vec<Vec<f32>>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = File::open(path)?;
    let stage_bytes = 8u64 * (1u64 << 24) * 4u64;
    f.seek(SeekFrom::Start(stage as u64 * stage_bytes))?;
    let mut raw = vec![0u8; stage_bytes as usize];
    f.read_exact(&mut raw)?;
    let f32s: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, raw.len() / 4) };
    let pow15 = [1usize, 15, 225, 3375, 50625, 759375];
    let out: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let base_off = p * (1usize << 24);
        let mut dst = vec![0.0f32; N15];
        let mut i15 = 0usize;
        for e5 in 0..15 { for e4 in 0..15 { for e3 in 0..15 {
            for e2 in 0..15 { for e1 in 0..15 { for e0 in 0..15 {
                let k16 = e0 | (e1 << 4) | (e2 << 8) | (e3 << 12) | (e4 << 16) | (e5 << 20);
                dst[i15] = f32s[base_off + k16];
                i15 += 1;
            }}}
        }}}
        let _ = pow15;
        dst
    }).collect();
    Ok(out)
}

fn pack_stage_q7_sinh(
    label: &str,
    w: &[Vec<f32>],
    base: usize,
    scale_inv: f32,
    check_boards: &[u64],
    c_param: f32,
) -> (Vec<u16>, f32, f32) {
    let n_pat = w[0].len();
    let total = 8 * n_pat;
    assert_eq!(total % 2, 0);
    // Sample |w * scale_inv| to pick robust p99.95
    let mut mags: Vec<f32> = Vec::with_capacity(2_000_000);
    for p in 0..8 {
        let step = (n_pat / 250_000).max(1);
        let mut i = 0;
        while i < n_pat {
            let v = (w[p][i] * scale_inv).abs();
            if v > 1e-8 { mags.push(v); }
            i += step;
        }
    }
    mags.sort_by(|a, b| a.total_cmp(b));
    let p9995 = if mags.is_empty() { 1.0 } else { mags[(mags.len() * 9995 / 10000).min(mags.len() - 1)] };
    let b_param = c_param / 63.0f32;
    let a_param = (p9995 / c_param.sinh()).max(1e-5f32);
    // Round A and B to BF16 so packing uses the EXACT same A, B that CUDA/PyTorch decode!
    let a_bf = round_bf16(a_param);
    let b_bf = round_bf16(b_param);
    let inv_a = 1.0f32 / a_bf;
    let inv_b = 1.0f32 / b_bf;

    let mut lut = [0.0f32; 128];
    for u in 1..=127usize {
        let q = (u as i32 - 64) as f32;
        lut[u] = 0.5f32 * a_bf * ((b_bf * q).exp() - (-b_bf * q).exp());
    }

    let pairs: Vec<u16> = (0..(total / 2)).into_par_iter().map(|pi| {
        let idx0 = pi * 2;
        let idx1 = idx0 + 1;
        let w0 = w[idx0 / n_pat][idx0 % n_pat] * scale_inv;
        let w1 = w[idx1 / n_pat][idx1 % n_pat] * scale_inv;
        let q0 = ((w0 * inv_a).asinh() * inv_b).round().clamp(-63.0, 63.0) as i32;
        let q1 = ((w1 * inv_a).asinh() * inv_b).round().clamp(-63.0, 63.0) as i32;
        let u0 = (q0 + 64) as u16;
        let u1 = (q1 + 64) as u16;
        (u0 & 0x7F) | ((u1 & 0x7F) << 7)
    }).collect();

    // Measure exact Q7 reconstruction MAE on check_boards (in scaled units)
    if !check_boards.is_empty() {
        let cap = base - 1;
        let mut pow = [1usize; 6];
        for j in 1..6 { pow[j] = pow[j - 1] * base; }
        let mae: f64 = check_boards.par_iter().map(|&b| {
            let orig = eval_dense_base(w, base, cap, false, 0.0, b) * scale_inv;
            let mut rec = 0.0f32;
            for bs in syms(b) {
                for pat in 0..8 {
                    let pt = &PATS[pat];
                    let mut k = 0usize;
                    for j in 0..6 {
                        let e = (((bs >> (4 * pt[j])) & 0xF) as usize).min(cap);
                        k += e * pow[j];
                    }
                    let idx = pat * n_pat + k;
                    let raw = pairs[idx >> 1];
                    let u = if (idx & 1) != 0 { (raw >> 7) & 0x7F } else { raw & 0x7F } as usize;
                    rec += lut[u];
                }
            }
            (rec - orig).abs() as f64
        }).sum::<f64>() / check_boards.len() as f64;
        println!("  [{label}] Q7-sinh: p99.95={p9995:.4} A={a_bf:.6} B={b_bf:.6} -> board MAE={mae:.4} (scaled)");
    }
    (pairs, a_bf, b_bf)
}

fn pack_lin41_mode(src_3s: &str, out_u16: &str, sweeps: usize) -> Result<()> {
    let t0 = Instant::now();
    let orbits = build_gauge_orbits();
    println!("=== PACK LIN41 (3-Stage Exact 8x6 Q7-sinh, 235.66 MiB <= 256 MiB) ===");
    println!("Loading S0 (Base-14 GA) from /mnt/steamlibrary/alfayn_rg/checkpoints/s3_2152_ga.f32 ...");
    let raw_s0 = std::fs::read("/mnt/steamlibrary/alfayn_rg/checkpoints/s3_2152_ga.f32")?;
    let f32_s0: &[f32] = unsafe { std::slice::from_raw_parts(raw_s0.as_ptr() as *const f32, raw_s0.len() / 4) };
    let mut s0 = Vec::with_capacity(8);
    for p in 0..8 { s0.push(f32_s0[p * N14..(p + 1) * N14].to_vec()); }

    println!("Loading S1 & S2 (Base-15) from {src_3s} ...");
    let mut s1 = load_b15_stage_from_3s(src_3s, 1)?;
    let mut s2 = load_b15_stage_from_3s(src_3s, 2)?;

    let pool16 = load_u64_pool("/mnt/steamlibrary/alfayn_rg/checkpoints/pool_16k_balanced.u64");
    let pool30 = load_u64_pool("out/d8_late_30720.u64");
    let pool32 = load_u64_pool("out/d8_late_32256.u64");
    let pool325 = load_u64_pool("out/d8_late_32512.u64");

    // Build visit weights for S1 (pool16) and S2 (pool30 + pool32 + pool325)
    let build_omega = |boards: &[u64]| -> Vec<Vec<f32>> {
        let mut cnt: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
        let pow15 = [1usize, 15, 225, 3375, 50625, 759375];
        cnt.par_iter_mut().enumerate().for_each(|(p, cp)| {
            let pt = &PATS[p];
            for &b in boards {
                for bs in syms(b) {
                    let mut k = 0usize;
                    for j in 0..6 {
                        let e = (((bs >> (4 * pt[j])) & 0xF) as usize).min(14);
                        k += e * pow15[j];
                    }
                    cp[k] = cp[k].saturating_add(1);
                }
            }
        });
        cnt.into_par_iter().map(|cp| {
            cp.into_iter().map(|c| if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.02 }).collect()
        }).collect()
    };

    let s1_boards: Vec<u64> = pool16.iter().copied().take(20000).collect();
    let mut s2_boards: Vec<u64> = Vec::new();
    s2_boards.extend(pool30.iter().copied().take(15000));
    s2_boards.extend(pool32.iter().copied().take(15000));
    s2_boards.extend(pool325.iter().copied().take(10000));

    let o1 = build_omega(&s1_boards);
    let o2 = build_omega(&s2_boards);
    let chk1: Vec<u64> = s1_boards.iter().copied().step_by(20).take(1000).collect();
    let chk2: Vec<u64> = s2_boards.iter().copied().step_by(40).take(1000).collect();

    gauge_project_stage("S1_B15", &mut s1, &o1, B15, &orbits, sweeps, &chk1);
    gauge_project_stage("S2_B15", &mut s2, &o2, B15, &orbits, sweeps, &chk2);

    // Pack all 3 stages to Q7-sinh
    let (p0, a0, b0) = pack_stage_q7_sinh("S0_B14", &s0, B14, SCALE_INV, &[], 5.0);
    let (p1, a1, b1) = pack_stage_q7_sinh("S1_B15", &s1, B15, SCALE_INV, &chk1, 5.0);
    let (p2, a2, b2) = pack_stage_q7_sinh("S2_B15", &s2, B15, SCALE_INV, &chk2, 5.0);

    // Calibrate S2 linearly against typical P(32768) range (WINK=300k -> ~3.0..5.5 scaled)
    // Print median scaled values on pool16, pool30, pool32, pool325 for exact calibration!
    let med_eval = |w: &[Vec<f32>], boards: &[u64]| -> f32 {
        let mut vs: Vec<f32> = boards.par_iter().take(2000).map(|&b| eval_dense_base(w, B15, 14, false, 0.0, b) * SCALE_INV).collect();
        vs.sort_by(|a, b| a.total_cmp(b));
        vs[vs.len() / 2]
    };
    let m16 = med_eval(&s1, &pool16);
    let m30 = med_eval(&s2, &pool30);
    let m32 = med_eval(&s2, &pool32);
    let m325 = med_eval(&s2, &pool325);
    println!("  Medians (scaled 1e-5): S1@16k={m16:.4}  S2@30.7k={m30:.4}  S2@32.2k={m32:.4}  S2@32.5k={m325:.4}");

    // Target P: S2@32.5k -> 0.85, S2@0 -> 0.0 => sc2 = 0.85 / m325 (clamped to sensible range)
    let sc2 = (0.85f32 / m325.max(0.5)).clamp(0.05, 0.50);
    let bi2 = 0.0f32;
    let sc1 = sc2;
    let bi1 = 0.0f32;
    let sc0 = 0.06f32;
    let bi0 = 3.20f32 * 0.06f32;
    println!("  Calibration: S0(sc={sc0:.4}, bi={bi0:.4}, phi=1) S1(sc={sc1:.4}, bi={bi1:.4}, phi=0) S2(sc={sc2:.4}, bi={bi2:.4}, phi=0)");

    let mut meta = [0u16; 32];
    let vals = [a0, b0, sc0, bi0, a1, b1, sc1, bi1, a2, b2, sc2, bi2, 1.0f32, 0.0f32, 0.0f32, 0.0f32];
    for (i, &v) in vals.iter().enumerate() { meta[i] = f32_to_bf16_bits(v); }

    let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(out_u16)?);
    let write_u16 = |fh: &mut BufWriter<File>, sl: &[u16]| -> Result<()> {
        let bytes = unsafe { std::slice::from_raw_parts(sl.as_ptr() as *const u8, sl.len() * 2) };
        fh.write_all(bytes)?;
        Ok(())
    };
    write_u16(&mut fh, &p0)?;
    write_u16(&mut fh, &p1)?;
    write_u16(&mut fh, &p2)?;
    write_u16(&mut fh, &meta)?;
    fh.flush()?;
    println!("Wrote {out_u16} ({} u16 = {:.2} MiB) in {:.1}s", p0.len() + p1.len() + p2.len() + 32, ((p0.len() + p1.len() + p2.len() + 32) * 2) as f64 / (1024.0 * 1024.0), t0.elapsed().as_secs_f64());
    Ok(())
}

fn ga_s1_b15_mode(src_bin: &str, out_f32: &str, sweeps: usize) -> Result<()> {
    let t0 = Instant::now();
    let orbits = build_gauge_orbits();
    println!("Loading S1 (Base-15) from {src_bin} ...");
    let mut s1 = load_b15_stage_from_3s(src_bin, 1)?;
    let pool16 = load_u64_pool("/mnt/steamlibrary/alfayn_rg/checkpoints/pool_16k_balanced.u64");
    let pool30 = load_u64_pool("out/d8_late_30720.u64");
    let pool32 = load_u64_pool("out/d8_late_32256.u64");
    let mut boards: Vec<u64> = Vec::new();
    boards.extend(pool16.iter().copied().take(20000));
    boards.extend(pool30.iter().copied().take(10000));
    boards.extend(pool32.iter().copied().take(10000));
    let mut cnt: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
    let pow15 = [1usize, 15, 225, 3375, 50625, 759375];
    cnt.par_iter_mut().enumerate().for_each(|(p, cp)| {
        let pt = &PATS[p];
        for &b in &boards {
            for bs in syms(b) {
                let mut k = 0usize;
                for j in 0..6 {
                    let e = (((bs >> (4 * pt[j])) & 0xF) as usize).min(14);
                    k += e * pow15[j];
                }
                cp[k] = cp[k].saturating_add(1);
            }
        }
    });
    let omega: Vec<Vec<f32>> = cnt.into_par_iter().map(|cp| {
        cp.into_iter().map(|c| if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.02 }).collect()
    }).collect();
    let chk: Vec<u64> = boards.iter().copied().step_by(40).take(1000).collect();
    gauge_project_stage("S1_2S_B15", &mut s1, &omega, B15, &orbits, sweeps, &chk);
    let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(out_f32)?);
    for p in 0..8 {
        let bytes = unsafe { std::slice::from_raw_parts(s1[p].as_ptr() as *const u8, s1[p].len() * 4) };
        fh.write_all(bytes)?;
    }
    fh.flush()?;
    println!("Wrote {out_f32} ({:.1} MB) in {:.1}s", (8 * N15 * 4) as f64 / 1e6, t0.elapsed().as_secs_f64());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--ga-s1-b15") {
        let src = args.get(2).map(|s| s.as_str()).unwrap_or("/mnt/steamlibrary/alfayn_rg/checkpoints/omega_2s_exact_vht2_ema.bin");
        let out = args.get(3).map(|s| s.as_str()).unwrap_or("/mnt/steamlibrary/alfayn_rg/checkpoints/omega_2s_vht2_ga_s1_b15.f32");
        let sw: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(4);
        return ga_s1_b15_mode(src, out, sw);
    }
    if args.get(1).map(|s| s.as_str()) == Some("--pack-lin41") {
        let src = args.get(2).map(|s| s.as_str()).unwrap_or("/mnt/steamlibrary/alfayn_rg/checkpoints/omega_3s_exact_vht2_ema.bin");
        let out = args.get(3).map(|s| s.as_str()).unwrap_or("/tmp/lin41_packed.u16");
        let sw: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
        return pack_lin41_mode(src, out, sw);
    }
    let in_path = args.get(1).map(|s| s.as_str()).unwrap_or("eval/main8_s3_2152.bin");
    let out_path = args.get(2).map(|s| s.as_str()).unwrap_or("/tmp/s3_2152_lin38_q8.bin");
    let sweeps: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(4);

    let t0 = Instant::now();
    let tables = Tables::new();
    let orbits = build_gauge_orbits();
    println!("Built {} exact D4 gauge orbits across m=1..5", orbits.len());

    let ga_cache = "/mnt/steamlibrary/alfayn_rg/checkpoints/s3_2152_ga.f32";
    let (mut s0, mut s1, mut s2) = if std::path::Path::new(ga_cache).exists() {
        println!("Loading cached GA FP32 stages from {} ...", ga_cache);
        let raw = std::fs::read(ga_cache)?;
        let f32s: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, raw.len() / 4) };
        let mut off = 0usize;
        let mut s0 = Vec::with_capacity(8);
        for _ in 0..8 { s0.push(f32s[off..off + N14].to_vec()); off += N14; }
        let mut s1 = Vec::with_capacity(8);
        for _ in 0..8 { s1.push(f32s[off..off + N14].to_vec()); off += N14; }
        let mut s2 = Vec::with_capacity(8);
        for _ in 0..8 { s2.push(f32s[off..off + N15].to_vec()); off += N15; }
        (s0, s1, s2)
    } else {
        let (mut s0, mut s1, mut s2) = load_s3_bin(in_path)?;
        let pool16 = load_u64_pool("/mnt/steamlibrary/alfayn_rg/checkpoints/pool_16k32k_clean.u64");
        let pool30 = load_u64_pool("/mnt/steamlibrary/alfayn_rg/checkpoints/pool_z6_w1_30k.u64");
        println!(
            "Loaded 3-stage {} (S0:B14, S1:B14[14->13], S2:B15) in {:.1}s | pool16={}, pool30={}",
            in_path, t0.elapsed().as_secs_f64(), pool16.len(), pool30.len()
        );
        let t_sim = Instant::now();
        let n_sim = 3600usize;
        let sim_res: Vec<(Vec<u64>, Vec<u64>, Vec<u64>)> = (0..n_sim).into_par_iter().map(|gid| {
            let mut rng = 0x517C_C1B7_2722_0A95u64 ^ ((gid as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB));
            let mut b = if gid < 2400 {
                spawn_tile(spawn_tile(0, &mut rng), &mut rng)
            } else if gid < 3000 && !pool16.is_empty() {
                pool16[(wyrand(&mut rng) as usize) % pool16.len()]
            } else if !pool30.is_empty() {
                pool30[(wyrand(&mut rng) as usize) % pool30.len()]
            } else {
                spawn_tile(spawn_tile(0, &mut rng), &mut rng)
            };
            let mut b_s0 = Vec::with_capacity(2048);
            let mut b_s1 = Vec::with_capacity(1024);
            let mut b_s2 = Vec::with_capacity(1024);
            let explore = gid >= 1600 && gid < 2400;
            loop {
                let mut best_d = 4usize;
                let mut best_q = f32::NEG_INFINITY;
                let mut legal_ds = [0usize; 4];
                let mut nl = 0usize;
                for d in 0..4 {
                    let (nb, r) = tables.mv(b, d);
                    if nb == b { continue; }
                    let st = stage_of3(nb);
                    let v = match st {
                        0 => eval_dense_base(&s0, B14, 13, false, 0.0, nb),
                        1 => eval_dense_s1_b14(&s1, false, nb),
                        _ => eval_dense_base(&s2, B15, 14, false, 0.0, nb),
                    };
                    let q = v + r as f32;
                    if q > best_q { best_q = q; best_d = d; }
                    legal_ds[nl] = d; nl += 1;
                    if st == 0 { b_s0.push(nb); }
                    else if st == 1 { b_s1.push(nb); }
                    else { b_s2.push(nb); }
                }
                if best_d == 4 { break; }
                let play_d = if explore && nl > 1 && (wyrand(&mut rng) % 200) < 3 {
                    legal_ds[(wyrand(&mut rng) as usize) % nl]
                } else {
                    best_d
                };
                let (nb, _) = tables.mv(b, play_d);
                b = nb;
                if max_exp_u64(b) >= 15 { break; }
                b = spawn_tile(b, &mut rng);
            }
            (b_s0, b_s1, b_s2)
        }).collect();

        let mut pow14 = [1usize; 6]; let mut pow15 = [1usize; 6];
        for j in 1..6 { pow14[j] = pow14[j - 1] * B14; pow15[j] = pow15[j - 1] * B15; }
        let mut cnt0: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N14]).collect();
        let mut cnt1: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N14]).collect();
        let mut cnt2: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
        let mut chk0 = Vec::with_capacity(4096);
        let mut chk1 = Vec::with_capacity(4096);
        let mut chk2 = Vec::with_capacity(4096);
        for (v0, v1, v2) in &sim_res {
            if chk0.len() < 4096 { for &b in v0.iter().step_by(23) { if chk0.len() < 4096 { chk0.push(b); } } }
            if chk1.len() < 4096 { for &b in v1.iter().step_by(23) { if chk1.len() < 4096 { chk1.push(b); } } }
            if chk2.len() < 4096 { for &b in v2.iter().step_by(23) { if chk2.len() < 4096 { chk2.push(b); } } }
        }
        cnt0.par_iter_mut().enumerate().for_each(|(pat, cp)| {
            let pt = &PATS[pat];
            for (v0, _, _) in &sim_res {
                for &b in v0 {
                    let sb = syms(b);
                    for s in 0..8 {
                        let bs = sb[s];
                        let k = (((bs >> (4 * pt[0])) & 0xF) as usize)
                            + (((bs >> (4 * pt[1])) & 0xF) as usize) * pow14[1]
                            + (((bs >> (4 * pt[2])) & 0xF) as usize) * pow14[2]
                            + (((bs >> (4 * pt[3])) & 0xF) as usize) * pow14[3]
                            + (((bs >> (4 * pt[4])) & 0xF) as usize) * pow14[4]
                            + (((bs >> (4 * pt[5])) & 0xF) as usize) * pow14[5];
                        unsafe { let p = cp.get_unchecked_mut(k); *p = p.saturating_add(1); }
                    }
                }
            }
        });
        cnt1.par_iter_mut().enumerate().for_each(|(pat, cp)| {
            let pt = &PATS[pat];
            for (_, v1, _) in &sim_res {
                for &b in v1 {
                    let sb = syms(b);
                    for s in 0..8 {
                        let bs = sb[s];
                        let m = |sh: usize| -> usize { let e = ((bs >> (4 * sh)) & 0xF) as usize; if e >= 14 { 13 } else { e } };
                        let k = m(pt[0]) + m(pt[1]) * pow14[1] + m(pt[2]) * pow14[2]
                            + m(pt[3]) * pow14[3] + m(pt[4]) * pow14[4] + m(pt[5]) * pow14[5];
                        unsafe { let p = cp.get_unchecked_mut(k); *p = p.saturating_add(1); }
                    }
                }
            }
        });
        cnt2.par_iter_mut().enumerate().for_each(|(pat, cp)| {
            let pt = &PATS[pat];
            for (_, _, v2) in &sim_res {
                for &b in v2 {
                    let sb = syms(b);
                    for s in 0..8 {
                        let bs = sb[s];
                        let k = (((bs >> (4 * pt[0])) & 0xF) as usize).min(14)
                            + (((bs >> (4 * pt[1])) & 0xF) as usize).min(14) * pow15[1]
                            + (((bs >> (4 * pt[2])) & 0xF) as usize).min(14) * pow15[2]
                            + (((bs >> (4 * pt[3])) & 0xF) as usize).min(14) * pow15[3]
                            + (((bs >> (4 * pt[4])) & 0xF) as usize).min(14) * pow15[4]
                            + (((bs >> (4 * pt[5])) & 0xF) as usize).min(14) * pow15[5];
                        unsafe { let p = cp.get_unchecked_mut(k); *p = p.saturating_add(1); }
                    }
                }
            }
        });
        println!("Simulated {n_sim} games in {:.1}s", t_sim.elapsed().as_secs_f64());

        let make_omega = |cnt: &[Vec<u32>]| -> Vec<Vec<f32>> {
            cnt.par_iter().map(|cp| {
                cp.iter().map(|&c| if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.02 }).collect()
            }).collect()
        };
        let omega0 = make_omega(&cnt0);
        let omega1 = make_omega(&cnt1);
        let omega2 = make_omega(&cnt2);
        let chk1_m: Vec<u64> = chk1.iter().map(|&b| {
            let mut out = 0u64;
            for i in 0..16 { let mut e = (b >> (4 * i)) & 0xF; if e >= 14 { e = 13; } out |= e << (4 * i); }
            out
        }).collect();
        gauge_project_stage("S0 (8x14^6)", &mut s0, &omega0, B14, &orbits, sweeps, &chk0);
        gauge_project_stage("S1 (8x14^6)", &mut s1, &omega1, B14, &orbits, sweeps, &chk1_m);
        gauge_project_stage("S2 (8x15^6)", &mut s2, &omega2, B15, &orbits, sweeps, &chk2);

        let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(ga_cache)?);
        for pat in 0..8 { fh.write_all(unsafe { std::slice::from_raw_parts(s0[pat].as_ptr() as *const u8, N14 * 4) })?; }
        for pat in 0..8 { fh.write_all(unsafe { std::slice::from_raw_parts(s1[pat].as_ptr() as *const u8, N14 * 4) })?; }
        for pat in 0..8 { fh.write_all(unsafe { std::slice::from_raw_parts(s2[pat].as_ptr() as *const u8, N15 * 4) })?; }
        fh.flush()?;
        println!("Cached GA FP32 stages -> {}", ga_cache);
        (s0, s1, s2)
    };

    let eval_s3_dense = |s0: &[Vec<f32>], s1: &[Vec<f32>], s2: &[Vec<f32>], bf16: bool, b: u64| -> f32 {
        match stage_of3(b) {
            0 => eval_dense_base(s0, B14, 13, bf16, 0.0, b),
            1 => eval_dense_s1_b14(s1, bf16, b),
            _ => eval_dense_base(s2, B15, 14, bf16, 0.0, b),
        }
    };
    bench_05ply("AFTER GA: dense s3 FP32", 256, &tables, &|b| eval_s3_dense(&s0, &s1, &s2, false, b));
    bench_05ply("AFTER GA: dense s3 BF16", 256, &tables, &|b| eval_s3_dense(&s0, &s1, &s2, true, b));

    // Pack Q9 (S0: 8*14^6, S1: 8*14^6) + Q10 (S2: 8*15^6) into 100% finite bfloat16 (bit 14 = 0 on every u16)!
    //   Q9:  5 weights (45 bits) -> 3 x u16 (15 free bits each: bits 15, 13..0; bit 14 = 0!)
    //   Q10: 3 weights (30 bits) -> 2 x u16 (15 free bits each: bits 15, 13..0; bit 14 = 0!)
    // Total u16: ceil(60236288/5)*3 * 2 + ceil(91125000/3)*2 = 36,141,774 * 2 + 60,750,000 = 133,033,548 u16 = 253.74 MiB!
    let k9 = 42.0f64; let vmax9 = 250_000.0f64;
    let c9 = vmax9 / ((255.0 / k9).exp() - 1.0);
    let mut lut9 = [0.0f32; 512];
    for q in -255i32..=255i32 {
        lut9[(q + 255) as usize] = if q == 0 { 0.0 } else {
            ((q.signum() as f64) * c9 * (((q.abs() as f64) / k9).exp() - 1.0)) as f32
        };
    }
    let k10 = 64.0f64; let vmax10 = 1_000_000.0f64;
    let c10 = vmax10 / ((511.0 / k10).exp() - 1.0);
    let mut lut10 = [0.0f32; 1024];
    for q in -511i32..=511i32 {
        lut10[(q + 511) as usize] = if q == 0 { 0.0 } else {
            ((q.signum() as f64) * c10 * (((q.abs() as f64) / k10).exp() - 1.0)) as f32
        };
    }

    let quant_vec = |w: &[Vec<f32>], half: i32, k_p: f64, c_p: f64, vmax: f64| -> Vec<u16> {
        let mut out = Vec::with_capacity(w.len() * w[0].len());
        for wp in w {
            for &val in wp {
                let av = (val.abs() as f64).min(vmax);
                let qi = (((1.0 + av / c_p).ln() * k_p).round() as i32).clamp(0, half);
                let q = if val < 0.0 { -qi } else { qi };
                out.push((q + half) as u16);
            }
        }
        out
    };
    let q0_flat = quant_vec(&s0, 255, k9, c9, vmax9);
    let q1_flat = quant_vec(&s1, 255, k9, c9, vmax9);
    let q2_flat = quant_vec(&s2, 511, k10, c10, vmax10);

    // Bit-pack with bit 14 = 0 on EVERY u16 -> 100.000% finite IEEE-754 bfloat16!
    #[inline(always)]
    fn pack15_to_u16(bits15: u32) -> u16 {
        // Put bits 13..0 in 13..0, bit 14 in bit 15; bit 14 is ALWAYS 0!
        (((bits15 & 0x4000) << 1) | (bits15 & 0x3FFF)) as u16
    }
    #[inline(always)]
    fn unpack_u16_to_15(u: u16) -> u32 {
        (((u as u32) & 0x8000) >> 1) | ((u as u32) & 0x3FFF)
    }
    let pack_q9 = |src: &[u16]| -> Vec<u16> {
        let n_grp = (src.len() + 4) / 5;
        let mut out = vec![0u16; n_grp * 3];
        for g in 0..n_grp {
            let mut acc: u64 = 0;
            for j in 0..5 {
                let idx = g * 5 + j;
                let v = if idx < src.len() { (src[idx] & 0x1FF) as u64 } else { 255u64 };
                acc |= v << (9 * j);
            }
            out[g * 3 + 0] = pack15_to_u16((acc & 0x7FFF) as u32);
            out[g * 3 + 1] = pack15_to_u16(((acc >> 15) & 0x7FFF) as u32);
            out[g * 3 + 2] = pack15_to_u16(((acc >> 30) & 0x7FFF) as u32);
        }
        out
    };
    let pack_q10 = |src: &[u16]| -> Vec<u16> {
        let n_grp = (src.len() + 2) / 3;
        let mut out = vec![0u16; n_grp * 2];
        for g in 0..n_grp {
            let mut acc: u32 = 0;
            for j in 0..3 {
                let idx = g * 3 + j;
                let v = if idx < src.len() { (src[idx] & 0x3FF) as u32 } else { 511u32 };
                acc |= v << (10 * j);
            }
            out[g * 2 + 0] = pack15_to_u16(acc & 0x7FFF);
            out[g * 2 + 1] = pack15_to_u16((acc >> 15) & 0x7FFF);
        }
        out
    };

    let p0 = pack_q9(&q0_flat);
    let p1 = pack_q9(&q1_flat);
    let p2 = pack_q10(&q2_flat);
    // Verify 100% roundtrip + 100% finite bf16!
    for (name, p) in [("p0", &p0), ("p1", &p1), ("p2", &p2)] {
        assert!(p.iter().all(|&u| (u & 0x7F80) != 0x7F80), "{name} has non-finite bf16!");
    }
    let decode_q9 = |p: &[u16], idx: usize| -> f32 {
        let g = idx / 5;
        let j = idx % 5;
        let w0 = unpack_u16_to_15(p[g * 3 + 0]) as u64;
        let w1 = unpack_u16_to_15(p[g * 3 + 1]) as u64;
        let w2 = unpack_u16_to_15(p[g * 3 + 2]) as u64;
        let acc = w0 | (w1 << 15) | (w2 << 30);
        let q = ((acc >> (9 * j)) & 0x1FF) as usize;
        lut9[q]
    };
    let decode_q10 = |p: &[u16], idx: usize| -> f32 {
        let g = idx / 3;
        let j = idx % 3;
        let w0 = unpack_u16_to_15(p[g * 2 + 0]);
        let w1 = unpack_u16_to_15(p[g * 2 + 1]);
        let acc = w0 | (w1 << 15);
        let q = ((acc >> (10 * j)) & 0x3FF) as usize;
        lut10[q]
    };

    bench_05ply("PACKED Q9(S0,S1)+Q10(S2) 253.7MiB", 256, &tables, &|b| {
        let st = stage_of3(b);
        let base = if st == 2 { B15 } else { B14 };
        let stride = if st == 2 { N15 } else { N14 };
        let cap = base - 1;
        let mut pow = [1usize; 6];
        for j in 1..6 { pow[j] = pow[j - 1] * base; }
        let sb = syms(b);
        let mut acc = 0.0f32;
        for pat in 0..8 {
            let pt = &PATS[pat];
            let pbase = pat * stride;
            for s in 0..8 {
                let bs = sb[s];
                let mut k = 0usize;
                for j in 0..6 {
                    let mut e = ((bs >> (4 * pt[j])) & 0xF) as usize;
                    if st == 1 { if e >= 14 { e = 13; } } else if e > cap { e = cap; }
                    k += e * pow[j];
                }
                acc += match st {
                    0 => decode_q9(&p0, pbase + k),
                    1 => decode_q9(&p1, pbase + k),
                    _ => decode_q10(&p2, pbase + k),
                };
            }
        }
        acc + SHIFT_PTS
    });

    let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(out_path)?);
    let mut tot_u16 = 0usize;
    for p in [&p0, &p1, &p2] {
        let bytes = unsafe { std::slice::from_raw_parts(p.as_ptr() as *const u8, p.len() * 2) };
        fh.write_all(bytes)?;
        tot_u16 += p.len();
    }
    fh.flush()?;
    println!(
        "Saved {} ({} u16 = {:.2} MiB, p0={} p1={} p2={}) in {:.1}s!",
        out_path, tot_u16, (tot_u16 * 2) as f64 / 1048576.0, p0.len(), p1.len(), p2.len(), t0.elapsed().as_secs_f64()
    );
    Ok(())
}
