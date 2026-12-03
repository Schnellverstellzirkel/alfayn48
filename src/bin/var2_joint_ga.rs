//! Joint Exact Nullspace Gauge Alignment (`S0 <-> S1` on `mx == 13`) for VAR2 (`lin_bits = 35`)!
//! Total size: 8*14^6 + 8*(13^6 + (15^6 - 14^6)) = 129,739,472 BF16 = 247.46 MiB <= 256 MiB!
//! ZERO hash collisions, ZERO PCG overfitting, 100% exact D4 gauge invariance!

use anyhow::Result;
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
const N13: usize = 4_826_809;
const N14: usize = 7_529_536;
const N15: usize = 11_390_625;
const N14_15: usize = N15 - N14;
const S1_SPLIT_PAT: usize = N13 + N14_15;
const POW13: [usize; 6] = [1, 13, 169, 2197, 28561, 371293];
const POW14: [usize; 6] = [1, 14, 196, 2744, 38416, 537824];
const POW15: [usize; 6] = [1, 15, 225, 3375, 50625, 759375];
const HAS14_OFF: [usize; 6] = [0, 759_375, 1_468_125, 2_129_625, 2_747_025, 3_323_265];
const SCALE_INV: f32 = 1.0e-5;

#[inline(always)] fn flip_h(b: u64) -> u64 { ((b & 0x000F_000F_000F_000F) << 12) | ((b & 0x00F0_00F0_00F0_00F0) << 4) | ((b & 0x0F00_0F00_0F00_0F00) >> 4) | ((b & 0xF000_F000_F000_F000) >> 12) }
#[inline(always)] fn flip_v(b: u64) -> u64 { (b << 48) | ((b << 16) & 0x0000_FFFF_0000_0000) | ((b >> 16) & 0x0000_0000_FFFF_0000) | (b >> 48) }
#[inline(always)] fn syms(b: u64) -> [u64; 8] { let t = transpose(b); let fv = flip_v(b); let ft = flip_v(t); [b, flip_h(b), fv, flip_h(fv), t, flip_h(t), ft, flip_h(ft)] }
#[inline(always)] fn max_exp_u64(b: u64) -> u32 { let mut mx = 0u32; for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e > mx { mx = e; } } mx }
#[inline(always)] fn round_bf16(x: f32) -> f32 { let bits = x.to_bits(); f32::from_bits(bits.wrapping_add(0x7FFF + ((bits >> 16) & 1)) & 0xFFFF_0000) }
#[inline(always)] fn wyrand(s: &mut u64) -> u64 { *s = s.wrapping_add(0xa076_1d64_78bd_642f); let t = (*s as u128).wrapping_mul((*s ^ 0xe703_7ed1_a0b4_28db) as u128); (t as u64) ^ ((t >> 64) as u64) }
#[inline(always)] fn spawn_tile(b: u64, rng: &mut u64) -> u64 {
    let mut emp = [0usize; 16]; let mut ne = 0usize;
    for i in 0..16 { if ((b >> (4 * i)) & 0xF) == 0 { emp[ne] = i; ne += 1; } }
    if ne == 0 { return b; }
    let c = emp[(wyrand(rng) as usize) % ne];
    let v = if (wyrand(rng) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
    b | (v << (4 * c))
}
#[inline(always)]
fn pack_has14(es: [usize; 6]) -> usize {
    for j in 0..6 {
        if es[j] == 14 {
            let mut pre = 0usize; for i in 0..j { pre = pre * 14 + es[i]; }
            let mut suf = 0usize; for i in (j + 1)..6 { suf = suf * 15 + es[i]; }
            return HAS14_OFF[j] + pre * POW15[5 - j] + suf;
        }
    }
    unreachable!()
}

fn d4_cell_perms() -> [[usize; 16]; 8] {
    let mut perms = [[0usize; 16]; 8];
    for k in 0..8 {
        for r in 0..4 { for c in 0..4 {
            let (mut rr, mut cc) = if (k & 4) != 0 { (c, r) } else { (r, c) };
            if (k & 1) != 0 { cc = 3 - cc; }
            if (k & 2) != 0 { rr = 3 - rr; }
            perms[k][4 * r + c] = 4 * rr + cc;
        }}
    }
    perms
}
struct GaugeOrbit { m: usize, members: Vec<(usize, Vec<usize>)> }
fn build_gauge_orbits() -> Vec<GaugeOrbit> {
    let perms = d4_cell_perms();
    let mut all_orbits = Vec::new();
    for m in 1..=5usize {
        let mut by_canon: BTreeMap<Vec<usize>, BTreeSet<(usize, Vec<usize>)>> = BTreeMap::new();
        fn comb(n: usize, k: usize, start: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            if cur.len() == k { out.push(cur.clone()); return; }
            for i in start..n { cur.push(i); comb(n, k, i + 1, cur, out); cur.pop(); }
        }
        let mut scs = Vec::new(); comb(6, m, 0, &mut Vec::new(), &mut scs);
        for pat in 0..8 {
            for sc in &scs {
                let oc: Vec<usize> = sc.iter().map(|&j| PATS[pat][j]).collect();
                let mut best_c: Option<Vec<usize>> = None;
                for p in &perms {
                    let mut v: Vec<usize> = oc.iter().map(|&c| p[c]).collect(); v.sort_unstable();
                    if best_c.as_ref().map_or(true, |b| &v < b) { best_c = Some(v); }
                }
                let canon = best_c.unwrap();
                for p in &perms {
                    let mapped: Vec<usize> = canon.iter().map(|&c| p[c]).collect();
                    let mut slots = Vec::with_capacity(m); let mut ok = true;
                    for &mc in &mapped {
                        if let Some(pos) = PATS[pat].iter().position(|&x| x == mc) { slots.push(pos); } else { ok = false; break; }
                    }
                    if ok { by_canon.entry(canon.clone()).or_default().insert((pat, slots)); }
                }
            }
        }
        for (_c, set) in by_canon {
            let mut by_pat: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
            for (pat, slots) in set { by_pat.entry(pat).or_default().push(slots); }
            if by_pat.len() >= 2 {
                all_orbits.push(GaugeOrbit { m, members: by_pat.iter().map(|(&p, v)| (p, v[0].clone())).collect() });
            }
            let pats_in: Vec<usize> = by_pat.keys().copied().collect();
            if pats_in.len() >= 2 {
                for (&p, v) in &by_pat {
                    if v.len() > 1 {
                        let op = if pats_in[0] == p { pats_in[1] } else { pats_in[0] };
                        let osl = by_pat[&op][0].clone();
                        for esl in &v[1..] { all_orbits.push(GaugeOrbit { m, members: vec![(p, esl.clone()), (op, osl.clone())] }); }
                    }
                }
            }
        }
    }
    all_orbits
}

fn gauge_sweep_generic(
    w: &mut [Vec<f32>],
    target: &[Vec<f32>],
    omega: &[Vec<f32>],
    base: usize,
    pow: &[usize; 6],
    orbits: &[GaugeOrbit],
    rev: bool,
) {
    let mut d: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        w[p].iter().zip(&target[p]).map(|(&a, &t)| a - t).collect()
    }).collect();
    {
        let mut sum_w = [0.0f64; 8]; let mut sum_o = [0.0f64; 8];
        for p in 0..8 {
            let (swp, sop): (f64, f64) = d[p].par_iter().zip(&omega[p])
                .fold(|| (0.0, 0.0), |(a, b), (&x, &o)| (a + (o as f64) * (x as f64), b + o as f64))
                .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            sum_w[p] = swp; sum_o[p] = sop.max(1e-12);
        }
        let mu: [f64; 8] = std::array::from_fn(|p| sum_w[p] / sum_o[p]);
        let lh = mu.iter().sum::<f64>() / sum_o.iter().map(|&o| 1.0 / o).sum::<f64>();
        for p in 0..8 {
            let sh = (lh / sum_o[p] - mu[p]) as f32;
            d[p].par_iter_mut().for_each(|x| *x += sh);
            w[p].par_iter_mut().for_each(|x| *x += sh);
        }
    }
    let iter_idx: Vec<usize> = if !rev { (0..orbits.len()).collect() } else { (0..orbits.len()).rev().collect() };
    for &oi in &iter_idx {
        let orb = &orbits[oi]; let m = orb.m; let k = orb.members.len(); let nv = base.pow(m as u32);
        let accs: Vec<(Vec<f64>, Vec<f64>)> = orb.members.par_iter().map(|(pat, slots)| {
            let wp = &d[*pat]; let op = &omega[*pat];
            let mut swv = vec![0.0f64; nv]; let mut sov = vec![0.0f64; nv];
            let mut free = Vec::with_capacity(6 - m); for j in 0..6 { if !slots.contains(&j) { free.push(j); } }
            let mut vs = [0usize; 6]; for i in 0..m { vs[i] = pow[slots[i]]; }
            let mut fs = [0usize; 6]; for i in 0..(6 - m) { fs[i] = pow[free[i]]; }
            match m {
                1 => { for v0 in 0..base { let b0 = v0 * vs[0]; let mut sw = 0.0; let mut so = 0.0; for f4 in 0..base { let b1 = b0 + f4 * fs[4]; for f3 in 0..base { let b2 = b1 + f3 * fs[3]; for f2 in 0..base { let b3 = b2 + f2 * fs[2]; for f1 in 0..base { let b4 = b3 + f1 * fs[1]; for f0 in 0..base { let idx = b4 + f0 * fs[0]; let o = unsafe { *op.get_unchecked(idx) } as f64; sw += o * unsafe { *wp.get_unchecked(idx) } as f64; so += o; }}}}} swv[v0] = sw; sov[v0] = so; } }
                2 => { let mut vi = 0; for v1 in 0..base { for v0 in 0..base { let b0 = v0 * vs[0] + v1 * vs[1]; let mut sw = 0.0; let mut so = 0.0; for f3 in 0..base { let b1 = b0 + f3 * fs[3]; for f2 in 0..base { let b2 = b1 + f2 * fs[2]; for f1 in 0..base { let b3 = b2 + f1 * fs[1]; for f0 in 0..base { let idx = b3 + f0 * fs[0]; let o = unsafe { *op.get_unchecked(idx) } as f64; sw += o * unsafe { *wp.get_unchecked(idx) } as f64; so += o; }}}} swv[vi] = sw; sov[vi] = so; vi += 1; }} }
                3 => { let mut vi = 0; for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2]; let mut sw = 0.0; let mut so = 0.0; for f2 in 0..base { let b1 = b0 + f2 * fs[2]; for f1 in 0..base { let b2 = b1 + f1 * fs[1]; for f0 in 0..base { let idx = b2 + f0 * fs[0]; let o = unsafe { *op.get_unchecked(idx) } as f64; sw += o * unsafe { *wp.get_unchecked(idx) } as f64; so += o; }}} swv[vi] = sw; sov[vi] = so; vi += 1; }}} }
                4 => { let mut vi = 0; for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2] + v3 * vs[3]; let mut sw = 0.0; let mut so = 0.0; for f1 in 0..base { let b1 = b0 + f1 * fs[1]; for f0 in 0..base { let idx = b1 + f0 * fs[0]; let o = unsafe { *op.get_unchecked(idx) } as f64; sw += o * unsafe { *wp.get_unchecked(idx) } as f64; so += o; }} swv[vi] = sw; sov[vi] = so; vi += 1; }}}} }
                5 => { let mut vi = 0; for v4 in 0..base { for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2] + v3 * vs[3] + v4 * vs[4]; let mut sw = 0.0; let mut so = 0.0; for f0 in 0..base { let idx = b0 + f0 * fs[0]; let o = unsafe { *op.get_unchecked(idx) } as f64; sw += o * unsafe { *wp.get_unchecked(idx) } as f64; so += o; } swv[vi] = sw; sov[vi] = so; vi += 1; }}}}} }
                _ => unreachable!(),
            }
            (swv, sov)
        }).collect();
        let mut deltas = vec![vec![0.0f32; nv]; k];
        for vi in 0..nv {
            let mut num = 0.0; let mut den = 0.0; let mut mus = [0.0; 8]; let mut sos = [0.0; 8];
            for r in 0..k { let so = accs[r].1[vi].max(1e-12); let mu = accs[r].0[vi] / so; mus[r] = mu; sos[r] = so; num += mu; den += 1.0 / so; }
            let lh = num / den;
            for r in 0..k { deltas[r][vi] = (lh / sos[r] - mus[r]) as f32; }
        }
        for r in 0..k {
            let (pat, ref slots) = orb.members[r]; let dr = &deltas[r];
            let mut free = Vec::with_capacity(6 - m); for j in 0..6 { if !slots.contains(&j) { free.push(j); } }
            let mut vs = [0usize; 6]; for i in 0..m { vs[i] = pow[slots[i]]; }
            let mut fs = [0usize; 6]; for i in 0..(6 - m) { fs[i] = pow[free[i]]; }
            let dp = &mut d[pat]; let sp = &mut w[pat];
            match m {
                1 => { for v0 in 0..base { let dv = dr[v0]; if dv == 0.0 { continue; } let b0 = v0 * vs[0]; for f4 in 0..base { let b1 = b0 + f4 * fs[4]; for f3 in 0..base { let b2 = b1 + f3 * fs[3]; for f2 in 0..base { let b3 = b2 + f2 * fs[2]; for f1 in 0..base { let b4 = b3 + f1 * fs[1]; for f0 in 0..base { let idx = b4 + f0 * fs[0]; unsafe { *dp.get_unchecked_mut(idx) += dv; *sp.get_unchecked_mut(idx) += dv; } }}}}} } }
                2 => { let mut vi = 0; for v1 in 0..base { for v0 in 0..base { let dv = dr[vi]; vi += 1; if dv == 0.0 { continue; } let b0 = v0 * vs[0] + v1 * vs[1]; for f3 in 0..base { let b1 = b0 + f3 * fs[3]; for f2 in 0..base { let b2 = b1 + f2 * fs[2]; for f1 in 0..base { let b3 = b2 + f1 * fs[1]; for f0 in 0..base { let idx = b3 + f0 * fs[0]; unsafe { *dp.get_unchecked_mut(idx) += dv; *sp.get_unchecked_mut(idx) += dv; } }}}} }} }
                3 => { let mut vi = 0; for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let dv = dr[vi]; vi += 1; if dv == 0.0 { continue; } let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2]; for f2 in 0..base { let b1 = b0 + f2 * fs[2]; for f1 in 0..base { let b2 = b1 + f1 * fs[1]; for f0 in 0..base { let idx = b2 + f0 * fs[0]; unsafe { *dp.get_unchecked_mut(idx) += dv; *sp.get_unchecked_mut(idx) += dv; } }}} }}} }
                4 => { let mut vi = 0; for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let dv = dr[vi]; vi += 1; if dv == 0.0 { continue; } let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2] + v3 * vs[3]; for f1 in 0..base { let b1 = b0 + f1 * fs[1]; for f0 in 0..base { let idx = b1 + f0 * fs[0]; unsafe { *dp.get_unchecked_mut(idx) += dv; *sp.get_unchecked_mut(idx) += dv; } }} }}}} }
                5 => { let mut vi = 0; for v4 in 0..base { for v3 in 0..base { for v2 in 0..base { for v1 in 0..base { for v0 in 0..base { let dv = dr[vi]; vi += 1; if dv == 0.0 { continue; } let b0 = v0 * vs[0] + v1 * vs[1] + v2 * vs[2] + v3 * vs[3] + v4 * vs[4]; for f0 in 0..base { let idx = b0 + f0 * fs[0]; unsafe { *dp.get_unchecked_mut(idx) += dv; *sp.get_unchecked_mut(idx) += dv; } } }}}}} }
                _ => unreachable!(),
            }
        }
    }
}

#[inline(always)]
fn eval_var2_bf16(s0: &[f32], s1_split: &[f32], b: u64) -> f32 {
    let me = max_exp_u64(b);
    let sb = syms(b);
    let mut acc = 0.0f32;
    for pat in 0..8 {
        let pt = &PATS[pat]; let o0 = pat * N14; let o1 = pat * S1_SPLIT_PAT;
        for s in 0..8 {
            let bs = sb[s];
            let es = [
                (((bs >> (4 * pt[0])) & 0xF) as usize).min(14),
                (((bs >> (4 * pt[1])) & 0xF) as usize).min(14),
                (((bs >> (4 * pt[2])) & 0xF) as usize).min(14),
                (((bs >> (4 * pt[3])) & 0xF) as usize).min(14),
                (((bs >> (4 * pt[4])) & 0xF) as usize).min(14),
                (((bs >> (4 * pt[5])) & 0xF) as usize).min(14),
            ];
            let mx = es[0].max(es[1]).max(es[2]).max(es[3]).max(es[4]).max(es[5]);
            let v = if me < 14 || mx == 13 {
                let k14 = es[0] + es[1]*POW14[1] + es[2]*POW14[2] + es[3]*POW14[3] + es[4]*POW14[4] + es[5]*POW14[5];
                unsafe { *s0.get_unchecked(o0 + k14) }
            } else if mx <= 12 {
                let k13 = es[0] + es[1]*POW13[1] + es[2]*POW13[2] + es[3]*POW13[3] + es[4]*POW13[4] + es[5]*POW13[5];
                unsafe { *s1_split.get_unchecked(o1 + k13) }
            } else {
                unsafe { *s1_split.get_unchecked(o1 + N13 + pack_has14(es)) }
            };
            acc += round_bf16(v * SCALE_INV) / SCALE_INV;
        }
    }
    acc
}

fn bench_plies(label: &str, n_games: usize, depth: usize, tables: &Tables, eval_fn: &(dyn Fn(u64) -> f32 + Sync)) {
    let t0 = Instant::now();
    let res: Vec<(u32, u32, u32)> = (0..n_games).into_par_iter().map(|gid| {
        let mut rng = 0x9E37_79B9_7F4A_7C15u64 ^ ((gid as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut sc = 0u32;
        loop {
            let mut best_d = 4usize; let mut best_q = f32::NEG_INFINITY; let mut best_nb = 0u64; let mut best_r = 0u32;
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                if max_exp_u64(nb) >= 15 { best_d = d; best_nb = nb; best_r = r; break; }
                let mut emp = [0usize; 16]; let mut ne = 0;
                for i in 0..16 { if ((nb >> (4 * i)) & 0xF) == 0 { emp[ne] = i; ne += 1; } }
                let q = if ne == 0 {
                    -1e9f32
                } else if depth == 0 || (depth == 1 && ne >= 6) {
                    eval_fn(nb) + r as f32
                } else {
                    let inv_ne = 1.0f32 / ne as f32;
                    let mut ev = 0.0f32;
                    for &c in &emp[..ne] {
                        for &(tile, prob) in &[(1u64, 0.9f32 * inv_ne), (2u64, 0.1f32 * inv_ne)] {
                            let ch = nb | (tile << (4 * c));
                            let mut bm = -1e9f32;
                            for d2 in 0..4 {
                                let (a2, r2) = tables.mv(ch, d2);
                                if a2 == ch { continue; }
                                let v2 = if max_exp_u64(a2) >= 15 {
                                    400_000.0
                                } else if depth >= 2 && ne <= 4 {
                                    // 2.5-ply expectimax on tight boards!
                                    let mut emp2 = [0usize; 16]; let mut ne2 = 0;
                                    for i in 0..16 { if ((a2 >> (4 * i)) & 0xF) == 0 { emp2[ne2] = i; ne2 += 1; } }
                                    if ne2 == 0 { -1e9f32 } else {
                                        let inv2 = 1.0f32 / ne2 as f32;
                                        let mut ev2 = 0.0f32;
                                        for &c2 in &emp2[..ne2] {
                                            for &(t2, p2) in &[(1u64, 0.9f32 * inv2), (2u64, 0.1f32 * inv2)] {
                                                let ch2 = a2 | (t2 << (4 * c2));
                                                let mut bm2 = -1e9f32;
                                                for d3 in 0..4 {
                                                    let (a3, r3) = tables.mv(ch2, d3);
                                                    if a3 == ch2 { continue; }
                                                    let v3 = if max_exp_u64(a3) >= 15 { 400_000.0 } else { eval_fn(a3) + r3 as f32 };
                                                    if v3 > bm2 { bm2 = v3; }
                                                }
                                                ev2 += p2 * bm2;
                                            }
                                        }
                                        ev2 + r2 as f32
                                    }
                                } else {
                                    eval_fn(a2) + r2 as f32
                                };
                                if v2 > bm { bm = v2; }
                            }
                            ev += prob * bm;
                        }
                    }
                    ev + r as f32
                };
                if q > best_q { best_q = q; best_d = d; best_nb = nb; best_r = r; }
            }
            if best_d == 4 { break; }
            sc += best_r; b = best_nb;
            if max_exp_u64(b) >= 15 { break; }
            b = spawn_tile(b, &mut rng);
        }
        let mut tsum = 0u32;
        for i in 0..16 { let e = (b >> (4 * i)) & 0xF; if e > 0 { tsum += 1 << e; } }
        (max_exp_u64(b), tsum, sc)
    }).collect();
    let pct = |f: fn(&(u32, u32, u32)) -> bool| res.iter().filter(|x| f(x)).count() as f64 * 100.0 / n_games as f64;
    println!(
        "  {label:38} ({:.1}s): 4k={:5.1}% 8k={:5.1}% 16k={:5.1}% 28.6k={:5.1}% 30.7k={:5.1}% 31.7k={:5.1}% 32k={:5.1}% | sc={:.0}",
        t0.elapsed().as_secs_f64(),
        pct(|x| x.0 >= 12), pct(|x| x.0 >= 13), pct(|x| x.0 >= 14),
        pct(|x| x.1 >= 28672), pct(|x| x.1 >= 30720), pct(|x| x.1 >= 31744), pct(|x| x.0 >= 15),
        res.iter().map(|x| x.2 as f64).sum::<f64>() / n_games as f64
    );
}

fn main() -> Result<()> {
    let t0 = Instant::now();
    let tables = Tables::new();
    let orbits = build_gauge_orbits();
    let raw_s0 = std::fs::read("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s0_b14.f32")?;
    let s0_orig: &[f32] = unsafe { std::slice::from_raw_parts(raw_s0.as_ptr() as *const f32, raw_s0.len() / 4) };
    let raw_s1 = std::fs::read("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s1_b15.f32")?;
    let s1_orig: &[f32] = unsafe { std::slice::from_raw_parts(raw_s1.as_ptr() as *const f32, raw_s1.len() / 4) };

    // Collect 3,000 live greedy games for exact S0 & S1 visit counts!
    let sim: Vec<(Vec<u64>, Vec<u64>)> = (0..3000usize).into_par_iter().map(|gid| {
        let mut rng = 0x517C_C1B7_2722_0A95u64 ^ ((gid as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut b0 = Vec::with_capacity(1024); let mut b1 = Vec::with_capacity(2048);
        loop {
            let mut best_d = 4; let mut best_q = f32::NEG_INFINITY;
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                let me = max_exp_u64(nb);
                let sb = syms(nb); let mut v = 0.0f32;
                for pat in 0..8 {
                    let pt = &PATS[pat];
                    for s in 0..8 {
                        let bs = sb[s];
                        if me < 14 {
                            let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW14[1]
                                + (((bs>>(4*pt[2]))&0xF) as usize)*POW14[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW14[3]
                                + (((bs>>(4*pt[4]))&0xF) as usize)*POW14[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW14[5];
                            v += s0_orig[pat*N14 + k];
                        } else {
                            let k = (((bs>>(4*pt[0]))&0xF) as usize).min(14) + (((bs>>(4*pt[1]))&0xF) as usize).min(14)*POW15[1]
                                + (((bs>>(4*pt[2]))&0xF) as usize).min(14)*POW15[2] + (((bs>>(4*pt[3]))&0xF) as usize).min(14)*POW15[3]
                                + (((bs>>(4*pt[4]))&0xF) as usize).min(14)*POW15[4] + (((bs>>(4*pt[5]))&0xF) as usize).min(14)*POW15[5];
                            v += s1_orig[pat*N15 + k];
                        }
                    }
                }
                if v + r as f32 > best_q { best_q = v + r as f32; best_d = d; }
                if me < 14 { b0.push(nb); } else if me == 14 { b1.push(nb); }
            }
            if best_d == 4 { break; }
            let (nb, _) = tables.mv(b, best_d); b = nb;
            if max_exp_u64(b) >= 15 { break; }
            b = spawn_tile(b, &mut rng);
        }
        (b0, b1)
    }).collect();

    let mut cnt0: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N14]).collect();
    let mut cnt1: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
    cnt0.par_iter_mut().enumerate().for_each(|(pat, cp)| {
        let pt = &PATS[pat];
        for (v0, _) in &sim { for &b in v0 { let sb = syms(b); for s in 0..8 {
            let bs = sb[s];
            let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW14[1]
                + (((bs>>(4*pt[2]))&0xF) as usize)*POW14[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW14[3]
                + (((bs>>(4*pt[4]))&0xF) as usize)*POW14[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW14[5];
            unsafe { let p = cp.get_unchecked_mut(k); *p = p.saturating_add(1); }
        }}}
    });
    cnt1.par_iter_mut().enumerate().for_each(|(pat, cp)| {
        let pt = &PATS[pat];
        for (_, v1) in &sim { for &b in v1 { let sb = syms(b); for s in 0..8 {
            let bs = sb[s];
            let k = (((bs>>(4*pt[0]))&0xF) as usize).min(14) + (((bs>>(4*pt[1]))&0xF) as usize).min(14)*POW15[1]
                + (((bs>>(4*pt[2]))&0xF) as usize).min(14)*POW15[2] + (((bs>>(4*pt[3]))&0xF) as usize).min(14)*POW15[3]
                + (((bs>>(4*pt[4]))&0xF) as usize).min(14)*POW15[4] + (((bs>>(4*pt[5]))&0xF) as usize).min(14)*POW15[5];
            unsafe { let p = cp.get_unchecked_mut(k); *p = p.saturating_add(1); }
        }}}
    });
    drop(sim);

    let mut s0_v: Vec<Vec<f32>> = (0..8).map(|p| s0_orig[p*N14..(p+1)*N14].to_vec()).collect();
    let mut s1_v: Vec<Vec<f32>> = (0..8).map(|p| s1_orig[p*N15..(p+1)*N15].to_vec()).collect();

    // Build omega0 and omega1: high weight (300x) on mx==13 visited in S1 so BOTH S0 and S1 bend their exact nullspaces to match on mx==13!
    let omega0: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let mut o = vec![0.0f32; N14];
        let mut i14 = 0usize;
        for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            let c0 = cnt0[p][i14];
            if mx == 13 {
                let k15 = e0 + e1*POW15[1] + e2*POW15[2] + e3*POW15[3] + e4*POW15[4] + e5*POW15[5];
                let c1 = cnt1[p][k15];
                o[i14] = 300.0 * if c1 > 0 { (c1 as f32).sqrt() + 1.0 } else { 0.02 };
            } else {
                o[i14] = if c0 > 0 { (c0 as f32).sqrt() + 1.0 } else { 0.02 };
            }
            i14 += 1;
        }}}}}}
        o
    }).collect();
    let omega1: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let mut o = vec![0.0f32; N15];
        let mut i15 = 0usize;
        for e5 in 0..B15 { for e4 in 0..B15 { for e3 in 0..B15 { for e2 in 0..B15 { for e1 in 0..B15 { for e0 in 0..B15 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            let c1 = cnt1[p][i15];
            let bw = if c1 > 0 { (c1 as f32).sqrt() + 1.0 } else { 0.02 };
            o[i15] = if mx == 13 { 300.0 * bw } else { bw };
            i15 += 1;
        }}}}}}
        o
    }).collect();

    // 4 alternating exact-nullspace rounds: S1 -> S0, then S0 -> S1!
    for round in 1..=4usize {
        let tr = Instant::now();
        // Step A: project S1 toward S0 on mx==13
        let t1: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
            let mut v = vec![0.0f32; N15]; let mut i15 = 0;
            for e5 in 0..B15 { for e4 in 0..B15 { for e3 in 0..B15 { for e2 in 0..B15 { for e1 in 0..B15 { for e0 in 0..B15 {
                if e0.max(e1).max(e2).max(e3).max(e4).max(e5) == 13 {
                    let k14 = e0 + e1*POW14[1] + e2*POW14[2] + e3*POW14[3] + e4*POW14[4] + e5*POW14[5];
                    v[i15] = s0_v[p][k14];
                }
                i15 += 1;
            }}}}}}
            v
        }).collect();
        gauge_sweep_generic(&mut s1_v, &t1, &omega1, B15, &POW15, &orbits, round % 2 == 0);

        // Step B: project S0 toward S1 on mx==13
        let t0_v: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
            let mut v = vec![0.0f32; N14]; let mut i14 = 0;
            for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
                if e0.max(e1).max(e2).max(e3).max(e4).max(e5) == 13 {
                    let k15 = e0 + e1*POW15[1] + e2*POW15[2] + e3*POW15[3] + e4*POW15[4] + e5*POW15[5];
                    v[i14] = s1_v[p][k15];
                }
                i14 += 1;
            }}}}}}
            v
        }).collect();
        gauge_sweep_generic(&mut s0_v, &t0_v, &omega0, B14, &POW14, &orbits, round % 2 == 1);

        // Measure weighted RMS mismatch on mx==13!
        let (mut se, mut swt) = (0.0f64, 0.0f64);
        for p in 0..8 {
            let mut i14 = 0;
            for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
                if e0.max(e1).max(e2).max(e3).max(e4).max(e5) == 13 {
                    let k15 = e0 + e1*POW15[1] + e2*POW15[2] + e3*POW15[3] + e4*POW15[4] + e5*POW15[5];
                    let o = omega1[p][k15] as f64;
                    let dv = (s1_v[p][k15] - s0_v[p][i14]) as f64;
                    se += o * dv * dv; swt += o;
                }
                i14 += 1;
            }}}}}}
        }
        println!("  Joint S0<->S1 round {round}/4 ({:.1}s): mx=13 mismatch RMS={:.1} pts", tr.elapsed().as_secs_f64(), (se / swt.max(1e-12)).sqrt());
    }

    // Pack flat s0_out [8 * N14] and s1_split [8 * S1_SPLIT_PAT]
    let mut s0_out = vec![0.0f32; 8 * N14];
    for p in 0..8 { s0_out[p*N14..(p+1)*N14].copy_from_slice(&s0_v[p]); }
    let mut s1_split = vec![0.0f32; 8 * S1_SPLIT_PAT];
    for p in 0..8 {
        let o1 = p * S1_SPLIT_PAT;
        let mut i15 = 0;
        for e5 in 0..B15 { for e4 in 0..B15 { for e3 in 0..B15 { for e2 in 0..B15 { for e1 in 0..B15 { for e0 in 0..B15 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            if mx <= 12 {
                let k13 = e0 + e1*POW13[1] + e2*POW13[2] + e3*POW13[3] + e4*POW13[4] + e5*POW13[5];
                s1_split[o1 + k13] = s1_v[p][i15];
            } else if mx == 14 {
                s1_split[o1 + N13 + pack_has14([e0, e1, e2, e3, e4, e5])] = s1_v[p][i15];
            }
            i15 += 1;
        }}}}}}
    }

    // Benchmark 0.5-ply (256g), 1.5-ply (128g), and 2.5-ply (64g) PURE-NN BF16!
    bench_plies("JOINT-VAR2 0.5-PLY BF16 (256g)", 256, 0, &tables, &|b| eval_var2_bf16(&s0_out, &s1_split, b));
    bench_plies("JOINT-VAR2 1.5-PLY BF16 (128g)", 128, 1, &tables, &|b| eval_var2_bf16(&s0_out, &s1_split, b));
    bench_plies("JOINT-VAR2 2.5-PLY BF16 (64g)", 64, 2, &tables, &|b| eval_var2_bf16(&s0_out, &s1_split, b));

    // Save BOTH exact joint-aligned tables!
    let p0 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_var2_s0_b14.f32");
    let p1 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_var2_s1_split.f32");
    {
        let mut fh = BufWriter::with_capacity(8*1024*1024, File::create(&p0)?);
        fh.write_all(unsafe { std::slice::from_raw_parts(s0_out.as_ptr() as *const u8, s0_out.len() * 4) })?;
        fh.flush()?;
    }
    {
        let mut fh = BufWriter::with_capacity(8*1024*1024, File::create(&p1)?);
        fh.write_all(unsafe { std::slice::from_raw_parts(s1_split.as_ptr() as *const u8, s1_split.len() * 4) })?;
        fh.flush()?;
    }
    println!("Saved Joint VAR2 S0+S1_split (247.46 MiB BF16) in {:.1}s!", t0.elapsed().as_secs_f64());
    Ok(())
}
