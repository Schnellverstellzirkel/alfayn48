//! distill_sngp: 16-Thread Hogwild Advantage-Weighted Kaczmarz Distiller for SymNGP-v2's
//! 8-stage `lin6` (8 * 2^23) + `lin_r24` (2^22) tables from `out/f94_boards.bin` + live
//! `weights/combo_w64.i16` trajectories (with exact merge-invariant potential Phi(a) + V(a))!
//!
//! 8-stage D4-invariant split (matches alfayn2/sym_ngp_v2.py & kernels/dag_player.cu BIT-FOR-BIT):
//!   - `sum_stage = (max_e >= 13) + (max_e >= 14) + (max_e >= 14 && tsum >= 24576)` in `0..3`
//!   - `lin_stage = sum_stage * 2 + (empty_cnt <= 4)` in `0..7`
//!   - EVEN stages (0,2,4,6: `emp >= 5`): trained on AFTERSTATES `nb_d` with move-advantage Kaczmarz
//!     (100% in-distribution for `play_omega` `depth == 0` fast open path!)
//!   - ODD stages (1,3,5,7: `emp <= 4`): trained on PLAYER-TURN STATES `b` (including `emp == 0..4`!)
//!     with `V_player(b) = max_d F(mv(b, d))` + tight-spawn sibling advantage Kaczmarz
//!     (100% in-distribution for `play_omega` `depth >= 1` Quotient-DAG leaves & VHT2 boundary!)
//!
//! Usage: distill_sngp --f94 out/f94_boards.bin --combo weights/combo_w64.i16 \
//!                     --out /mnt/steamlibrary/alfayn_rg/checkpoints/distill_lin.bin \
//!                     [--combo-games 1200] [--epochs 18] [--lr 0.25]

use anyhow::{ensure, Context, Result};
use g2048::board::*;
use rayon::prelude::*;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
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

// MUST match alfayn2/sym_ngp_v2.py & kernels/dag_player.cu BIT-FOR-BIT!
const PRIMES_8: [u64; 8] = [
    1654435761,
    1246822519,
    1166489917,
    668265263,
    374761393,
    1597334677,
    1971215073,
    982451653,
];
const PRIME_R24: u64 = 1794246731;

const LIN_BITS: usize = 23;
const LIN_SIZE: usize = 1 << LIN_BITS;
const LIN_SUB: usize = LIN_SIZE >> 3; // 2^20 per stage
const LIN_SMASK: u64 = (LIN_SUB - 1) as u64;

const R24_BITS: usize = 22;
const R24_SIZE: usize = 1 << R24_BITS;
const R24_SUB: usize = R24_SIZE >> 3; // 2^19 per stage
const R24_SMASK: u64 = (R24_SUB - 1) as u64;

const PHI_LUT: [f32; 16] = [
    0.0,
    0.0,
    4.0,
    16.0,
    48.0,
    128.0,
    320.0,
    768.0,
    1792.0,
    4096.0,
    9216.0,
    20480.0,
    45056.0,
    98304.0,
    212992.0,
    458752.0,
];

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
fn board_info(b: u64) -> (f32, usize, u32, u32, u32) {
    let mut phi = 0.0f32;
    let mut max_e = 0u32;
    let mut emp = 0u32;
    let mut tsum = 0u32;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as u32;
        if e == 0 {
            emp += 1;
        } else {
            phi += PHI_LUT[e as usize];
            tsum += 1u32 << e;
            if e > max_e {
                max_e = e;
            }
        }
    }
    let sum_stage = (max_e >= 13) as usize
        + (max_e >= 14) as usize
        + ((max_e >= 14 && tsum >= 24576) as usize);
    let lin_stage = sum_stage * 2 + ((emp <= 4) as usize);
    (phi, lin_stage, max_e, tsum, emp)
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

#[inline(always)]
fn f_to_logit(f_score: f32) -> f32 {
    ((f_score - 300_000.0) / 60_000.0).clamp(-14.0, 5.5)
}

#[inline(always)]
fn eval_lin(
    b: u64,
    st: usize,
    w6: &[AtomicU32],
    w24: &[AtomicU32],
    idx6: &mut [usize; 64],
    idx24: &mut [usize; 8],
) -> f32 {
    let st6_off = st * LIN_SUB;
    let st24_off = st * R24_SUB;
    let s = syms(b);
    let mut acc6 = 0f32;
    let mut acc24 = 0f32;
    let mut c = 0usize;
    for (si, &x) in s.iter().enumerate() {
        for p in 0..8 {
            let pt = &PATS[p];
            let k6 = ((x >> (4 * pt[0])) & 0xF)
                | (((x >> (4 * pt[1])) & 0xF) << 4)
                | (((x >> (4 * pt[2])) & 0xF) << 8)
                | (((x >> (4 * pt[3])) & 0xF) << 12)
                | (((x >> (4 * pt[4])) & 0xF) << 16)
                | (((x >> (4 * pt[5])) & 0xF) << 20);
            let h6 = (k6.wrapping_mul(PRIMES_8[p])) ^ (k6 >> 11);
            let pos = p * LIN_SIZE + st6_off + ((h6 & LIN_SMASK) as usize);
            idx6[c] = pos;
            c += 1;
            acc6 += f32::from_bits(unsafe { w6.get_unchecked(pos) }.load(Ordering::Relaxed));
        }
        let k24 = x & 0xFFFF_FFFF;
        let h24 = (k24.wrapping_mul(PRIME_R24)) ^ (k24 >> 13);
        let p24 = st24_off + ((h24 & R24_SMASK) as usize);
        idx24[si] = p24;
        acc24 += f32::from_bits(unsafe { w24.get_unchecked(p24) }.load(Ordering::Relaxed));
    }
    (acc6 + acc24) * 0.125
}

#[inline(always)]
fn apply_lin(
    idx6: &[usize; 64],
    idx24: &[usize; 8],
    d6: f32,
    d24: f32,
    w6: &[AtomicU32],
    w24: &[AtomicU32],
) {
    for &pos in idx6 {
        atomic_add_f32(unsafe { w6.get_unchecked(pos) }, d6);
    }
    if d24 != 0.0 {
        for &pos in idx24 {
            atomic_add_f32(unsafe { w24.get_unchecked(pos) }, d24);
        }
    }
}

struct ComboW64 {
    w0: Vec<f32>,
    w1: Vec<f32>,
}

impl ComboW64 {
    fn load(path: &PathBuf) -> Result<Self> {
        let raw = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
        const OUT_SLOTS: usize = 1 << 18;
        const OUT_BYTES: usize = OUT_SLOTS * 8;
        const STAGE_LEN: usize = 8 * (1 << 24);
        ensure!(
            raw.len() == OUT_BYTES + 2 * STAGE_LEN * 2,
            "Unexpected combo_w64.i16 size {}",
            raw.len()
        );
        let mut w0 = vec![0.0f32; STAGE_LEN];
        let mut w1 = vec![0.0f32; STAGE_LEN];
        let i16_bytes = &raw[OUT_BYTES..];
        for i in 0..STAGE_LEN {
            let v0 = i16::from_le_bytes([i16_bytes[2 * i], i16_bytes[2 * i + 1]]);
            w0[i] = v0 as f32;
            let j = STAGE_LEN + i;
            let v1 = i16::from_le_bytes([i16_bytes[2 * j], i16_bytes[2 * j + 1]]);
            w1[i] = v1 as f32;
        }
        let mut n_out = 0usize;
        for i in 0..OUT_SLOTS {
            let e = u64::from_le_bytes(raw[i * 8..i * 8 + 8].try_into().unwrap());
            if e == 0 {
                continue;
            }
            let key = ((e & 0xFFFF_FFFF) - 1) as usize;
            let st = (key >> 27) & 0x1F;
            let p = (key >> 24) & 0x7;
            let idx = key & 0xFF_FFFF;
            let val = f32::from_bits((e >> 32) as u32);
            if st == 0 && p < 8 {
                w0[p * (1 << 24) + idx] = val;
                n_out += 1;
            } else if st == 1 && p < 8 {
                w1[p * (1 << 24) + idx] = val;
                n_out += 1;
            }
        }
        println!("Loaded combo_w64.i16 ({n_out} exact outliers)");
        Ok(Self { w0, w1 })
    }

    #[inline(always)]
    fn eval_after(&self, b: u64, max_e: u32) -> f32 {
        let w = if max_e >= 14 { &self.w1 } else { &self.w0 };
        let s = syms(b);
        let mut acc = 0.0f32;
        for &x in &s {
            for p in 0..8 {
                let pt = &PATS[p];
                let idx = (((x >> (4 * pt[0])) & 0xF)
                    | (((x >> (4 * pt[1])) & 0xF) << 4)
                    | (((x >> (4 * pt[2])) & 0xF) << 8)
                    | (((x >> (4 * pt[3])) & 0xF) << 12)
                    | (((x >> (4 * pt[4])) & 0xF) << 16)
                    | (((x >> (4 * pt[5])) & 0xF) << 20)) as usize;
                acc += unsafe { *w.get_unchecked(p * (1 << 24) + idx) };
            }
        }
        acc
    }

    #[inline(always)]
    fn eval_f_after(&self, nb: u64) -> (f32, usize, u32) {
        let (phi, lst, me, _tsum, emp) = board_info(nb);
        let v = self.eval_after(nb, me);
        (f_to_logit(phi + v), lst, emp)
    }

    #[inline(always)]
    fn eval_v_player(&self, b: u64, tables: &Tables) -> f32 {
        let mut best = f32::NEG_INFINITY;
        for d in 0..4 {
            let (nb, _) = tables.mv(b, d);
            if nb != b {
                let (y, _, _) = self.eval_f_after(nb);
                if y > best {
                    best = y;
                }
            }
        }
        if best.is_finite() { best } else { -14.0 }
    }
}

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    #[inline(always)]
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    #[inline(always)]
    fn spawn(&mut self, b: u64) -> u64 {
        let mut empties = [0usize; 16];
        let mut ne = 0usize;
        for i in 0..16 {
            if ((b >> (4 * i)) & 0xF) == 0 {
                empties[ne] = i;
                ne += 1;
            }
        }
        if ne == 0 {
            return b;
        }
        let r = self.next();
        let c = empties[(r as usize) % ne];
        let v = if ((r >> 16) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
        b | (v << (4 * c))
    }
}

/// Group of 1..4 states sharing the same decision/sibling context.
/// - `is_player == 0`: AFTERSTATE group (`nb[0..n]`, EVEN stages `emp >= 5`)
/// - `is_player == 1`: PLAYER-TURN group (`b[0..n]`, ODD stages `emp <= 4`)
#[derive(Clone, Copy)]
struct GroupRec {
    n: u8,
    is_player: u8,
    weight_x10: u8, // 10 = 1.0, 6 = 0.6
    _pad: u8,
    st: [u8; 4],
    b: [u64; 4],
    y: [f32; 4],
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut f94_path = PathBuf::from("out/f94_boards.bin");
    let mut combo_path = PathBuf::from("weights/combo_w64.i16");
    let mut out_path = PathBuf::from("/mnt/steamlibrary/alfayn_rg/checkpoints/distill_lin.bin");
    let mut combo_games: usize = 1200;
    let mut epochs: usize = 18;
    let mut lr0: f32 = 0.25;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--f94" => { i += 1; f94_path = PathBuf::from(&args[i]); }
            "--combo" => { i += 1; combo_path = PathBuf::from(&args[i]); }
            "--out" | "-o" => { i += 1; out_path = PathBuf::from(&args[i]); }
            "--combo-games" => { i += 1; combo_games = args[i].parse()?; }
            "--epochs" => { i += 1; epochs = args[i].parse()?; }
            "--lr" => { i += 1; lr0 = args[i].parse()?; }
            other => anyhow::bail!("Unknown arg: {other}"),
        }
        i += 1;
    }

    let t0 = Instant::now();
    let tables = Tables::new();
    let mut recs: Vec<GroupRec> = Vec::new();

    // 1. Unpack f94_boards.bin (5M expert boards labeled by 5.5 GB f94!)
    //    - Open afterstates (emp >= 5) -> EVEN stage group (move advantage)
    //    - Tight player-turn boards (emp <= 4) -> ODD stage record (V_player = max_d F(nb_d))
    if f94_path.is_file() {
        let raw = std::fs::read(&f94_path)?;
        ensure!(raw.len() % 24 == 0, "Invalid f94_boards.bin length");
        let n_b = raw.len() / 24;
        let f94_pairs: Vec<(Option<GroupRec>, Option<GroupRec>)> = (0..n_b)
            .into_par_iter()
            .map(|idx| {
                let off = idx * 24;
                let b = u64::from_le_bytes(raw[off..off + 8].try_into().unwrap());
                let (_, lst_b, _, _, emp_b) = board_info(b);

                let mut even_rec = GroupRec {
                    n: 0,
                    is_player: 0,
                    weight_x10: 10,
                    _pad: 0,
                    st: [0; 4],
                    b: [0; 4],
                    y: [0.0; 4],
                };
                let mut best_y = f32::NEG_INFINITY;
                for d in 0..4 {
                    let v = f32::from_le_bytes(raw[off + 8 + d * 4..off + 12 + d * 4].try_into().unwrap());
                    if v.is_finite() {
                        let (nb, _) = tables.mv(b, d);
                        if nb != b {
                            let (phi, lst, _, _, emp_nb) = board_info(nb);
                            let yl = f_to_logit(phi + v);
                            if yl > best_y {
                                best_y = yl;
                            }
                            if emp_nb >= 5 {
                                let k = even_rec.n as usize;
                                even_rec.b[k] = nb;
                                even_rec.st[k] = lst as u8;
                                even_rec.y[k] = yl;
                                even_rec.n += 1;
                            }
                        }
                    }
                }
                let r_even = if even_rec.n > 0 { Some(even_rec) } else { None };
                let r_odd = if emp_b <= 4 && best_y.is_finite() {
                    Some(GroupRec {
                        n: 1,
                        is_player: 1,
                        weight_x10: 12,
                        _pad: 0,
                        st: [lst_b as u8, 0, 0, 0],
                        b: [b, 0, 0, 0],
                        y: [best_y, 0.0, 0.0, 0.0],
                    })
                } else {
                    None
                };
                (r_even, r_odd)
            })
            .collect();
        let mut n_ev = 0usize;
        let mut n_od = 0usize;
        recs.reserve(f94_pairs.len() * 2);
        for (re, ro) in f94_pairs {
            if let Some(r) = re { recs.push(r); n_ev += 1; }
            if let Some(r) = ro { recs.push(r); n_od += 1; }
        }
        println!(
            "Unpacked f94 ({n_b} boards) -> {n_ev} EVEN afterstate groups + {n_od} ODD player-turn boards in {:.2}s",
            t0.elapsed().as_secs_f64()
        );
    }

    // 2. Roll out live combo_w64.i16 games (with 3.5% exploration + tight-spawn sibling groups!)
    if combo_games > 0 && combo_path.is_file() {
        let tc = Instant::now();
        let combo = ComboW64::load(&combo_path)?;
        let live_vecs: Vec<Vec<GroupRec>> = (0..combo_games)
            .into_par_iter()
            .map(|gi| {
                let mut rng = SplitMix64(
                    0xCAFE_BABE_0000_0001u64.wrapping_add((gi as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
                );
                let b0 = rng.spawn(0);
                let mut b = rng.spawn(b0);
                let mut out = Vec::with_capacity(4096);
                let mut ply = 0usize;
                loop {
                    let (_, lst_b, max_e_root, sum_root, emp_b) = board_info(b);
                    if max_e_root >= 15 || sum_root >= 28672 {
                        break;
                    }
                    let w10: u8 = if max_e_root >= 14 { 6 } else { 10 };

                    let mut nbs = [0u64; 4];
                    let mut ys = [0.0f32; 4];
                    let mut lsts = [0u8; 4];
                    let mut emps = [0u32; 4];
                    let mut nm = 0usize;
                    let mut best_k = 0usize;
                    let mut best_y = f32::NEG_INFINITY;

                    for d in 0..4 {
                        let (nb, _) = tables.mv(b, d);
                        if nb == b {
                            continue;
                        }
                        let (yl, lst, emp_nb) = combo.eval_f_after(nb);
                        nbs[nm] = nb;
                        ys[nm] = yl;
                        lsts[nm] = lst as u8;
                        emps[nm] = emp_nb;
                        if yl > best_y {
                            best_y = yl;
                            best_k = nm;
                        }
                        nm += 1;
                    }
                    if nm == 0 {
                        break;
                    }

                    // EVEN afterstates (emp >= 5)
                    let keep_open = (ply & 1) == 0 || max_e_root >= 12;
                    if keep_open {
                        let mut er = GroupRec {
                            n: 0,
                            is_player: 0,
                            weight_x10: w10,
                            _pad: 0,
                            st: [0; 4],
                            b: [0; 4],
                            y: [0.0; 4],
                        };
                        for k in 0..nm {
                            if emps[k] >= 5 {
                                let c = er.n as usize;
                                er.b[c] = nbs[k];
                                er.st[c] = lsts[k];
                                er.y[c] = ys[k];
                                er.n += 1;
                            }
                        }
                        if er.n > 0 {
                            out.push(er);
                        }
                    }

                    // ODD tight player-turn boards (emp <= 4) + 4-sibling spawn contrast (including emp == 0!)
                    if emp_b <= 4 {
                        // Sample up to 3 spawned siblings from best afterstate + root b itself
                        let mut pr = GroupRec {
                            n: 1,
                            is_player: 1,
                            weight_x10: w10,
                            _pad: 0,
                            st: [lst_b as u8, 0, 0, 0],
                            b: [b, 0, 0, 0],
                            y: [best_y, 0.0, 0.0, 0.0],
                        };
                        let ab = nbs[best_k];
                        let mut emp_cells = [0usize; 16];
                        let mut ne = 0usize;
                        for ci in 0..16 {
                            if ((ab >> (4 * ci)) & 0xF) == 0 {
                                emp_cells[ne] = ci;
                                ne += 1;
                            }
                        }
                        if ne > 0 && ne <= 5 {
                            for s_try in 0..3 {
                                let r = rng.next();
                                let cell = emp_cells[(r as usize) % ne];
                                let val = if s_try == 2 || ((r >> 16) & 0xFFFF) < 13107 { 2u64 } else { 1u64 };
                                let ch = ab | (val << (4 * cell));
                                let (_, lst_ch, _, _, emp_ch) = board_info(ch);
                                if emp_ch <= 4 {
                                    let y_ch = combo.eval_v_player(ch, &tables);
                                    let c = pr.n as usize;
                                    pr.b[c] = ch;
                                    pr.st[c] = lst_ch as u8;
                                    pr.y[c] = y_ch;
                                    pr.n += 1;
                                }
                            }
                        }
                        out.push(pr);
                    }

                    // 80% pure greedy expert trajectories (reach 28.6k!), 20% mild 0.5% recovery exploration!
                    let eps_permille: u64 = if (gi % 5) == 0 { 5 } else { 0 };
                    let pick = if eps_permille > 0 && (rng.next() % 1000) < eps_permille {
                        (rng.next() as usize) % nm
                    } else {
                        best_k
                    };
                    b = rng.spawn(nbs[pick]);
                    ply += 1;
                    if ply >= 16000 {
                        break;
                    }
                }
                out
            })
            .collect();
        let n_live: usize = live_vecs.iter().map(|v| v.len()).sum();
        recs.reserve(n_live);
        for v in live_vecs {
            recs.extend(v);
        }
        println!(
            "Rolled out {combo_games} live combo_w64 games -> {n_live} groups (total={}) in {:.2}s",
            recs.len(),
            tc.elapsed().as_secs_f64()
        );
    }

    // Print per-stage state counts
    let mut st_cnt = [0u64; 8];
    for r in &recs {
        for m in 0..(r.n as usize) {
            st_cnt[r.st[m] as usize] += 1;
        }
    }
    println!(
        "Stage state counts (even=open afterstate, odd=tight player-turn): {:?}",
        st_cnt
    );

    // 3. Allocate atomic lin6 (8 * 2^23) + lin_r24 (2^22)
    let w6: Vec<AtomicU32> = (0..(8 * LIN_SIZE)).map(|_| AtomicU32::new(0)).collect();
    let w24: Vec<AtomicU32> = (0..R24_SIZE).map(|_| AtomicU32::new(0)).collect();
    let n_recs = recs.len();

    // 4. Shuffled 16-Thread Sequential Hogwild Advantage-Weighted Kaczmarz (lin6 ONLY; lin_r24 stays 0 to avoid 8-tuple hash noise!)
    for ep in 0..epochs {
        let ep_t0 = Instant::now();
        let lr = lr0 * (0.82f32).powi(ep as i32);
        // Exact Kaczmarz normalization for lin6 alone:
        //   pred = 0.125 * sum_{64} w6 -> delta_pred = 8.0 * d6 -> s6_base = lr * 0.125
        let s6_base = lr * 0.125;
        let s24_base = 0.0f32;

        // Per-epoch coprime bijection over [0, n_recs) so f94 & combo_w64 interleave cleanly every epoch
        let mut stride = (n_recs / 3 + 10007 * (ep + 1)) % n_recs.max(1);
        if stride < 2 { stride = 3; }
        while n_recs > 1 && gcd(stride, n_recs) != 1 {
            stride = (stride + 1) % n_recs;
            if stride == 0 { stride = 1; }
        }
        let shift = (ep.wrapping_mul(1_000_003)) % n_recs.max(1);

        let (sq_ev, sq_od, top1_ok, tot_ev_g, tot_ev_m, tot_od_m) = (0..n_recs)
            .into_par_iter()
            .fold(
                || (0f64, 0f64, 0u64, 0u64, 0u64, 0u64),
                |(mut sev, mut sod, mut ok, mut tev_g, mut tev_m, mut tod_m), ii| {
                    let ri = (ii.wrapping_mul(stride) + shift) % n_recs;
                    let rec = unsafe { recs.get_unchecked(ri) };
                    let n = rec.n as usize;
                    let wf = (rec.weight_x10 as f32) * 0.1;
                    let s6_scale = s6_base * wf;
                    let s24_scale = s24_base * wf;

                    let mut idx6 = [[0usize; 64]; 4];
                    let mut idx24 = [[0usize; 8]; 4];
                    let mut preds = [0f32; 4];
                    let mut best_t = 0usize;
                    let mut best_p = 0usize;
                    let mut best_ty = f32::NEG_INFINITY;
                    let mut best_py = f32::NEG_INFINITY;
                    let mut mean_t = 0f32;
                    let mut mean_p = 0f32;

                    for m in 0..n {
                        let pred = eval_lin(
                            rec.b[m],
                            rec.st[m] as usize,
                            &w6,
                            &w24,
                            &mut idx6[m],
                            &mut idx24[m],
                        );
                        preds[m] = pred;
                        if rec.y[m] > best_ty { best_ty = rec.y[m]; best_t = m; }
                        if pred > best_py { best_py = pred; best_p = m; }
                        mean_t += rec.y[m];
                        mean_p += pred;
                    }
                    mean_t /= n as f32;
                    mean_p /= n as f32;

                    if rec.is_player == 0 {
                        if n >= 2 {
                            if best_t == best_p { ok += 1; }
                            tev_g += 1;
                        }
                        tev_m += n as u64;
                        for m in 0..n {
                            let err_abs = rec.y[m] - preds[m];
                            let err_adv = if n >= 2 { (rec.y[m] - mean_t) - (preds[m] - mean_p) } else { 0.0 };
                            let eff = (0.35 * err_abs + 1.0 * err_adv).clamp(-6.0, 6.0);
                            apply_lin(&idx6[m], &idx24[m], s6_scale * eff, s24_scale * eff, &w6, &w24);
                            sev += (err_abs as f64) * (err_abs as f64);
                        }
                    } else {
                        tod_m += n as u64;
                        for m in 0..n {
                            let err_abs = rec.y[m] - preds[m];
                            let err_adv = if n >= 2 { (rec.y[m] - mean_t) - (preds[m] - mean_p) } else { 0.0 };
                            let eff = if n >= 2 {
                                (0.50 * err_abs + 0.80 * err_adv).clamp(-6.0, 6.0)
                            } else {
                                (0.90 * err_abs).clamp(-6.0, 6.0)
                            };
                            apply_lin(&idx6[m], &idx24[m], s6_scale * eff, s24_scale * eff, &w6, &w24);
                            sod += (err_abs as f64) * (err_abs as f64);
                        }
                    }
                    (sev, sod, ok, tev_g, tev_m, tod_m)
                },
            )
            .reduce(
                || (0f64, 0f64, 0u64, 0u64, 0u64, 0u64),
                |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3, a.4 + b.4, a.5 + b.5),
            );

        let rmse_ev = (sq_ev / (tot_ev_m.max(1) as f64)).sqrt();
        let rmse_od = (sq_od / (tot_od_m.max(1) as f64)).sqrt();
        println!(
            "Epoch {:2}/{epochs}: EVEN top1={:.2}% RMSE={:.4} ({:.0}pts) | ODD RMSE={:.4} ({:.0}pts) | lr={:.3} | {:.2}s",
            ep + 1,
            100.0 * (top1_ok as f64) / (tot_ev_g.max(1) as f64),
            rmse_ev,
            rmse_ev * 60_000.0,
            rmse_od,
            rmse_od * 60_000.0,
            lr,
            ep_t0.elapsed().as_secs_f64()
        );
    }

    if let Some(par) = out_path.parent() {
        std::fs::create_dir_all(par)?;
    }
    let mut fh = BufWriter::with_capacity(8 * 1024 * 1024, File::create(&out_path)?);
    let out6: Vec<f32> = w6.into_par_iter().map(|a| f32::from_bits(a.into_inner())).collect();
    let out24: Vec<f32> = w24.into_par_iter().map(|a| f32::from_bits(a.into_inner())).collect();
    let b6 = unsafe { std::slice::from_raw_parts(out6.as_ptr() as *const u8, out6.len() * 4) };
    let b24 = unsafe { std::slice::from_raw_parts(out24.as_ptr() as *const u8, out24.len() * 4) };
    fh.write_all(b6)?;
    fh.write_all(b24)?;
    fh.flush()?;
    println!(
        "Saved {} ({:.2} MB) in {:.2}s",
        out_path.display(),
        (b6.len() + b24.len()) as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
