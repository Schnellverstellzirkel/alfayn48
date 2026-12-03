// VAR2-EXACT-3: 100% Untouched S1 (8*15^6) + 100% Exact S0_has13 (8*(14^6-13^6)) + 100% Exact S0_le10 (8*11^6)
// Total = 126,919,304 BF16 = 242.08 MiB (+ 4.41 MiB MLP = 246.49 MiB <= 256 MiB!)
// Only S0 tuples with mx == 11 or 12 share S1 (with S0 gauge-aligned to S1 on mx == 11, 12!).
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
const B11: usize = 11;
const B14: usize = 14;
const N11: usize = 1_771_561;    // 11^6
const N13: usize = 4_826_809;    // 13^6
const N14: usize = 7_529_536;    // 14^6
const N15: usize = 11_390_625;   // 15^6
const N_HAS13: usize = N14 - N13; // 2_702_727
const POW11: [usize; 6] = [1, 11, 121, 1331, 14641, 161051];
const POW14: [usize; 6] = [1, 14, 196, 2744, 38416, 537824];
const POW15: [usize; 6] = [1, 15, 225, 3375, 50625, 759375];
// Exact O(1) prefix-count bijection for mx == 13 in Base-14:
// first j where es[j] == 13: prefix in Base-13 (13^j), suffix in Base-14 (14^(5-j))
const HAS13_OFF: [usize; 6] = [0, 537_824, 1_037_232, 1_500_968, 1_931_580, 2_331_434];
const POW14_REV: [usize; 6] = [537_824, 38_416, 2_744, 196, 14, 1];
const SCALE_INV: f32 = 1.0e-5;

#[inline(always)]
fn pack_has13(es: [usize; 6]) -> usize {
    for j in 0..6 {
        if es[j] == 13 {
            let mut pre = 0usize; for i in 0..j { pre = pre * 13 + es[i]; }
            let mut suf = 0usize; for i in (j + 1)..6 { suf = suf * 14 + es[i]; }
            return HAS13_OFF[j] + pre * POW14_REV[j] + suf;
        }
    }
    unreachable!()
}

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
            0 => {
                let mut nb = 0u64; let mut sc = 0u32;
                for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; }
                (nb, sc)
            }
            1 => {
                let mut nb = 0u64; let mut sc = 0u32;
                for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; }
                (nb, sc)
            }
            2 => {
                let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32;
                for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; }
                (transpose(nb), sc)
            }
            _ => {
                let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32;
                for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; }
                (transpose(nb), sc)
            }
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

fn gauge_sweep_s0(
    vals: &mut [Vec<f32>],
    target: &[Vec<f32>],
    omega: &[Vec<f32>],
    orbits: &[GaugeOrbit],
    rev: bool,
) {
    let iter: Vec<&GaugeOrbit> = if rev { orbits.iter().rev().collect() } else { orbits.iter().collect() };
    for orb in iter {
        let m = orb.m;
        let k_mem = orb.members.len();
        let n_assign = B14.pow(m as u32);
        let mem_info: Vec<(usize, Vec<usize>, Vec<usize>)> = orb.members.iter().map(|(pat, slots)| {
            let free: Vec<usize> = (0..6).filter(|s| !slots.contains(s)).collect();
            (*pat, slots.clone(), free)
        }).collect();
        let n_free = B14.pow((6 - m) as u32);
        let mut free_offs: Vec<Vec<usize>> = Vec::with_capacity(k_mem);
        for (_, _, free) in &mem_info {
            let mut fo = vec![0usize; n_free];
            for fi in 0..n_free {
                let mut rem = fi; let mut off = 0usize;
                for &fs in free { off += (rem % B14) * POW14[fs]; rem /= B14; }
                fo[fi] = off;
            }
            free_offs.push(fo);
        }
        let deltas: Vec<Vec<f32>> = (0..n_assign).into_par_iter().map(|ai| {
            let mut rem = ai;
            let mut asgn = [0usize; 6];
            for j in 0..m { asgn[j] = rem % B14; rem /= B14; }
            let mut sum_o = vec![0.0f64; k_mem];
            let mut sum_od = vec![0.0f64; k_mem];
            for mi in 0..k_mem {
                let (pat, ref slots, _) = mem_info[mi];
                let mut base_off = 0usize;
                for j in 0..m { base_off += asgn[j] * POW14[slots[j]]; }
                let vp = &vals[pat]; let tp = &target[pat]; let op = &omega[pat];
                let mut so = 0.0f64; let mut sod = 0.0f64;
                for &fo in &free_offs[mi] {
                    let idx = base_off + fo;
                    let o = unsafe { *op.get_unchecked(idx) } as f64;
                    so += o;
                    sod += o * (unsafe { *vp.get_unchecked(idx) - *tp.get_unchecked(idx) }) as f64;
                }
                sum_o[mi] = so; sum_od[mi] = sod;
            }
            let mut inv_sum = 0.0f64; let mut mu_num = 0.0f64;
            for mi in 0..k_mem {
                let inv = 1.0 / sum_o[mi].max(1e-12);
                inv_sum += inv;
                mu_num += sum_od[mi] * inv;
            }
            let lam = mu_num / inv_sum;
            let mut d = vec![0.0f32; k_mem];
            for mi in 0..k_mem { d[mi] = ((lam - sum_od[mi]) / sum_o[mi].max(1e-12)) as f32; }
            d
        }).collect();
        for mi in 0..k_mem {
            let (pat, ref slots, _) = mem_info[mi];
            let vp = &mut vals[pat];
            for ai in 0..n_assign {
                let d = deltas[ai][mi];
                if d.abs() < 1e-6 { continue; }
                let mut rem = ai; let mut base_off = 0usize;
                for j in 0..m { base_off += (rem % B14) * POW14[slots[j]]; rem /= B14; }
                for &fo in &free_offs[mi] {
                    unsafe { *vp.get_unchecked_mut(base_off + fo) += d; }
                }
            }
        }
    }
}

#[inline(always)]
fn eval_exact3_bf16(s0_le10: &[f32], s0_has13: &[f32], s1_exact: &[f32], b: u64) -> f32 {
    let me = max_exp_u64(b);
    let sb = syms(b);
    let mut acc = 0.0f32;
    for pat in 0..8 {
        let pt = &PATS[pat];
        let o0_10 = pat * N11;
        let o0_13 = pat * N_HAS13;
        let o1 = pat * N15;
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
            let v = if me < 14 && mx <= 10 {
                let k11 = es[0] + es[1]*POW11[1] + es[2]*POW11[2] + es[3]*POW11[3] + es[4]*POW11[4] + es[5]*POW11[5];
                unsafe { *s0_le10.get_unchecked(o0_10 + k11) }
            } else if me < 14 && mx == 13 {
                unsafe { *s0_has13.get_unchecked(o0_13 + pack_has13(es)) }
            } else {
                let k15 = es[0] + es[1]*POW15[1] + es[2]*POW15[2] + es[3]*POW15[3] + es[4]*POW15[4] + es[5]*POW15[5];
                unsafe { *s1_exact.get_unchecked(o1 + k15) }
            };
            acc += round_bf16(v * SCALE_INV) / SCALE_INV;
        }
    }
    acc
}

fn bench_05ply(label: &str, n_games: usize, tables: &Tables, s0_le10: &[f32], s0_has13: &[f32], s1_exact: &[f32]) {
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
                let q = (r as f32) + eval_exact3_bf16(s0_le10, s0_has13, s1_exact, nb);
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

fn read_f32(path: &str, len: usize) -> Result<Vec<f32>> {
    let mut f = File::open(path)?;
    let mut v = vec![0.0f32; len];
    let bytes = unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, len * 4) };
    f.read_exact(bytes)?;
    Ok(v)
}

fn main() -> Result<()> {
    let t0 = Instant::now();
    // Verify pack_has13 bijection count!
    assert_eq!(HAS13_OFF[5] + 13usize.pow(5), N_HAS13);
    let s0_orig = read_f32("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s0_b14.f32", 8 * N14)?;
    let s1_exact = read_f32("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ga_s1_b15.f32", 8 * N15)?;
    println!("Loaded exact GA tables in {:.1}s", t0.elapsed().as_secs_f64());

    let tables = Tables::new();
    let orbits = build_gauge_orbits();
    let sim: Vec<Vec<u64>> = (0..2000usize).into_par_iter().map(|gid| {
        let mut rng = 0x1234_5678_9ABC_DEF0u64 ^ ((gid as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        let mut out = Vec::new();
        loop {
            let mut best_d = 4usize; let mut best_q = f32::NEG_INFINITY; let mut best_nb = 0u64;
            for d in 0..4 {
                let (nb, r) = tables.mv(b, d);
                if nb == b { continue; }
                let me = max_exp_u64(nb);
                if me >= 14 { best_d = 4; break; }
                let sb = syms(nb); let mut v = 0.0f32;
                for pat in 0..8 {
                    let pt = &PATS[pat]; let o0 = pat * N14;
                    for s in 0..8 {
                        let bs = sb[s];
                        let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW14[1]
                            + (((bs>>(4*pt[2]))&0xF) as usize)*POW14[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW14[3]
                            + (((bs>>(4*pt[4]))&0xF) as usize)*POW14[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW14[5];
                        v += unsafe { *s0_orig.get_unchecked(o0 + k) };
                    }
                }
                let q = (r as f32) + v;
                if q > best_q { best_q = q; best_d = d; best_nb = nb; }
            }
            if best_d == 4 { break; }
            let me = max_exp_u64(best_nb);
            if me >= 11 || (wyrand(&mut rng) & 7) == 0 { out.push(best_nb); }
            b = spawn_tile(best_nb, &mut rng);
        }
        out
    }).collect();
    let mut cnt0: Vec<Vec<u32>> = (0..8).map(|_| vec![0u32; N14]).collect();
    cnt0.par_iter_mut().enumerate().for_each(|(p, cp)| {
        let pt = &PATS[p];
        for g in &sim { for &b in g {
            for bs in syms(b) {
                let k = (((bs>>(4*pt[0]))&0xF) as usize) + (((bs>>(4*pt[1]))&0xF) as usize)*POW14[1]
                    + (((bs>>(4*pt[2]))&0xF) as usize)*POW14[2] + (((bs>>(4*pt[3]))&0xF) as usize)*POW14[3]
                    + (((bs>>(4*pt[4]))&0xF) as usize)*POW14[4] + (((bs>>(4*pt[5]))&0xF) as usize)*POW14[5];
                unsafe { let ptr = cp.get_unchecked_mut(k); *ptr = ptr.saturating_add(1); }
            }
        }}
    });

    // Align S0 ONLY toward untouched exact S1 on mx == 11 || mx == 12!
    let mut s0_v: Vec<Vec<f32>> = (0..8).map(|p| s0_orig[p*N14..(p+1)*N14].to_vec()).collect();
    let omega0: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let mut o = vec![0.0f32; N14]; let mut i14 = 0;
        for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            let c0 = cnt0[p][i14];
            let bw = if c0 > 0 { (c0 as f32).sqrt() + 1.0 } else { 0.02 };
            o[i14] = if mx == 11 || mx == 12 { 500.0 * bw } else { bw };
            i14 += 1;
        }}}}}}
        o
    }).collect();
    let t0_v: Vec<Vec<f32>> = (0..8).into_par_iter().map(|p| {
        let mut v = vec![0.0f32; N14]; let mut i14 = 0;
        for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            if mx == 11 || mx == 12 {
                let k15 = e0 + e1*POW15[1] + e2*POW15[2] + e3*POW15[3] + e4*POW15[4] + e5*POW15[5];
                v[i14] = s1_exact[p * N15 + k15];
            }
            i14 += 1;
        }}}}}}
        v
    }).collect();

    for round in 1..=3usize {
        let tr = Instant::now();
        gauge_sweep_s0(&mut s0_v, &t0_v, &omega0, &orbits, round % 2 == 0);
        println!("  S0->S1(mx=11,12) gauge round {round}/3 ({:.1}s)", tr.elapsed().as_secs_f64());
    }

    let mut s0_le10 = vec![0.0f32; 8 * N11];
    let mut s0_has13 = vec![0.0f32; 8 * N_HAS13];
    for p in 0..8 {
        let o0_10 = p * N11;
        let o0_13 = p * N_HAS13;
        let mut i14 = 0;
        for e5 in 0..B14 { for e4 in 0..B14 { for e3 in 0..B14 { for e2 in 0..B14 { for e1 in 0..B14 { for e0 in 0..B14 {
            let mx = e0.max(e1).max(e2).max(e3).max(e4).max(e5);
            if mx <= 10 {
                let k11 = e0 + e1*POW11[1] + e2*POW11[2] + e3*POW11[3] + e4*POW11[4] + e5*POW11[5];
                s0_le10[o0_10 + k11] = s0_v[p][i14];
            } else if mx == 13 {
                s0_has13[o0_13 + pack_has13([e0, e1, e2, e3, e4, e5])] = s0_v[p][i14];
            }
            i14 += 1;
        }}}}}}
    }

    bench_05ply("VAR2-EXACT-3 0.5-PLY BF16 (256g)", 256, &tables, &s0_le10, &s0_has13, &s1_exact);

    let p0 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ex3_s0_le10.f32");
    let p1 = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/combo_ex3_s0_has13.f32");
    for (path, slice) in [(&p0, &s0_le10), (&p1, &s0_has13)] {
        let mut fh = BufWriter::with_capacity(8*1024*1024, File::create(path)?);
        fh.write_all(unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, slice.len() * 4) })?;
        fh.flush()?;
    }
    println!("Saved ex3 checkpoints!");
    Ok(())
}
