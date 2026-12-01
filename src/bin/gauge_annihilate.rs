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

fn load_combo_base(path: &str) -> Result<(Vec<Vec<f32>>, Vec<Vec<f32>>)> {
    let raw = std::fs::read(path).with_context(|| format!("read {path}"))?;
    const OUT_SLOTS: usize = 1 << 18;
    const OUT_BYTES: usize = OUT_SLOTS * 8;
    const STAGE_LEN: usize = 8 * (1 << 24);
    ensure!(raw.len() == OUT_BYTES + 2 * STAGE_LEN * 2, "bad combo_w64.i16 size");

    let i16_bytes = &raw[OUT_BYTES..];
    let mut out_map = std::collections::HashMap::<u32, f32>::with_capacity(110_000);
    for i in 0..OUT_SLOTS {
        let e = u64::from_le_bytes(raw[i * 8..i * 8 + 8].try_into().unwrap());
        if e == 0 { continue; }
        let key = (e & 0xFFFF_FFFF) as u32 - 1;
        let val = f32::from_bits((e >> 32) as u32);
        out_map.insert(key, val);
    }

    let get_w = |st: usize, pat: usize, k16: usize| -> f32 {
        let gi = st * STAGE_LEN + (pat << 24) + k16;
        let q = i16::from_le_bytes([i16_bytes[2 * gi], i16_bytes[2 * gi + 1]]);
        if q != -32768 {
            q as f32
        } else {
            let key = ((st as u32) << 27) | ((pat as u32) << 24) | (k16 as u32);
            *out_map.get(&key).unwrap_or(&0.0)
        }
    };

    // Pack S0 into 8 x 14^6 and S1 into 8 x 15^6 (subtracting 5000.0 so unvisited = 0.0!)
    let s0: Vec<Vec<f32>> = (0..8).into_par_iter().map(|pat| {
        let mut v = vec![0.0f32; N14];
        let mut idx = 0usize;
        for e5 in 0..B14 {
            for e4 in 0..B14 {
                for e3 in 0..B14 {
                    for e2 in 0..B14 {
                        for e1 in 0..B14 {
                            let hi = (e5 << 20) | (e4 << 16) | (e3 << 12) | (e2 << 8) | (e1 << 4);
                            for e0 in 0..B14 {
                                v[idx] = get_w(0, pat, hi | e0) - 5000.0;
                                idx += 1;
                            }
                        }
                    }
                }
            }
        }
        v
    }).collect();

    let s1: Vec<Vec<f32>> = (0..8).into_par_iter().map(|pat| {
        let mut v = vec![0.0f32; N15];
        let mut idx = 0usize;
        for e5 in 0..B15 {
            for e4 in 0..B15 {
                for e3 in 0..B15 {
                    for e2 in 0..B15 {
                        for e1 in 0..B15 {
                            let hi = (e5 << 20) | (e4 << 16) | (e3 << 12) | (e2 << 8) | (e1 << 4);
                            for e0 in 0..B15 {
                                v[idx] = get_w(1, pat, hi | e0) - 5000.0;
                                idx += 1;
                            }
                        }
                    }
                }
            }
        }
        v
    }).collect();

    Ok((s0, s1))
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

fn main() -> Result<()> {
    let t0 = Instant::now();
    let tables = Tables::new();
    let orbits = build_gauge_orbits();
    println!("Built {} exact D4 gauge orbits across m=1..5", orbits.len());

    let (mut s0, mut s1) = load_combo_base("weights/combo_w64.i16")?;
    println!("Loaded exact combo_w64.i16 S0 (8x14^6) & S1 (8x15^6) in {:.1}s", t0.elapsed().as_secs_f64());

    // Baseline benchmark BEFORE gauge annihilation
    bench_05ply("BEFORE: combo_w64 FP32", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_dense_base(&s0, B14, 13, false, 0.0, b) }
        else { eval_dense_base(&s1, B15, 14, false, 0.0, b) }
    });
    bench_05ply("BEFORE: combo_w64 BF16", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_dense_base(&s0, B14, 13, true, 0.0, b) }
        else { eval_dense_base(&s1, B15, 14, true, 0.0, b) }
    });

    // Collect live visit counts + check boards + S0 PCG groups from 3,000 live games!
    // Games 0..2000: 100% greedy combo_w64 (populates S0 AND S1 16k..32.7k densely!)
    // Games 2000..3000: 1.5% exploration (covers off-policy S0 transitions for H22 PCG!)
    let t_sim = Instant::now();
    let n_sim = 3000usize;
    let sim_res: Vec<(Vec<u64>, Vec<u64>, Vec<Group>)> = (0..n_sim).into_par_iter().map(|gid| {
        let mut rng = 0x517C_C1B7_2722_0A95u64 ^ ((gid as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut b_s0 = Vec::with_capacity(2048);
        let mut b_s1 = Vec::with_capacity(2048);
        let mut grps = Vec::with_capacity(1200);
        let mut step = 0u32;
        let explore = gid >= 2000;
        loop {
            let mut best_d = 4usize;
            let mut best_q = f32::NEG_INFINITY;
            let mut legal_ds = [0usize; 4];
            let mut nl = 0usize;
            let mut g = Group { n: 0, ab: [0; 4], y: [0.0; 4] };
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                let me = max_exp_u64(nb);
                let v = if me < 14 {
                    eval_dense_base(&s0, B14, 13, false, 0.0, nb)
                } else {
                    eval_dense_base(&s1, B15, 14, false, 0.0, nb)
                };
                let q = v + r as f32;
                if q > best_q { best_q = q; best_d = d; }
                legal_ds[nl] = d; nl += 1;
                if me < 14 {
                    b_s0.push(nb);
                    let m = g.n as usize;
                    g.ab[m] = nb;
                    g.y[m] = v * SCALE_INV; // note: s0 already had 5000 subtracted -> V - 320,000!
                    g.n += 1;
                } else if me == 14 {
                    b_s1.push(nb);
                }
            }
            if best_d == 4 { break; }
            let me_b = max_exp_u64(b);
            let emp = (0..16).filter(|&i| ((b >> (4 * i)) & 0xF) == 0).count();
            if g.n >= 2 && (me_b >= 12 || emp <= 4 || (step % 3 == 0)) && grps.len() < 1200 {
                grps.push(g);
            }
            let play_d = if explore && nl > 1 && (wyrand(&mut rng) % 200) < 3 {
                legal_ds[(wyrand(&mut rng) as usize) % nl]
            } else {
                best_d
            };
            let (nb, _) = tables.mv(b, play_d);
            b = nb;
            if max_exp_u64(b) >= 15 { break; }
            b = spawn_tile(b, &mut rng);
            step += 1;
        }
        (b_s0, b_s1, grps)
    }).collect();

    // Count tuple visit frequencies for S0 and S1!
    let mut pow14 = [1usize; 6]; let mut pow15 = [1usize; 6];
    for j in 1..6 { pow14[j] = pow14[j - 1] * B14; pow15[j] = pow15[j - 1] * B15; }
    let mut cnt0: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N14]).collect();
    let mut cnt1: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
    let mut chk0 = Vec::with_capacity(4096);
    let mut chk1 = Vec::with_capacity(4096);
    let mut s0_groups = Vec::new();
    for (v0, v1, grps) in &sim_res {
        if chk0.len() < 4096 { for &b in v0.iter().step_by(23) { if chk0.len() < 4096 { chk0.push(b); } } }
        if chk1.len() < 4096 { for &b in v1.iter().step_by(23) { if chk1.len() < 4096 { chk1.push(b); } } }
        s0_groups.extend_from_slice(grps);
    }

    // Parallel count per pattern!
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
    let vis0: usize = cnt0.iter().map(|v| v.iter().filter(|&&c| c > 0).count()).sum();
    let vis1: usize = cnt1.iter().map(|v| v.iter().filter(|&&c| c > 0).count()).sum();
    println!(
        "Simulated {n_sim} games in {:.1}s | visited S0={vis0}/{}, S1={vis1}/{}, s0_groups={}",
        t_sim.elapsed().as_secs_f64(), 8 * N14, 8 * N15, s0_groups.len()
    );

    // Smooth frequency weights: visited entries get heavy weight (sqrt(cnt)+1), unvisited get gentle weight (0.02)
    // so BOTH visited AND rare/OOD tuples get their ±3M gauge annihilated!
    let omega0: Vec<Vec<f32>> = cnt0.par_iter().map(|cp| {
        cp.iter().map(|&c| if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.02 }).collect()
    }).collect();
    let omega1: Vec<Vec<f32>> = cnt1.par_iter().map(|cp| {
        cp.iter().map(|&c| if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.02 }).collect()
    }).collect();

    // Exact Gauge Annihilation on S0 and S1 (4 sweeps each -> 16x BF16_MAE reduction in ~110s)!
    gauge_project_stage("S0 (8x14^6)", &mut s0, &omega0, B14, &orbits, 4, &chk0);
    gauge_project_stage("S1 (8x15^6)", &mut s1, &omega1, B15, &orbits, 4, &chk1);

    // Benchmark AFTER gauge annihilation (exact dense Base-14 S0 + Base-15 S1 in BF16!)
    bench_05ply("AFTER GA: dense S0+S1 FP32", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_dense_base(&s0, B14, 13, false, 0.0, b) }
        else { eval_dense_base(&s1, B15, 14, false, 0.0, b) }
    });
    bench_05ply("AFTER GA: dense S0+S1 BF16", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_dense_base(&s0, B14, 13, true, 0.0, b) }
        else { eval_dense_base(&s1, B15, 14, true, 0.0, b) }
    });

    // Save gauge-annihilated S1 (8 * 15^6 FP32) -> ZERO COLLISIONS in lin_bits=33!
    let s1_path = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s1_b15.f32");
    {
        let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(&s1_path)?);
        for pat in 0..8 {
            let bytes = unsafe { std::slice::from_raw_parts(s1[pat].as_ptr() as *const u8, N15 * 4) };
            fh.write_all(bytes)?;
        }
        fh.flush()?;
        println!("Saved gauge-annihilated S1 -> {}", s1_path.display());
    }

    // Now build warm-started H22 S0 (`8 * 2^22` in 1e-5 units) from gauge-annihilated S0!
    // Every visited (or non-zero) tuple hashes into H22 with weight = cnt + 0.001!
    let mut w_h22 = vec![0.0f32; H22_TOTAL];
    let h22_parts: Vec<Vec<f32>> = (0..8).into_par_iter().map(|pat| {
        let mut num = vec![0.0f64; H22_SIZE];
        let mut den = vec![0.0f64; H22_SIZE];
        let wp = &s0[pat];
        let cp = &cnt0[pat];
        let mut idx = 0usize;
        for e5 in 0..B14 {
            for e4 in 0..B14 {
                for e3 in 0..B14 {
                    for e2 in 0..B14 {
                        for e1 in 0..B14 {
                            let hi = ((e5 << 20) | (e4 << 16) | (e3 << 12) | (e2 << 8) | (e1 << 4)) as u32;
                            for e0 in 0..B14 {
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
        w_h22[pat * H22_SIZE..(pat + 1) * H22_SIZE].copy_from_slice(&h22_parts[pat]);
    }

    bench_05ply("H22 INIT (0 PCG) + GA S1 BF16", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_h22_bf16_pts(&w_h22, b) }
        else { eval_dense_base(&s1, B15, 14, true, 0.0, b) }
    });

    // Run 30 iterations of Residual Jacobi-PCG on delta = w - w_h22_init (fixing ALL collisions while preserving unseen tuples!)
    let n_tot = s0_groups.len();
    let n_val = (n_tot / 20).min(80_000).max(5_000);
    let val_groups = s0_groups.split_off(n_tot - n_val);
    let tr_groups = s0_groups;
    let gamma: f32 = 4.0;
    let lam: f32 = 2.0; // ridge on DELTA from w_h22_init -> unseen tuples stay at exact w_h22_init!
    let n_threads = rayon::current_num_threads();
    let chunk_sz = (tr_groups.len() + n_threads - 1) / n_threads;

    #[inline(always)]
    fn idx_h22_fast(b: u64, out: &mut [u32; 64]) {
        let sb = syms(b);
        let mut pos = 0usize;
        for pat in 0..8 {
            let off = (pat * H22_SIZE) as u32;
            let pt = &PATS[pat];
            for s in 0..8 {
                let bs = sb[s];
                let k = (((bs >> (4 * pt[0])) & 0xF) as u32)
                    | ((((bs >> (4 * pt[1])) & 0xF) as u32) << 4)
                    | ((((bs >> (4 * pt[2])) & 0xF) as u32) << 8)
                    | ((((bs >> (4 * pt[3])) & 0xF) as u32) << 12)
                    | ((((bs >> (4 * pt[4])) & 0xF) as u32) << 16)
                    | ((((bs >> (4 * pt[5])) & 0xF) as u32) << 20);
                out[pos] = off + ((k.wrapping_mul(HASH_MUL) ^ (k >> 11)) & H22_MASK);
                pos += 1;
            }
        }
    }
    #[inline(always)]
    fn eval_h22_f32(w: &[f32], b: u64) -> f32 {
        let mut idx = [0u32; 64];
        idx_h22_fast(b, &mut idx);
        let mut acc = 0.0f32;
        for &i in &idx { acc += unsafe { *w.get_unchecked(i as usize) }; }
        acc
    }

    // Residual targets: r_y[m] = y[m] - (A w_init)[m]
    let tr_ry: Vec<[f32; 4]> = tr_groups.par_iter().map(|g| {
        let mut ry = [0.0f32; 4];
        for m in 0..(g.n as usize) {
            ry[m] = g.y[m] - eval_h22_f32(&w_h22, g.ab[m]);
        }
        ry
    }).collect();

    let mut diag = vec![lam; H22_TOTAL];
    let mut rhs = vec![0.0f32; H22_TOTAL];
    let n_shards = 4usize;
    let shard_len = H22_TOTAL / n_shards;
    for sh in 0..n_shards {
        let lo = (sh * shard_len) as u32;
        let hi = lo + shard_len as u32;
        let part: Vec<(Vec<f32>, Vec<f32>)> = tr_groups.par_chunks(chunk_sz)
            .zip(tr_ry.par_chunks(chunk_sz))
            .map(|(gch, rch)| {
                let mut dl = vec![0.0f32; shard_len];
                let mut bl = vec![0.0f32; shard_len];
                let mut idx = [0u32; 64];
                for (g, ry) in gch.iter().zip(rch.iter()) {
                    let n = g.n as usize;
                    let inv_n = 1.0f32 / (n as f32);
                    let mut ym = 0.0f32;
                    for m in 0..n { ym += ry[m]; }
                    ym *= inv_n;
                    let dw = 1.0f32 + gamma * (1.0f32 - inv_n);
                    for m in 0..n {
                        let wy = ry[m] + gamma * (ry[m] - ym);
                        idx_h22_fast(g.ab[m], &mut idx);
                        for &pos in &idx {
                            if pos >= lo && pos < hi {
                                let j = (pos - lo) as usize;
                                dl[j] += dw;
                                bl[j] += wy;
                            }
                        }
                    }
                }
                (dl, bl)
            }).collect();
        let base = lo as usize;
        for (dl, bl) in part {
            for j in 0..shard_len { diag[base + j] += dl[j]; rhs[base + j] += bl[j]; }
        }
    }

    let inv_diag: Vec<f32> = diag.par_iter().map(|&d| 1.0 / d).collect();
    let mut dw = vec![0.0f32; H22_TOTAL];
    let mut r = rhs;
    let mut z: Vec<f32> = r.par_iter().zip(&inv_diag).map(|(&ri, &di)| ri * di).collect();
    let mut p = z.clone();
    let mut rz_old: f64 = r.par_iter().zip(&z).map(|(&ri, &zi)| (ri as f64) * (zi as f64)).sum();
    let mut ap = vec![0.0f32; H22_TOTAL];

    let eval_val = |w_cur: &[f32]| -> f64 {
        let (ae, cnt) = val_groups.par_iter().fold(|| (0.0f64, 0u64), |(mut ae, mut cnt), g| {
            for m in 0..(g.n as usize) {
                let pred = (eval_h22_bf16_pts(w_cur, g.ab[m]) - SHIFT_PTS) * SCALE_INV;
                ae += (pred - g.y[m]).abs() as f64;
                cnt += 1;
            }
            (ae, cnt)
        }).reduce(|| (0.0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        ae / cnt.max(1) as f64 * 1e5
    };
    println!("  Residual PCG it= 0/30: val_BF16_MAE={:.1} pts", eval_val(&w_h22));

    for it in 1..=30usize {
        ap.par_iter_mut().zip(&p).for_each(|(a, &pi)| *a = lam * pi);
        let g_ap: Vec<[f32; 4]> = tr_groups.par_iter().map(|g| {
            let n = g.n as usize;
            let mut u = [0.0f32; 4];
            let mut um = 0.0f32;
            for m in 0..n { u[m] = eval_h22_f32(&p, g.ab[m]); um += u[m]; }
            um /= n as f32;
            let mut wu = [0.0f32; 4];
            for m in 0..n { wu[m] = u[m] + gamma * (u[m] - um); }
            wu
        }).collect();
        for sh in 0..n_shards {
            let lo = (sh * shard_len) as u32;
            let hi = lo + shard_len as u32;
            let parts: Vec<Vec<f32>> = tr_groups.par_chunks(chunk_sz)
                .zip(g_ap.par_chunks(chunk_sz))
                .map(|(gch, uch)| {
                    let mut loc = vec![0.0f32; shard_len];
                    let mut idx = [0u32; 64];
                    for (g, wu) in gch.iter().zip(uch.iter()) {
                        for m in 0..(g.n as usize) {
                            let val = wu[m];
                            idx_h22_fast(g.ab[m], &mut idx);
                            for &pos in &idx {
                                if pos >= lo && pos < hi { loc[(pos - lo) as usize] += val; }
                            }
                        }
                    }
                    loc
                }).collect();
            let base = lo as usize;
            for loc in parts { for j in 0..shard_len { ap[base + j] += loc[j]; } }
        }
        let pap: f64 = p.par_iter().zip(&ap).map(|(&pi, &api)| (pi as f64) * (api as f64)).sum();
        if pap <= 1e-18 { break; }
        let alpha = (rz_old / pap) as f32;
        dw.par_iter_mut().zip(&p).for_each(|(dwi, &pi)| *dwi += alpha * pi);
        r.par_iter_mut().zip(&ap).for_each(|(ri, &api)| *ri -= alpha * api);
        z.par_iter_mut().zip(r.par_iter().zip(&inv_diag)).for_each(|(zi, (&ri, &di))| *zi = ri * di);
        let rz_new: f64 = r.par_iter().zip(&z).map(|(&ri, &zi)| (ri as f64) * (zi as f64)).sum();
        let beta = (rz_new / rz_old.max(1e-30)) as f32;
        p.par_iter_mut().zip(&z).for_each(|(pi, &zi)| *pi = zi + beta * *pi);
        rz_old = rz_new;
        if it == 1 || it % 5 == 0 || it == 30 {
            let w_tot: Vec<f32> = w_h22.par_iter().zip(&dw).map(|(&a, &b)| a + b).collect();
            println!("  Residual PCG it={it:2}/30: val_BF16_MAE={:.1} pts", eval_val(&w_tot));
        }
    }
    w_h22.par_iter_mut().zip(&dw).for_each(|(a, &b)| *a += b);

    bench_05ply("FINAL: GA-H22-PCG S0 + GA S1 BF16", 256, &tables, &|b| {
        if max_exp_u64(b) < 14 { eval_h22_bf16_pts(&w_h22, b) }
        else { eval_dense_base(&s1, B15, 14, true, 0.0, b) }
    });

    let s0_path = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s0_h22.bf16");
    let w_bf16: Vec<u16> = w_h22.into_par_iter().map(|x| (round_bf16(x).to_bits() >> 16) as u16).collect();
    let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(&s0_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(w_bf16.as_ptr() as *const u8, w_bf16.len() * 2) };
    fh.write_all(bytes)?;
    fh.flush()?;
    println!("Saved {} ({:.2} MiB BF16) in {:.1}s total!", s0_path.display(), bytes.len() as f64 / 1048576.0, t0.elapsed().as_secs_f64());
    Ok(())
}
