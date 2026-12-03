// Exact D4 Gauge Annihilator for STAGE_EXP=13 8x6 checkpoint (`omega_wr_s13_p1.bin`):
//   S0 (max_e < 13):  8 * 13^6 = 38,614,472 BF16 (73.65 MiB) — 100% ZERO-COLLISION!
//   S1 (max_e >= 13): 8 * 15^6 = 91,125,000 BF16 (173.81 MiB) — 100% ZERO-COLLISION!
//   Total = 129,739,472 BF16 = 247.46 MiB (+ 4.41 MiB MLP = 251.87 MiB <= 256 MiB!)
use anyhow::Result;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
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
const B13: usize = 13;
const B15: usize = 15;
const N13: usize = 4_826_809;
const N15: usize = 11_390_625;
const POW13: [usize; 6] = [1, 13, 169, 2197, 28561, 371293];
const POW15: [usize; 6] = [1, 15, 225, 3375, 50625, 759375];
const SCALE_INV: f32 = 1.0e-5;

#[inline(always)]
fn transpose(b: u64) -> u64 {
    let a1 = b & 0xF0F0_0F0F_F0F0_0F0F;
    let a2 = b & 0x0000_F0F0_0000_F0F0;
    let a3 = b & 0x0F0F_0000_0F0F_0000;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00_FF00_00FF_00FF;
    let b2 = a & 0x00FF_00FF_0000_0000;
    let b3 = a & 0x0000_0000_FF00_FF00;
    b1 | (b2 >> 24) | (b3 << 24)
}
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

struct Tables { rl: Vec<u16>, rr: Vec<u16>, rs: Vec<u32> }
impl Tables {
    fn new() -> Self {
        let mut rl = vec![0u16; 65536]; let mut rr = vec![0u16; 65536]; let mut rs = vec![0u32; 65536];
        for r in 0..65536usize {
            let mut a = [(r & 15) as u8, ((r >> 4) & 15) as u8, ((r >> 8) & 15) as u8, ((r >> 12) & 15) as u8];
            let mut sc = 0u32; let mut out = [0u8; 4]; let mut o = 0; let mut i = 0;
            let mut nz = [0u8; 4]; let mut n = 0;
            for &x in &a { if x != 0 { nz[n] = x; n += 1; } }
            while i < n {
                if i + 1 < n && nz[i] == nz[i + 1] && nz[i] < 15 { let m = nz[i] + 1; out[o] = m; o += 1; sc += 1u32 << m; i += 2; }
                else { out[o] = nz[i]; o += 1; i += 1; }
            }
            rl[r] = (out[0] as u16) | ((out[1] as u16) << 4) | ((out[2] as u16) << 8) | ((out[3] as u16) << 12);
            rs[r] = sc;
            a.reverse();
            let mut n2 = 0; for &x in &a { if x != 0 { nz[n2] = x; n2 += 1; } }
            let mut out2 = [0u8; 4]; let mut o2 = 0; let mut j = 0;
            while j < n2 {
                if j + 1 < n2 && nz[j] == nz[j + 1] && nz[j] < 15 { out2[o2] = nz[j] + 1; o2 += 1; j += 2; }
                else { out2[o2] = nz[j]; o2 += 1; j += 1; }
            }
            out2.reverse();
            rr[r] = (out2[0] as u16) | ((out2[1] as u16) << 4) | ((out2[2] as u16) << 8) | ((out2[3] as u16) << 12);
        }
        Self { rl, rr, rs }
    }
    #[inline(always)]
    fn mv(&self, b: u64, d: usize) -> (u64, u32) {
        match d {
            0 => { let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; } (nb, sc) }
            1 => { let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; } (nb, sc) }
            2 => { let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; } (transpose(nb), sc) }
            _ => { let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; } (transpose(nb), sc) }
        }
    }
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
    let mut all_orbits: Vec<GaugeOrbit> = Vec::new();
    for m in 1..=5usize {
        let mut by_canon: BTreeMap<Vec<usize>, BTreeSet<(usize, Vec<usize>)>> = BTreeMap::new();
        for pat in 0..8 {
            let mut subsets: Vec<Vec<usize>> = Vec::new();
            for mask in 0u32..(1 << 6) {
                if mask.count_ones() as usize == m {
                    subsets.push((0..6).filter(|&j| ((mask >> j) & 1) != 0).collect());
                }
            }
            for sc in subsets {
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
        }
    }
    all_orbits
}

fn annihilate_stage(vals: &mut [Vec<f32>], cnt: &[Vec<u32>], base: usize, pows: &[usize; 6], orbits: &[GaugeOrbit], rounds: usize) {
    let n = base.pow(6);
    let omega: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        (0..n).map(|i| { let c = cnt[p][i]; if c > 0 { (c as f32).sqrt() + 1.0 } else { 0.01 } }).collect()
    }).collect();
    // m=0 global constant zero-sum shift across patterns
    let mut sum_o = [0.0f64; 8]; let mut sum_ov = [0.0f64; 8];
    for p in 0..8 {
        for i in 0..n { let o = omega[p][i] as f64; sum_o[p] += o; sum_ov[p] += o * vals[p][i] as f64; }
    }
    let inv_s: f64 = sum_o.iter().map(|&s| 1.0 / s.max(1e-12)).sum();
    let mu: f64 = (0..8).map(|p| sum_ov[p] / sum_o[p].max(1e-12)).sum::<f64>() / inv_s;
    for p in 0..8 {
        let d = ((mu - sum_ov[p]) / sum_o[p].max(1e-12)) as f32;
        vals[p].par_iter_mut().for_each(|v| *v += d);
    }
    for r in 0..rounds {
        let iter: Vec<&GaugeOrbit> = if r % 2 == 1 { orbits.iter().rev().collect() } else { orbits.iter().collect() };
        for orb in iter {
            let m = orb.m; let k_mem = orb.members.len();
            let n_assign = base.pow(m as u32);
            let mem_info: Vec<(usize, Vec<usize>, Vec<usize>)> = orb.members.iter().map(|(pat, slots)| {
                let free: Vec<usize> = (0..6).filter(|s| !slots.contains(s)).collect();
                (*pat, slots.clone(), free)
            }).collect();
            let n_free = base.pow((6 - m) as u32);
            let mut free_offs: Vec<Vec<usize>> = Vec::with_capacity(k_mem);
            for (_, _, free) in &mem_info {
                let mut fo = vec![0usize; n_free];
                for fi in 0..n_free {
                    let mut rem = fi; let mut off = 0usize;
                    for &fs in free { off += (rem % base) * pows[fs]; rem /= base; }
                    fo[fi] = off;
                }
                free_offs.push(fo);
            }
            let deltas: Vec<Vec<f32>> = (0..n_assign).into_par_iter().map(|ai| {
                let mut rem = ai; let mut asgn = [0usize; 6];
                for j in 0..m { asgn[j] = rem % base; rem /= base; }
                let mut so_v = vec![0.0f64; k_mem]; let mut sov_v = vec![0.0f64; k_mem];
                for mi in 0..k_mem {
                    let (pat, ref slots, _) = mem_info[mi];
                    let mut bo = 0usize; for j in 0..m { bo += asgn[j] * pows[slots[j]]; }
                    let vp = &vals[pat]; let op = &omega[pat];
                    let mut so = 0.0f64; let mut sov = 0.0f64;
                    for &fo in &free_offs[mi] {
                        let idx = bo + fo;
                        let o = unsafe { *op.get_unchecked(idx) } as f64;
                        so += o; sov += o * (unsafe { *vp.get_unchecked(idx) }) as f64;
                    }
                    so_v[mi] = so; sov_v[mi] = sov;
                }
                let mut inv_sum = 0.0f64; let mut mu_num = 0.0f64;
                for mi in 0..k_mem { let inv = 1.0 / so_v[mi].max(1e-12); inv_sum += inv; mu_num += sov_v[mi] * inv; }
                let lam = mu_num / inv_sum;
                let mut d = vec![0.0f32; k_mem];
                for mi in 0..k_mem { d[mi] = ((lam - sov_v[mi]) / so_v[mi].max(1e-12)) as f32; }
                d
            }).collect();
            for mi in 0..k_mem {
                let (pat, ref slots, _) = mem_info[mi];
                let vp = &mut vals[pat];
                for ai in 0..n_assign {
                    let d = deltas[ai][mi];
                    if d.abs() < 1e-6 { continue; }
                    let mut rem = ai; let mut bo = 0usize;
                    for j in 0..m { bo += (rem % base) * pows[slots[j]]; rem /= base; }
                    for &fo in &free_offs[mi] { unsafe { *vp.get_unchecked_mut(bo + fo) += d; } }
                }
            }
        }
    }
}

#[inline(always)]
fn eval_s13(s0: &[Vec<f32>], s1: &[Vec<f32>], b: u64, bf16: bool) -> f32 {
    let me = max_exp_u64(b);
    let sb = syms(b);
    let mut acc = 0.0f32;
    if me < 13 {
        for pat in 0..8 {
            let pt = &PATS[pat]; let vp = &s0[pat];
            for s in 0..8 {
                let bs = sb[s];
                let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW13[1]
                    + (((bs>>(4*pt[2]))&0xF) as usize)*POW13[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW13[3]
                    + (((bs>>(4*pt[4]))&0xF) as usize)*POW13[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW13[5];
                let v = unsafe { *vp.get_unchecked(k) };
                acc += if bf16 { round_bf16(v * SCALE_INV) / SCALE_INV } else { v };
            }
        }
    } else {
        for pat in 0..8 {
            let pt = &PATS[pat]; let vp = &s1[pat];
            for s in 0..8 {
                let bs = sb[s];
                let k = (((bs>>(4*pt[0]))&0xF) as usize).min(14) + (((bs>>(4*pt[1]))&0xF) as usize).min(14)*POW15[1]
                    + (((bs>>(4*pt[2]))&0xF) as usize).min(14)*POW15[2] + (((bs>>(4*pt[3]))&0xF) as usize).min(14)*POW15[3]
                    + (((bs>>(4*pt[4]))&0xF) as usize).min(14)*POW15[4] + (((bs>>(4*pt[5]))&0xF) as usize).min(14)*POW15[5];
                let v = unsafe { *vp.get_unchecked(k) };
                acc += if bf16 { round_bf16(v * SCALE_INV) / SCALE_INV } else { v };
            }
        }
    }
    acc
}

fn bench(label: &str, n_games: usize, tables: &Tables, s0: &[Vec<f32>], s1: &[Vec<f32>], bf16: bool) {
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
                let q = (r as f32) + eval_s13(s0, s1, nb, bf16);
                if q > best_q { best_q = q; best_d = d; best_nb = nb; best_r = r; }
            }
            if best_d == 4 { break; }
            sc += best_r;
            b = spawn_tile(best_nb, &mut rng);
        }
        let mut mx = 0u32; let mut sm = 0u32;
        for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e > 0 { sm += 1 << e; if e > mx { mx = e; } } }
        (mx, sm, sc)
    }).collect();
    let n = n_games as f64;
    let p4 = res.iter().filter(|x| x.0 >= 12).count() as f64 * 100.0 / n;
    let p8 = res.iter().filter(|x| x.0 >= 13).count() as f64 * 100.0 / n;
    let p16 = res.iter().filter(|x| x.0 >= 14).count() as f64 * 100.0 / n;
    let p28 = res.iter().filter(|x| x.1 >= 28672).count() as f64 * 100.0 / n;
    let p30 = res.iter().filter(|x| x.1 >= 30720).count() as f64 * 100.0 / n;
    let p31 = res.iter().filter(|x| x.1 >= 31744).count() as f64 * 100.0 / n;
    let p32 = res.iter().filter(|x| x.0 >= 15).count() as f64 * 100.0 / n;
    let mean_sc = res.iter().map(|x| x.2 as f64).sum::<f64>() / n;
    println!("  [{label}] ({:.1}s): 4k={p4:.1}% 8k={p8:.1}% 16k={p16:.1}% 28.6k={p28:.1}% 30.7k={p30:.1}% 31.7k={p31:.1}% 32k={p32:.1}% sc={mean_sc:.0}", t0.elapsed().as_secs_f64());
}

fn main() -> Result<()> {
    let t0 = Instant::now();
    let path = std::env::args().nth(1).unwrap_or_else(|| "/mnt/steamlibrary/alfayn_rg/checkpoints/omega_wr_s13_p1.bin".to_string());
    let mut f = File::open(&path)?;
    let total = 2 * 8 * (1 << 24);
    let mut raw = vec![0.0f32; total];
    let bytes = unsafe { std::slice::from_raw_parts_mut(raw.as_mut_ptr() as *mut u8, total * 4) };
    f.read_exact(bytes)?;
    println!("Loaded {path} in {:.1}s", t0.elapsed().as_secs_f64());

    let mut s0: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let base_off = p << 24;
        let mut v = vec![0.0f32; N13];
        let mut i13 = 0;
        for e5 in 0..B13 { for e4 in 0..B13 { for e3 in 0..B13 { for e2 in 0..B13 { for e1 in 0..B13 { for e0 in 0..B13 {
            let k16 = e0 | (e1<<4) | (e2<<8) | (e3<<12) | (e4<<16) | (e5<<20);
            v[i13] = raw[base_off + k16];
            i13 += 1;
        }}}}}}
        v
    }).collect();
    let mut s1: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let base_off = (8 + p) << 24;
        let mut v = vec![0.0f32; N15];
        let mut i15 = 0;
        for e5 in 0..B15 { for e4 in 0..B15 { for e3 in 0..B15 { for e2 in 0..B15 { for e1 in 0..B15 { for e0 in 0..B15 {
            let k16 = e0 | (e1<<4) | (e2<<8) | (e3<<12) | (e4<<16) | (e5<<20);
            v[i15] = raw[base_off + k16];
            i15 += 1;
        }}}}}}
        v
    }).collect();
    drop(raw);

    let tables = Tables::new();
    let orbits = build_gauge_orbits();
    bench("BEFORE S13 FP32 (256g)", 256, &tables, &s0, &s1, false);
    bench("BEFORE S13 BF16 (256g)", 256, &tables, &s0, &s1, true);

    // Collect live visit counts on 1500 games
    let sim: Vec<(Vec<u64>, Vec<u64>)> = (0..1500usize).into_par_iter().map(|gid| {
        let mut rng = 0x517C_C1B7_2722_0A95u64 ^ ((gid as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut b0 = Vec::new(); let mut b1 = Vec::new();
        loop {
            let mut best_d = 4usize; let mut best_q = f32::NEG_INFINITY; let mut best_nb = 0u64;
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                let q = (r as f32) + eval_s13(&s0, &s1, nb, false);
                if q > best_q { best_q = q; best_d = d; best_nb = nb; }
            }
            if best_d == 4 { break; }
            if (wyrand(&mut rng) & 3) == 0 {
                if max_exp_u64(best_nb) < 13 { b0.push(best_nb); } else { b1.push(best_nb); }
            }
            b = spawn_tile(best_nb, &mut rng);
        }
        (b0, b1)
    }).collect();
    let mut cnt0: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N13]).collect();
    let mut cnt1: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N15]).collect();
    cnt0.par_iter_mut().enumerate().for_each(|(p, cp)| {
        let pt = &PATS[p];
        for (g0, _) in &sim { for &b in g0 { for bs in syms(b) {
            let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW13[1]
                + (((bs>>(4*pt[2]))&0xF) as usize)*POW13[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW13[3]
                + (((bs>>(4*pt[4]))&0xF) as usize)*POW13[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW13[5];
            unsafe { let ptr = cp.get_unchecked_mut(k); *ptr = ptr.saturating_add(1); }
        }}}
    });
    cnt1.par_iter_mut().enumerate().for_each(|(p, cp)| {
        let pt = &PATS[p];
        for (_, g1) in &sim { for &b in g1 { for bs in syms(b) {
            let k = (((bs>>(4*pt[0]))&0xF) as usize).min(14) + (((bs>>(4*pt[1]))&0xF) as usize).min(14)*POW15[1]
                + (((bs>>(4*pt[2]))&0xF) as usize).min(14)*POW15[2] + (((bs>>(4*pt[3]))&0xF) as usize).min(14)*POW15[3]
                + (((bs>>(4*pt[4]))&0xF) as usize).min(14)*POW15[4] + (((bs>>(4*pt[5]))&0xF) as usize).min(14)*POW15[5];
            unsafe { let ptr = cp.get_unchecked_mut(k); *ptr = ptr.saturating_add(1); }
        }}}
    });

    let t_ga = Instant::now();
    annihilate_stage(&mut s0, &cnt0, B13, &POW13, &orbits, 4);
    println!("Annihilated S0 (8*13^6) in {:.1}s", t_ga.elapsed().as_secs_f64());
    let t_ga1 = Instant::now();
    annihilate_stage(&mut s1, &cnt1, B15, &POW15, &orbits, 4);
    println!("Annihilated S1 (8*15^6) in {:.1}s", t_ga1.elapsed().as_secs_f64());

    bench("AFTER GA S13 BF16 (256g)", 256, &tables, &s0, &s1, true);

    // Save flat f32 checkpoints
    let p0 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/s13_ga_s0_b13.f32");
    let p1 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/s13_ga_s1_b15.f32");
    {
        let mut fh = BufWriter::with_capacity(8*1024*1024, File::create(&p0)?);
        for p in 0..8 { fh.write_all(unsafe { std::slice::from_raw_parts(s0[p].as_ptr() as *const u8, N13 * 4) })?; }
        fh.flush()?;
    }
    {
        let mut fh = BufWriter::with_capacity(8*1024*1024, File::create(&p1)?);
        for p in 0..8 { fh.write_all(unsafe { std::slice::from_raw_parts(s1[p].as_ptr() as *const u8, N15 * 4) })?; }
        fh.flush()?;
    }
    println!("Saved S13 GA checkpoints!");
    Ok(())
}
