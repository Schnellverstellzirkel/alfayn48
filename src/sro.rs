//! Shared M2-M6 Syndrome Oracle (`SRO1`/`SROB`), Frontier Table (`VHT2`),
//! D4 Canonicalization, and Pure-ALU `base_policy_d0` primitives.
//!
//! Bit-identical counterparts live in `kernels/sro_common.cuh` and binary schemas
//! match `tests/e2e/binary_codecs.py` (`IC-2`, `IC-3`, `IC-4`, `IC-M2-1`).

use crate::blkt::fsym;
use crate::board::transpose;
use anyhow::{bail, ensure, Context, Result};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;

pub use crate::anon_atlas::{
    decode_quad_f32, decode_quad_log_f32, decode_quad_u8, encode_quad_u8,
};

pub const MAGIC_SRO1: u32 = 0x314F_5253; // "SRO1" LE
pub const MAGIC_SROB: u32 = 0x424F_5253; // "SROB" LE
pub const SROB_VERSION: u32 = 1;
pub const SROB_FLAGS: u32 = 0;

pub const SRO_KIND_RUNG: u32 = 0;
pub const SRO_KIND_ZIPPER: u32 = 1;
pub const SRO_KIND_CARRY: u32 = 2;
pub const SRO_KIND_WAVEGUIDE: u32 = 3;

pub const MAGIC_VHT2: u32 = 0x3254_4856; // "VHT2" LE
pub const VHT2_VERSION: u32 = 1;
pub const VHT2_L_FLOOR_X100: i32 = -3000;
pub const VHT2_L_FLOOR: f32 = -30.0;

pub const SRO_START_SALT: u64 = 0x9E37_79B9_7F4A_7C15;
pub const SRO_COEF_SALT: u64 = 0xBF58_476D_1CE4_E5B9;
pub const SRO_TAG_SALT: u64 = 0x94D0_49BB_1331_11EB;

pub const SRO1_HEADER_BYTES: usize = 40;
pub const SROB_HEADER_BYTES: usize = 16;
pub const SROB_ENTRY_BYTES: usize = 32;
pub const VHT2_HEADER_BYTES: usize = 32;

/// Forward direction map: `FWD_DIR[k][d_orig] = d_canon` such that
/// `fsym(move(b, d_orig), k) == move(fsym(b, k), FWD_DIR[k][d_orig])`.
pub const FWD_DIR: [[u8; 4]; 8] = [
    [0, 1, 2, 3], // k=0: id
    [1, 0, 2, 3], // k=1: flip_h
    [0, 1, 3, 2], // k=2: flip_v
    [1, 0, 3, 2], // k=3: flip_h + flip_v (180 deg)
    [2, 3, 0, 1], // k=4: transpose
    [2, 3, 1, 0], // k=5: transpose + flip_h (non-self-inverse)
    [3, 2, 0, 1], // k=6: transpose + flip_v (non-self-inverse)
    [3, 2, 1, 0], // k=7: transpose + flip_h + flip_v
];

/// Inverse direction map: `INV_DIR[k][d_canon] = d_orig` such that
/// `fsym(move(b, INV_DIR[k][d_canon]), k) == move(fsym(b, k), d_canon)`.
pub const INV_DIR: [[u8; 4]; 8] = [
    [0, 1, 2, 3], // k=0
    [1, 0, 2, 3], // k=1
    [0, 1, 3, 2], // k=2
    [1, 0, 3, 2], // k=3
    [2, 3, 0, 1], // k=4
    [3, 2, 0, 1], // k=5 (inverse of FWD_DIR[5])
    [2, 3, 1, 0], // k=6 (inverse of FWD_DIR[6])
    [3, 2, 1, 0], // k=7
];

/// Standard SplitMix64 finalizer (shifts 30, 27, 31) matching `kernels/sro_common.cuh` and `oracle_2048.py`.
#[inline(always)]
pub const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Canonicalize `b` under D4 (`min_{k in 0..8} fsym(b, k)`), returning `(canonical_board, best_k)`.
/// Ties break by lowest `k`.
#[inline(always)]
pub fn canon_board_with_k(b: u64) -> (u64, u8) {
    let mut cb = fsym(b, 0);
    let mut best_k = 0u8;
    for k in 1..8usize {
        let img = fsym(b, k);
        if img < cb {
            cb = img;
            best_k = k as u8;
        }
    }
    (cb, best_k)
}

/// Canonicalize `b` under D4 (`min_{k in 0..8} fsym(b, k)`).
#[inline(always)]
pub fn canon_board(b: u64) -> u64 {
    canon_board_with_k(b).0
}

/// Map a canonical move direction `d_canon in 0..4` back to original board direction via `INV_DIR`.
#[inline(always)]
pub const fn map_dir_to_orig(best_k: u8, d_canon: u8) -> u8 {
    if d_canon >= 4 || best_k >= 8 {
        0xFF
    } else {
        INV_DIR[best_k as usize][d_canon as usize]
    }
}

/// Map an original move direction `d_orig in 0..4` to canonical board direction via `FWD_DIR`.
#[inline(always)]
pub const fn map_dir_to_canon(best_k: u8, d_orig: u8) -> u8 {
    if d_orig >= 4 || best_k >= 8 {
        0xFF
    } else {
        FWD_DIR[best_k as usize][d_orig as usize]
    }
}

/// Map a 4-bit canonical move mask back to original move mask via `INV_DIR`.
#[inline(always)]
pub const fn map_mask_to_orig(best_k: u8, cmask: u8) -> u8 {
    if best_k >= 8 {
        return 0;
    }
    let mut out = 0u8;
    let mut cd = 0usize;
    while cd < 4 {
        if ((cmask >> cd) & 1) != 0 {
            out |= 1u8 << INV_DIR[best_k as usize][cd];
        }
        cd += 1;
    }
    out
}

/// Map an original 4-bit move mask onto canonical space via `FWD_DIR`.
#[inline(always)]
pub const fn map_mask_to_canon(best_k: u8, omask: u8) -> u8 {
    if best_k >= 8 {
        return 0;
    }
    let mut out = 0u8;
    let mut d = 0usize;
    while d < 4 {
        if ((omask >> d) & 1) != 0 {
            out |= 1u8 << FWD_DIR[best_k as usize][d];
        }
        d += 1;
    }
    out
}

/// Zipper bridge ID packing `(m << 8) | (dup_exp & 0xFF)` shared across M2B/M2C/M6.
#[inline(always)]
pub const fn zipper_id(m: u32, dup_exp: u32) -> u32 {
    (m << 8) | (dup_exp & 0xFF)
}

#[inline(always)]
const fn rev_row_alu(r: u16) -> u16 {
    (r >> 12) | ((r >> 4) & 0x00F0) | ((r << 4) & 0x0F00) | (r << 12)
}

/// Pure-ALU row left slide (`c != 15`, matching `src/board.rs::slide_left` and `kernels/board.cuh::slide_left_alu`).
#[inline(always)]
pub fn slide_left_alu(row: u16) -> (u16, u32) {
    let mut out = 0u16;
    let mut n = 0u32;
    let mut score = 0u32;
    let mut pending = 0u32;
    for i in 0..4 {
        let c = ((row >> (4 * i)) & 0xF) as u32;
        if c == 0 {
            continue;
        }
        if pending != 0 && pending == c && c != 15 {
            out |= ((c + 1) as u16) << (4 * n);
            n += 1;
            score += 1u32 << (c + 1);
            pending = 0;
        } else {
            if pending != 0 {
                out |= (pending as u16) << (4 * n);
                n += 1;
            }
            pending = c;
        }
    }
    if pending != 0 {
        out |= (pending as u16) << (4 * n);
    }
    (out, score)
}

/// Pure-ALU full-board move (`dir in 0..4`: `0=LEFT, 1=RIGHT, 2=UP, 3=DOWN`).
#[inline(always)]
pub fn move_board_alu(b: u64, dir: u8) -> (u64, u32) {
    let t = if dir >= 2 { transpose(b) } else { b };
    let mut r = 0u64;
    let mut score = 0u32;
    for i in 0..4 {
        let row = ((t >> (16 * i)) & 0xFFFF) as u16;
        let (nr, sc) = if (dir & 1) != 0 {
            let (sl, sc) = slide_left_alu(rev_row_alu(row));
            (rev_row_alu(sl), sc)
        } else {
            slide_left_alu(row)
        };
        score += sc;
        r |= (nr as u64) << (16 * i);
    }
    (if dir >= 2 { transpose(r) } else { r }, score)
}

/// Map an original move mask onto `canon_board(b)` via exact afterstate matching.
pub fn canon_move_mask(b: u64, orig_mask: u8) -> u8 {
    let (cb, best_k) = canon_board_with_k(b);
    let mut orig_after = [0u64; 4];
    let mut n_orig = 0usize;
    for d in 0..4u8 {
        if ((orig_mask >> d) & 1) != 0 {
            let (nb, _) = move_board_alu(b, d);
            if nb != b {
                orig_after[n_orig] = fsym(nb, best_k as usize);
                n_orig += 1;
            }
        }
    }
    let mut cmask = 0u8;
    for cd in 0..4u8 {
        let (cnb, _) = move_board_alu(cb, cd);
        if cnb != cb && orig_after[..n_orig].contains(&cnb) {
            cmask |= 1u8 << cd;
        }
    }
    cmask
}

/// Map a canonical move mask back onto original board `b` via exact afterstate matching.
pub fn map_move_mask_from_canon(b: u64, cmask: u8) -> u8 {
    let (cb, best_k) = canon_board_with_k(b);
    let mut canon_after = [0u64; 4];
    let mut n_canon = 0usize;
    for cd in 0..4u8 {
        if ((cmask >> cd) & 1) != 0 {
            let (cnb, _) = move_board_alu(cb, cd);
            if cnb != cb {
                canon_after[n_canon] = cnb;
                n_canon += 1;
            }
        }
    }
    let mut omask = 0u8;
    for d in 0..4u8 {
        let (nb, _) = move_board_alu(b, d);
        if nb != b {
            let ta = fsym(nb, best_k as usize);
            if canon_after[..n_canon].contains(&ta) {
                omask |= 1u8 << d;
            }
        }
    }
    omask
}

/// Pure-ALU `i64` 1-ply afterstate evaluator (D4-invariant, overflow-free, bit-identical to GPU).
#[inline]
pub fn eval_afterstate_d0_i64(nb: u64, merge_sc: u32) -> i64 {
    let mut e = [0u32; 16];
    let mut v = [0i64; 16];
    let mut emp = 0i64;
    for i in 0..16 {
        let ei = ((nb >> (4 * i)) & 0xF) as u32;
        e[i] = ei;
        if ei == 0 {
            emp += 1;
            v[i] = 0;
        } else {
            v[i] = 1i64 << ei;
        }
    }

    let mut f = [0i64; 4];
    let mut b = [0i64; 4];
    for r in 0..4 {
        let base = 4 * r;
        f[r] = 8 * v[base] + 4 * v[base + 1] + 2 * v[base + 2] + v[base + 3];
        b[r] = v[base] + 2 * v[base + 1] + 4 * v[base + 2] + 8 * v[base + 3];
    }
    let g0 = 8 * f[0] + 4 * f[1] + 2 * f[2] + f[3];
    let g1 = 8 * b[0] + 4 * b[1] + 2 * b[2] + b[3];
    let g2 = f[0] + 2 * f[1] + 4 * f[2] + 8 * f[3];
    let g3 = b[0] + 2 * b[1] + 4 * b[2] + 8 * b[3];
    let grad = g0.max(g1).max(g2.max(g3));

    let mut merges = 0i64;
    let mut mono = 0i64;

    // 4 rows
    for r in 0..4 {
        let base = 4 * r;
        let mut prev = 0u32;
        let mut cnt = 0i64;
        for k in 0..4 {
            let ei = e[base + k];
            if ei == 0 {
                continue;
            }
            if prev == ei && ei != 15 {
                cnt += 1;
            } else if cnt > 0 {
                merges += 1 + cnt;
                cnt = 0;
            }
            prev = ei;
        }
        if cnt > 0 {
            merges += 1 + cnt;
        }

        let mut ml = 0i64;
        let mut mr = 0i64;
        for k in 0..3 {
            let va = v[base + k];
            let vb = v[base + k + 1];
            if va > vb {
                ml += va - vb;
            } else {
                mr += vb - va;
            }
        }
        mono += ml.min(mr);
    }

    // 4 columns
    for c in 0..4 {
        let mut prev = 0u32;
        let mut cnt = 0i64;
        for k in 0..4 {
            let ei = e[4 * k + c];
            if ei == 0 {
                continue;
            }
            if prev == ei && ei != 15 {
                cnt += 1;
            } else if cnt > 0 {
                merges += 1 + cnt;
                cnt = 0;
            }
            prev = ei;
        }
        if cnt > 0 {
            merges += 1 + cnt;
        }

        let mut ml = 0i64;
        let mut mr = 0i64;
        for k in 0..3 {
            let va = v[4 * k + c];
            let vb = v[4 * (k + 1) + c];
            if va > vb {
                ml += va - vb;
            } else {
                mr += vb - va;
            }
        }
        mono += ml.min(mr);
    }

    grad + 4096 * emp + 1024 * merges - 6 * mono + 8 * (merge_sc as i64)
}

/// Deterministic pure-ALU 1-ply policy evaluated on canonical board `cb`.
/// Returns `0..=3` (`LEFT, RIGHT, UP, DOWN`), breaking ties by lowest `d`, or `0xFF` if terminal.
#[inline]
pub fn base_policy_d0(cb: u64) -> u8 {
    let mut best_val = i64::MIN;
    let mut best_d = 0xFFu8;
    for d in 0..4u8 {
        let (nb, sc) = move_board_alu(cb, d);
        if nb == cb {
            continue;
        }
        let val = eval_afterstate_d0_i64(nb, sc);
        if best_d == 0xFF || val > best_val {
            best_val = val;
            best_d = d;
        }
    }
    best_d
}

/// Deterministic pure-ALU 1-ply policy on an arbitrary board `b` (canonicalizes first, then maps back).
#[inline]
pub fn base_policy_d0_board(b: u64) -> u8 {
    let (cb, best_k) = canon_board_with_k(b);
    let cd = base_policy_d0(cb);
    if cd == 0xFF {
        0xFF
    } else {
        map_dir_to_orig(best_k, cd)
    }
}

// ---------------------------------------------------------------------------
// Banded-Ribbon Query & Solver Helpers (IC-3)
// ---------------------------------------------------------------------------

#[inline(always)]
pub fn ribbon_start_row(cb: u64, seed: u64, l_blocks: u64) -> u64 {
    let m_rows = l_blocks * 64;
    let h_s = mix64(cb ^ seed ^ SRO_START_SALT);
    (((h_s >> 32) as u128 * (m_rows - 63) as u128) >> 32) as u64
}

#[inline(always)]
pub const fn ribbon_coef(cb: u64, seed: u64) -> u64 {
    mix64(cb ^ seed ^ SRO_COEF_SALT) | 1u64
}

#[inline(always)]
pub const fn sro_tag5(cb: u64, seed_l1: u64) -> u8 {
    (mix64(cb ^ seed_l1 ^ SRO_TAG_SALT) & 0x1F) as u8
}

/// Query a `bits`-wide (`bits <= 8`) 64-wide Banded-Ribbon payload (`words` len == `l_blocks * bits`).
#[inline]
pub fn ribbon_query_u8(cb: u64, seed: u64, l_blocks: u64, words: &[u64], bits: usize) -> u8 {
    if l_blocks == 0 || bits == 0 {
        return 0;
    }
    debug_assert!(bits <= 8);
    debug_assert_eq!(words.len(), (l_blocks as usize) * bits);
    let s = ribbon_start_row(cb, seed, l_blocks);
    let c = ribbon_coef(cb, seed);
    let blk = (s >> 6) as usize;
    let sh = (s & 63) as u32;
    let mut out = 0u8;
    for bit in 0..bits {
        let w0 = words[blk * bits + bit];
        let z = if sh == 0 {
            w0
        } else {
            (w0 >> sh) | (words[(blk + 1) * bits + bit] << (64 - sh))
        };
        let parity = ((c & z).count_ones() & 1) as u8;
        out |= parity << bit;
    }
    out
}

/// Solve a small 64-wide Banded-Ribbon GF(2) linear system for `(cb, value)` pairs (`bits in 1..=8`).
/// Returns `Ok(None)` if a linear dependency conflict occurs for the given `seed`.
pub fn solve_banded_ribbon_u8(
    entries: &[(u64, u8)],
    l_blocks: u64,
    seed: u64,
    bits: usize,
) -> Result<Option<Vec<u64>>> {
    ensure!(bits >= 1 && bits <= 8, "Ribbon bits must be in 1..=8, got {bits}");
    if l_blocks == 0 {
        ensure!(
            entries.is_empty(),
            "l_blocks=0 cannot store {} Ribbon entries",
            entries.len()
        );
        return Ok(Some(Vec::new()));
    }
    let m_rows = (l_blocks as usize)
        .checked_mul(64)
        .context("m_rows overflow")?;
    let val_mask = ((1u16 << bits) - 1) as u8;

    let mut occupied = vec![false; m_rows];
    let mut pivot_c = vec![0u64; m_rows];
    let mut pivot_rhs = vec![0u8; m_rows];

    for &(cb, val) in entries {
        let mut col = ribbon_start_row(cb, seed, l_blocks) as usize;
        let mut mask = ribbon_coef(cb, seed);
        let mut rhs = val & val_mask;
        loop {
            if !occupied[col] {
                occupied[col] = true;
                pivot_c[col] = mask;
                pivot_rhs[col] = rhs;
                break;
            }
            mask ^= pivot_c[col];
            rhs ^= pivot_rhs[col];
            if mask == 0 {
                if rhs != 0 {
                    return Ok(None);
                }
                break;
            }
            let tz = mask.trailing_zeros() as usize;
            mask >>= tz;
            col += tz;
        }
    }

    let mut sol = vec![0u8; m_rows];
    for col in (0..m_rows).rev() {
        if !occupied[col] {
            continue;
        }
        let mut acc = pivot_rhs[col];
        let mut rest = pivot_c[col] >> 1;
        let mut off = 1usize;
        while rest != 0 {
            let tz = rest.trailing_zeros() as usize;
            off += tz;
            acc ^= sol[col + off];
            rest >>= tz + 1;
            off += 1;
        }
        sol[col] = acc;
    }

    let mut words = vec![0u64; (l_blocks as usize) * bits];
    for blk in 0..(l_blocks as usize) {
        let base = blk * 64;
        for bit in 0..bits {
            let mut w = 0u64;
            for j in 0..64 {
                if ((sol[base + j] >> bit) & 1) != 0 {
                    w |= 1u64 << j;
                }
            }
            words[blk * bits + bit] = w;
        }
    }
    Ok(Some(words))
}

/// Build an `Sro1Chunk` from `(cb, optimal_cmask4)` items using `base_policy_d0` + `F1` (5-bit) + `R2` (2-bit).
/// Picks `l1_blocks` and `l2_blocks` with slack and retries seeds deterministically until solvable.
pub fn build_sro1_chunk(rung_id: u32, states: &[(u64, u8)], min_blocks: u64) -> Result<Sro1Chunk> {
    let mut f1_items: Vec<(u64, u8)> = Vec::new();
    let mut r2_items: Vec<(u64, u8)> = Vec::new();
    let mut non_blunders: Vec<u64> = Vec::new();

    for &(cb, cmask4) in states {
        ensure!(
            (1..=15).contains(&cmask4),
            "invalid cmask4={cmask4} for cb=0x{cb:016x}"
        );
        let d0 = base_policy_d0(cb);
        if d0 == 0xFF {
            continue;
        }
        if ((cmask4 >> d0) & 1) != 0 {
            non_blunders.push(cb);
        } else {
            let best_cd = cmask4.trailing_zeros() as u8;
            let delta = (best_cd.wrapping_sub(d0)) & 3;
            r2_items.push((cb, delta));
        }
    }

    let base_l1 = if f1_items.is_empty() && r2_items.is_empty() {
        min_blocks
    } else {
        (((r2_items.len() as u64) * 5 / 4 + 63) / 64).max(min_blocks)
    };

    let mut seed_l1 = 0x1234_5678_9ABC_DEF0u64 ^ (rung_id as u64);
    let mut f1_words = Vec::new();
    let mut l1_blocks = base_l1;

    if l1_blocks > 0 {
        'f1_retry: for attempt in 0..64u64 {
            let s1 = mix64(seed_l1.wrapping_add(attempt));
            f1_items.clear();
            for &(cb, _) in &r2_items {
                f1_items.push((cb, sro_tag5(cb, s1)));
            }
            if let Some(w) = solve_banded_ribbon_u8(&f1_items, l1_blocks, s1, 5)? {
                seed_l1 = s1;
                f1_words = w;
                break 'f1_retry;
            }
            if attempt % 16 == 15 {
                l1_blocks += 1;
            }
        }
        ensure!(
            f1_words.len() == (l1_blocks as usize) * 5,
            "failed to solve F1 Ribbon for rung_id={rung_id}"
        );
    }

    // Collect F1 false positives among non-blunders (tag5 match -> must map delta=0 in R2)
    if l1_blocks > 0 {
        for &cb in &non_blunders {
            if ribbon_query_u8(cb, seed_l1, l1_blocks, &f1_words, 5) == sro_tag5(cb, seed_l1) {
                r2_items.push((cb, 0));
            }
        }
    }

    let base_l2 = if r2_items.is_empty() {
        min_blocks
    } else {
        (((r2_items.len() as u64) * 5 / 4 + 63) / 64).max(min_blocks)
    };
    let mut seed_l2 = 0xFEDC_BA98_7654_3210u64 ^ (rung_id as u64);
    let mut r2_words = Vec::new();
    let mut l2_blocks = base_l2;

    if l2_blocks > 0 {
        'r2_retry: for attempt in 0..64u64 {
            let s2 = mix64(seed_l2.wrapping_add(attempt));
            if let Some(w) = solve_banded_ribbon_u8(&r2_items, l2_blocks, s2, 2)? {
                seed_l2 = s2;
                r2_words = w;
                break 'r2_retry;
            }
            if attempt % 16 == 15 {
                l2_blocks += 1;
            }
        }
        ensure!(
            r2_words.len() == (l2_blocks as usize) * 2,
            "failed to solve R2 Ribbon for rung_id={rung_id}"
        );
    }

    Sro1Chunk::new(
        rung_id,
        l1_blocks,
        l2_blocks,
        seed_l1,
        seed_l2,
        f1_words,
        r2_words,
    )
}

// ---------------------------------------------------------------------------
// SRO1 & SROB Codecs (IC-3)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sro1Chunk {
    pub rung_id: u32,
    pub l1_blocks: u64,
    pub l2_blocks: u64,
    pub seed_l1: u64,
    pub seed_l2: u64,
    pub f1_words: Vec<u64>,
    pub r2_words: Vec<u64>,
}

impl Sro1Chunk {
    pub fn new(
        rung_id: u32,
        l1_blocks: u64,
        l2_blocks: u64,
        seed_l1: u64,
        seed_l2: u64,
        f1_words: Vec<u64>,
        r2_words: Vec<u64>,
    ) -> Result<Self> {
        let chunk = Self {
            rung_id,
            l1_blocks,
            l2_blocks,
            seed_l1,
            seed_l2,
            f1_words,
            r2_words,
        };
        chunk.validate()?;
        Ok(chunk)
    }

    pub fn validate(&self) -> Result<()> {
        let exp_f1 = self
            .l1_blocks
            .checked_mul(5)
            .context("l1_blocks * 5 overflow")?;
        let exp_r2 = self
            .l2_blocks
            .checked_mul(2)
            .context("l2_blocks * 2 overflow")?;
        ensure!(
            self.f1_words.len() as u64 == exp_f1,
            "f1_words len {} != 5 * l1_blocks ({exp_f1})",
            self.f1_words.len()
        );
        ensure!(
            self.r2_words.len() as u64 == exp_r2,
            "r2_words len {} != 2 * l2_blocks ({exp_r2})",
            self.r2_words.len()
        );
        let _ = self.padded_len()?;
        Ok(())
    }

    pub fn unpadded_len(&self) -> Result<usize> {
        let f1_bytes = self
            .l1_blocks
            .checked_mul(40)
            .context("f1 byte length overflow")?;
        let r2_bytes = self
            .l2_blocks
            .checked_mul(16)
            .context("r2 byte length overflow")?;
        let total = (SRO1_HEADER_BYTES as u64)
            .checked_add(f1_bytes)
            .and_then(|v| v.checked_add(r2_bytes))
            .context("SRO1 unpadded length overflow")?;
        usize::try_from(total).context("SRO1 unpadded length exceeds usize")
    }

    pub fn padded_len(&self) -> Result<usize> {
        let u = self.unpadded_len()?;
        u.checked_add(63)
            .map(|v| v & !63)
            .context("SRO1 padded length overflow")
    }

    pub fn to_bytes(&self, align64: bool) -> Result<Vec<u8>> {
        self.validate()?;
        let u_len = self.unpadded_len()?;
        let out_len = if align64 { self.padded_len()? } else { u_len };
        let mut buf = Vec::with_capacity(out_len);
        buf.extend_from_slice(&MAGIC_SRO1.to_le_bytes());
        buf.extend_from_slice(&self.rung_id.to_le_bytes());
        buf.extend_from_slice(&self.l1_blocks.to_le_bytes());
        buf.extend_from_slice(&self.l2_blocks.to_le_bytes());
        buf.extend_from_slice(&self.seed_l1.to_le_bytes());
        buf.extend_from_slice(&self.seed_l2.to_le_bytes());
        for &w in &self.f1_words {
            buf.extend_from_slice(&w.to_le_bytes());
        }
        for &w in &self.r2_words {
            buf.extend_from_slice(&w.to_le_bytes());
        }
        if buf.len() < out_len {
            buf.resize(out_len, 0);
        }
        Ok(buf)
    }

    pub fn from_bytes(data: &[u8], allow_unpadded: bool) -> Result<Self> {
        ensure!(
            data.len() >= SRO1_HEADER_BYTES,
            "SRO1 truncated header: {} < {SRO1_HEADER_BYTES}",
            data.len()
        );
        let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
        ensure!(
            magic == MAGIC_SRO1,
            "Bad SRO1 magic: 0x{magic:08X} (expected 0x{MAGIC_SRO1:08X})"
        );
        let rung_id = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let l1_blocks = u64::from_le_bytes(data[8..16].try_into().unwrap());
        let l2_blocks = u64::from_le_bytes(data[16..24].try_into().unwrap());
        let seed_l1 = u64::from_le_bytes(data[24..32].try_into().unwrap());
        let seed_l2 = u64::from_le_bytes(data[32..40].try_into().unwrap());

        let f1_bytes = l1_blocks
            .checked_mul(40)
            .context("SRO1 f1_bytes overflow")?;
        let r2_bytes = l2_blocks
            .checked_mul(16)
            .context("SRO1 r2_bytes overflow")?;
        let u_len_u64 = (SRO1_HEADER_BYTES as u64)
            .checked_add(f1_bytes)
            .and_then(|v| v.checked_add(r2_bytes))
            .context("SRO1 unpadded length overflow")?;
        let p_len_u64 = u_len_u64
            .checked_add(63)
            .map(|v| v & !63)
            .context("SRO1 padded length overflow")?;
        let u_len = usize::try_from(u_len_u64).context("SRO1 u_len exceeds usize")?;
        let p_len = usize::try_from(p_len_u64).context("SRO1 p_len exceeds usize")?;

        ensure!(
            data.len() >= u_len,
            "SRO1 truncated payload: {} < {u_len}",
            data.len()
        );
        if !allow_unpadded {
            ensure!(
                data.len() == p_len,
                "SRO1 unaligned length {} != 64B-aligned {p_len}",
                data.len()
            );
        }
        ensure!(
            data.len() <= p_len,
            "SRO1 trailing bytes: {} > {p_len}",
            data.len()
        );

        let f1_cnt = (l1_blocks as usize) * 5;
        let r2_cnt = (l2_blocks as usize) * 2;
        let mut f1_words = Vec::with_capacity(f1_cnt);
        let mut off = SRO1_HEADER_BYTES;
        for _ in 0..f1_cnt {
            f1_words.push(u64::from_le_bytes(data[off..off + 8].try_into().unwrap()));
            off += 8;
        }
        let mut r2_words = Vec::with_capacity(r2_cnt);
        for _ in 0..r2_cnt {
            r2_words.push(u64::from_le_bytes(data[off..off + 8].try_into().unwrap()));
            off += 8;
        }

        Ok(Self {
            rung_id,
            l1_blocks,
            l2_blocks,
            seed_l1,
            seed_l2,
            f1_words,
            r2_words,
        })
    }
}

/// Look up canonical board `cb` in an `Sro1Chunk`, returning `0..=3` or `0xFF` if terminal.
#[inline]
pub fn lookup_sro1_canon(cb: u64, chunk: &Sro1Chunk) -> u8 {
    let d0 = base_policy_d0(cb);
    if d0 == 0xFF {
        return 0xFF;
    }
    if chunk.l1_blocks == 0 {
        return d0;
    }
    let f1 = ribbon_query_u8(cb, chunk.seed_l1, chunk.l1_blocks, &chunk.f1_words, 5);
    if f1 != sro_tag5(cb, chunk.seed_l1) {
        return d0;
    }
    if chunk.l2_blocks == 0 {
        return d0;
    }
    let delta = ribbon_query_u8(cb, chunk.seed_l2, chunk.l2_blocks, &chunk.r2_words, 2);
    (d0 + delta) & 3
}

/// Look up original board `b` in an `Sro1Chunk`, returning `0..=3` in original coordinates or `0xFF` if terminal.
#[inline]
pub fn lookup_sro1(b: u64, chunk: &Sro1Chunk) -> u8 {
    let (cb, best_k) = canon_board_with_k(b);
    let cd = lookup_sro1_canon(cb, chunk);
    if cd == 0xFF {
        0xFF
    } else {
        map_dir_to_orig(best_k, cd)
    }
}

/// Like `lookup_sro1`, but also reports whether the Ribbon L1 filter matched (`true` = solver delta correction, `false` = `d0` fallback).
#[inline]
pub fn lookup_sro1_with_hit(b: u64, chunk: &Sro1Chunk) -> (u8, bool) {
    let (cb, best_k) = canon_board_with_k(b);
    let d0 = base_policy_d0(cb);
    if d0 == 0xFF {
        return (0xFF, false);
    }
    if chunk.l1_blocks == 0 || chunk.l2_blocks == 0 {
        return (map_dir_to_orig(best_k, d0), false);
    }
    let f1 = ribbon_query_u8(cb, chunk.seed_l1, chunk.l1_blocks, &chunk.f1_words, 5);
    if f1 != sro_tag5(cb, chunk.seed_l1) {
        return (map_dir_to_orig(best_k, d0), false);
    }
    let delta = ribbon_query_u8(cb, chunk.seed_l2, chunk.l2_blocks, &chunk.r2_words, 2);
    let cd = (d0 + delta) & 3;
    (map_dir_to_orig(best_k, cd), delta != 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrobEntry {
    pub kind: u32,
    pub id: u32,
    pub g_exp: u32,
    pub k_req: u32,
    pub byte_offset: u64,
    pub byte_len: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrobBundle {
    pub version: u32,
    pub flags: u32,
    pub entries: Vec<SrobEntry>,
    pub chunks: Vec<Sro1Chunk>,
}

impl SrobBundle {
    /// Construct a validated `SROB` bundle from `(kind, id, g_exp, k_req, chunk)` items,
    /// computing 64-byte-aligned offsets and padded chunk lengths.
    pub fn from_items(items: Vec<(u32, u32, u32, u32, Sro1Chunk)>) -> Result<Self> {
        let num_entries = items.len();
        let table_end = SROB_HEADER_BYTES
            .checked_add(num_entries.checked_mul(SROB_ENTRY_BYTES).context("table_end overflow")?)
            .context("table_end overflow")?;
        let mut cur_off = ((table_end + 63) & !63) as u64;

        let mut entries = Vec::with_capacity(num_entries);
        let mut chunks = Vec::with_capacity(num_entries);

        for (idx, (kind, id, g_exp, k_req, chunk)) in items.into_iter().enumerate() {
            ensure!(kind <= 3, "SROB entry {idx}: invalid kind={kind} (expected 0..=3)");
            ensure!(
                g_exp == 6 || g_exp == 7,
                "SROB entry {idx}: invalid g_exp={g_exp} (expected 6 or 7)"
            );
            ensure!(
                (1..=9).contains(&k_req),
                "SROB entry {idx}: invalid k_req={k_req} (expected 1..=9)"
            );
            chunk.validate()?;
            ensure!(
                id == chunk.rung_id,
                "SROB entry {idx}: id={id} != chunk.rung_id={}",
                chunk.rung_id
            );
            let byte_len = chunk.padded_len()? as u64;
            entries.push(SrobEntry {
                kind,
                id,
                g_exp,
                k_req,
                byte_offset: cur_off,
                byte_len,
            });
            chunks.push(chunk);
            cur_off = cur_off
                .checked_add(byte_len)
                .context("SROB total size overflow")?;
        }

        Ok(Self {
            version: SROB_VERSION,
            flags: SROB_FLAGS,
            entries,
            chunks,
        })
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == SROB_VERSION,
            "Unsupported SROB version={} (expected {SROB_VERSION})",
            self.version
        );
        ensure!(
            self.flags == SROB_FLAGS,
            "Unsupported SROB flags={} (expected {SROB_FLAGS})",
            self.flags
        );
        ensure!(
            self.entries.len() == self.chunks.len(),
            "SROB entries len {} != chunks len {}",
            self.entries.len(),
            self.chunks.len()
        );
        let table_end = (SROB_HEADER_BYTES + self.entries.len() * SROB_ENTRY_BYTES) as u64;
        let mut ranges: Vec<(u64, u64)> = Vec::with_capacity(self.entries.len());
        for (i, (e, c)) in self.entries.iter().zip(self.chunks.iter()).enumerate() {
            ensure!(e.kind <= 3, "Entry {i}: invalid kind={}", e.kind);
            ensure!(
                e.g_exp == 6 || e.g_exp == 7,
                "Entry {i}: invalid g_exp={}",
                e.g_exp
            );
            ensure!(
                (1..=9).contains(&e.k_req),
                "Entry {i}: invalid k_req={}",
                e.k_req
            );
            ensure!(
                e.byte_offset % 64 == 0,
                "Entry {i}: byte_offset={} not 64-byte aligned",
                e.byte_offset
            );
            ensure!(
                e.byte_offset >= table_end,
                "Entry {i}: byte_offset={} < table_end={table_end}",
                e.byte_offset
            );
            ensure!(
                e.id == c.rung_id,
                "Entry {i}: id={} != chunk.rung_id={}",
                e.id,
                c.rung_id
            );
            c.validate()?;
            let u_len = c.unpadded_len()? as u64;
            let p_len = c.padded_len()? as u64;
            ensure!(
                e.byte_len >= u_len && e.byte_len <= p_len,
                "Entry {i}: byte_len={} outside [{u_len}, {p_len}]",
                e.byte_len
            );
            let end = e
                .byte_offset
                .checked_add(e.byte_len)
                .context("Entry chunk end overflow")?;
            ranges.push((e.byte_offset, end));
        }
        ranges.sort_unstable();
        for w in ranges.windows(2) {
            ensure!(
                w[1].0 >= w[0].1,
                "Overlapping SRO1 chunks: [{}, {}) and [{}, {})",
                w[0].0,
                w[0].1,
                w[1].0,
                w[1].1
            );
        }
        Ok(())
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let num_entries = u32::try_from(self.entries.len()).context("num_entries > u32::MAX")?;
        let table_end = SROB_HEADER_BYTES + self.entries.len() * SROB_ENTRY_BYTES;
        let max_end = self
            .entries
            .iter()
            .map(|e| e.byte_offset + e.byte_len)
            .max()
            .unwrap_or(((table_end + 63) & !63) as u64);
        let total_len = usize::try_from(max_end).context("SROB size exceeds usize")?;
        let mut out = vec![0u8; total_len];

        out[0..4].copy_from_slice(&MAGIC_SROB.to_le_bytes());
        out[4..8].copy_from_slice(&self.version.to_le_bytes());
        out[8..12].copy_from_slice(&num_entries.to_le_bytes());
        out[12..16].copy_from_slice(&self.flags.to_le_bytes());

        for (i, (e, c)) in self.entries.iter().zip(self.chunks.iter()).enumerate() {
            let off = SROB_HEADER_BYTES + i * SROB_ENTRY_BYTES;
            out[off..off + 4].copy_from_slice(&e.kind.to_le_bytes());
            out[off + 4..off + 8].copy_from_slice(&e.id.to_le_bytes());
            out[off + 8..off + 12].copy_from_slice(&e.g_exp.to_le_bytes());
            out[off + 12..off + 16].copy_from_slice(&e.k_req.to_le_bytes());
            out[off + 16..off + 24].copy_from_slice(&e.byte_offset.to_le_bytes());
            out[off + 24..off + 32].copy_from_slice(&e.byte_len.to_le_bytes());

            let chunk_bytes = c.to_bytes(e.byte_len == c.padded_len()? as u64)?;
            let dst_off = e.byte_offset as usize;
            out[dst_off..dst_off + chunk_bytes.len()].copy_from_slice(&chunk_bytes);
        }
        Ok(out)
    }

    pub fn write_to_file(&self, path: impl AsRef<Path>) -> Result<()> {
        let bytes = self.to_bytes()?;
        let f = File::create(path.as_ref())
            .with_context(|| format!("create {}", path.as_ref().display()))?;
        let mut w = BufWriter::new(f);
        w.write_all(&bytes)?;
        w.flush()?;
        Ok(())
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        ensure!(
            data.len() >= SROB_HEADER_BYTES,
            "SROB truncated header: {} < {SROB_HEADER_BYTES}",
            data.len()
        );
        let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
        ensure!(
            magic == MAGIC_SROB,
            "Bad SROB magic: 0x{magic:08X} (expected 0x{MAGIC_SROB:08X})"
        );
        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        ensure!(
            version == SROB_VERSION,
            "Unsupported SROB version={version} (expected {SROB_VERSION})"
        );
        let num_entries = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let flags = u32::from_le_bytes(data[12..16].try_into().unwrap());
        ensure!(
            flags == SROB_FLAGS,
            "Unsupported SROB flags={flags} (expected {SROB_FLAGS})"
        );

        let table_end = SROB_HEADER_BYTES
            .checked_add(
                num_entries
                    .checked_mul(SROB_ENTRY_BYTES)
                    .context("SROB table_end overflow")?,
            )
            .context("SROB table_end overflow")?;
        ensure!(
            data.len() >= table_end,
            "SROB truncated entry table: {} < {table_end}",
            data.len()
        );

        let mut entries = Vec::with_capacity(num_entries);
        let mut chunks = Vec::with_capacity(num_entries);
        let mut ranges: Vec<(u64, u64)> = Vec::with_capacity(num_entries);

        for i in 0..num_entries {
            let off = SROB_HEADER_BYTES + i * SROB_ENTRY_BYTES;
            let kind = u32::from_le_bytes(data[off..off + 4].try_into().unwrap());
            let id = u32::from_le_bytes(data[off + 4..off + 8].try_into().unwrap());
            let g_exp = u32::from_le_bytes(data[off + 8..off + 12].try_into().unwrap());
            let k_req = u32::from_le_bytes(data[off + 12..off + 16].try_into().unwrap());
            let byte_offset = u64::from_le_bytes(data[off + 16..off + 24].try_into().unwrap());
            let byte_len = u64::from_le_bytes(data[off + 24..off + 32].try_into().unwrap());

            ensure!(kind <= 3, "Entry {i}: invalid kind={kind} (expected 0..=3)");
            ensure!(
                g_exp == 6 || g_exp == 7,
                "Entry {i}: invalid g_exp={g_exp} (expected 6 or 7)"
            );
            ensure!(
                (1..=9).contains(&k_req),
                "Entry {i}: invalid k_req={k_req} (expected 1..=9)"
            );
            ensure!(
                byte_offset % 64 == 0,
                "Entry {i}: byte_offset={byte_offset} not 64-byte aligned"
            );
            ensure!(
                byte_offset >= table_end as u64,
                "Entry {i}: byte_offset={byte_offset} overlaps header/table (< {table_end})"
            );
            ensure!(
                byte_len >= SRO1_HEADER_BYTES as u64,
                "Entry {i}: byte_len={byte_len} < {SRO1_HEADER_BYTES}"
            );
            let end_u64 = byte_offset
                .checked_add(byte_len)
                .context("Entry chunk end overflow")?;
            ensure!(
                end_u64 <= data.len() as u64,
                "Entry {i}: chunk [{byte_offset}, {end_u64}) out of bounds ({})",
                data.len()
            );

            let chunk = Sro1Chunk::from_bytes(
                &data[byte_offset as usize..end_u64 as usize],
                true,
            )
            .with_context(|| format!("Entry {i} SRO1 chunk"))?;
            ensure!(
                id == chunk.rung_id,
                "Entry {i}: SROB entry id={id} != SRO1 chunk rung_id={}",
                chunk.rung_id
            );

            ranges.push((byte_offset, end_u64));
            entries.push(SrobEntry {
                kind,
                id,
                g_exp,
                k_req,
                byte_offset,
                byte_len,
            });
            chunks.push(chunk);
        }

        ranges.sort_unstable();
        for w in ranges.windows(2) {
            ensure!(
                w[1].0 >= w[0].1,
                "Overlapping SRO1 chunks: [{}, {}) and [{}, {})",
                w[0].0,
                w[0].1,
                w[1].0,
                w[1].1
            );
        }

        Ok(Self {
            version,
            flags,
            entries,
            chunks,
        })
    }

    pub fn open_file(path: impl AsRef<Path>) -> Result<Self> {
        let mut f = File::open(path.as_ref())
            .with_context(|| format!("open {}", path.as_ref().display()))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        Self::from_bytes(&buf)
    }

    #[inline]
    pub fn find_entry(&self, kind: u32, id: u32) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.kind == kind && e.id == id)
    }

    #[inline]
    pub fn get_chunk(&self, kind: u32, id: u32) -> Option<&Sro1Chunk> {
        self.find_entry(kind, id).map(|idx| &self.chunks[idx])
    }
}

/// Look up original board `b` in an `SrobBundle` for `(kind, id)`.
/// Returns `None` if `(kind, id)` is not in the bundle, or `Some(dir)` (`0..=3` or `0xFF`).
#[inline]
pub fn lookup_srob(b: u64, bundle: &SrobBundle, kind: u32, id: u32) -> Option<u8> {
    let chunk = bundle.get_chunk(kind, id)?;
    Some(lookup_sro1(b, chunk))
}

// ---------------------------------------------------------------------------
// VHT2 Frontier Value Table (IC-4)
// ---------------------------------------------------------------------------

/// Encode Cole-Hopf log-survival `l in [l_floor, 0.0]` into quadratic-companded `u8`.
#[inline]
pub fn encode_log_quad_u8(l: f32, l_floor: f32) -> u8 {
    if l.is_nan() || l <= l_floor {
        0
    } else if l >= 0.0 {
        255
    } else {
        encode_quad_u8((l as f64).exp())
    }
}

#[inline(always)]
pub const fn vht2_tag20(h: u64) -> u32 {
    let t = ((h >> 44) & 0xF_FFFF) as u32;
    if t == 0 { 1 } else { t }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vht2Header {
    pub version: u32,
    pub num_slots: u64,
    pub num_entries: u64,
    pub l_floor_x100: i32,
    pub reserved: u32,
}

pub struct Vht2Builder {
    num_slots: u64,
    num_entries: u64,
    slots: Vec<u32>,
    seen_canon: HashSet<u64>,
}

impl Vht2Builder {
    pub fn new(num_slots: u64) -> Result<Self> {
        ensure!(
            num_slots >= 1 && num_slots.is_power_of_two(),
            "VHT2 num_slots={num_slots} must be a power of 2 >= 1"
        );
        let n = usize::try_from(num_slots).context("num_slots exceeds usize")?;
        Ok(Self {
            num_slots,
            num_entries: 0,
            slots: vec![0u32; n],
            seen_canon: HashSet::new(),
        })
    }

    #[inline]
    pub fn num_slots(&self) -> u64 {
        self.num_slots
    }

    #[inline]
    pub fn num_entries(&self) -> u64 {
        self.num_entries
    }

    /// Strict insertion matching `tests/e2e/binary_codecs.py::pack_vht2`:
    /// rejects `cmask4` outside `1..=15`, duplicate canonical board keys, and 4-probe overflow.
    pub fn insert_board_strict(&mut self, b: u64, q_u8: u8, cmask4: u8) -> Result<()> {
        ensure!(
            (1..=15).contains(&cmask4),
            "VHT2 cmask4={cmask4} out of range 1..=15"
        );
        let cb = canon_board(b);
        ensure!(
            self.seen_canon.insert(cb),
            "Duplicate canonical board 0x{cb:016x} in VHT2 input"
        );
        let mask = self.num_slots - 1;
        let h = mix64(cb);
        let tag20 = vht2_tag20(h);
        let packed = (tag20 << 12) | ((q_u8 as u32) << 4) | (cmask4 as u32);
        for probe in 0..4u64 {
            let slot = ((h.wrapping_add(probe)) & mask) as usize;
            if self.slots[slot] == 0 {
                self.slots[slot] = packed;
                self.num_entries += 1;
                return Ok(());
            }
        }
        bail!("VHT2 4-probe insertion failed for board 0x{cb:016x}");
    }

    /// Lenient insertion for already-canonicalized keys (for large frontier packing).
    /// Returns `Ok(true)` if inserted, `Ok(false)` if 4-probe window full or `tag20` already present.
    #[inline]
    pub fn insert_canon_lenient(&mut self, cb: u64, q_u8: u8, cmask4: u8) -> Result<bool> {
        ensure!(
            (1..=15).contains(&cmask4),
            "VHT2 cmask4={cmask4} out of range 1..=15"
        );
        let mask = self.num_slots - 1;
        let h = mix64(cb);
        let tag20 = vht2_tag20(h);
        let packed = (tag20 << 12) | ((q_u8 as u32) << 4) | (cmask4 as u32);
        for probe in 0..4u64 {
            let slot = ((h.wrapping_add(probe)) & mask) as usize;
            let cur = self.slots[slot];
            if cur == 0 {
                self.slots[slot] = packed;
                self.num_entries += 1;
                return Ok(true);
            }
            if ((cur >> 12) & 0xF_FFFF) == tag20 {
                return Ok(false);
            }
        }
        Ok(false)
    }

    pub fn build(self) -> Vht2Table {
        Vht2Table {
            header: Vht2Header {
                version: VHT2_VERSION,
                num_slots: self.num_slots,
                num_entries: self.num_entries,
                l_floor_x100: VHT2_L_FLOOR_X100,
                reserved: 0,
            },
            slots: self.slots,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vht2Table {
    pub header: Vht2Header,
    pub slots: Vec<u32>,
}

impl Vht2Table {
    pub fn empty() -> Self {
        Self {
            header: Vht2Header {
                version: VHT2_VERSION,
                num_slots: 0,
                num_entries: 0,
                l_floor_x100: VHT2_L_FLOOR_X100,
                reserved: 0,
            },
            slots: Vec::new(),
        }
    }

    #[inline]
    pub fn num_slots(&self) -> u64 {
        self.header.num_slots
    }

    #[inline]
    pub fn num_entries(&self) -> u64 {
        self.header.num_entries
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.header.version == VHT2_VERSION,
            "Unsupported VHT2 version={} (expected {VHT2_VERSION})",
            self.header.version
        );
        ensure!(
            self.header.num_slots >= 1 && self.header.num_slots.is_power_of_two(),
            "VHT2 num_slots={} must be a power of 2 >= 1",
            self.header.num_slots
        );
        ensure!(
            self.header.num_entries <= self.header.num_slots,
            "VHT2 num_entries={} > num_slots={}",
            self.header.num_entries,
            self.header.num_slots
        );
        ensure!(
            self.header.l_floor_x100 == VHT2_L_FLOOR_X100,
            "VHT2 l_floor_x100={} (expected {VHT2_L_FLOOR_X100})",
            self.header.l_floor_x100
        );
        ensure!(
            self.header.reserved == 0,
            "VHT2 reserved={} (expected 0)",
            self.header.reserved
        );
        ensure!(
            self.slots.len() as u64 == self.header.num_slots,
            "VHT2 slots len {} != num_slots {}",
            self.slots.len(),
            self.header.num_slots
        );
        Ok(())
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let payload_bytes = self
            .slots
            .len()
            .checked_mul(4)
            .context("VHT2 payload size overflow")?;
        let total_len = VHT2_HEADER_BYTES
            .checked_add(payload_bytes)
            .context("VHT2 total size overflow")?;
        let mut out = Vec::with_capacity(total_len);
        out.extend_from_slice(&MAGIC_VHT2.to_le_bytes());
        out.extend_from_slice(&self.header.version.to_le_bytes());
        out.extend_from_slice(&self.header.num_slots.to_le_bytes());
        out.extend_from_slice(&self.header.num_entries.to_le_bytes());
        out.extend_from_slice(&self.header.l_floor_x100.to_le_bytes());
        out.extend_from_slice(&self.header.reserved.to_le_bytes());
        for &s in &self.slots {
            out.extend_from_slice(&s.to_le_bytes());
        }
        Ok(out)
    }

    pub fn write_to_file(&self, path: impl AsRef<Path>) -> Result<()> {
        self.validate()?;
        let f = File::create(path.as_ref())
            .with_context(|| format!("create {}", path.as_ref().display()))?;
        let mut w = BufWriter::with_capacity(8 * 1024 * 1024, f);
        w.write_all(&MAGIC_VHT2.to_le_bytes())?;
        w.write_all(&self.header.version.to_le_bytes())?;
        w.write_all(&self.header.num_slots.to_le_bytes())?;
        w.write_all(&self.header.num_entries.to_le_bytes())?;
        w.write_all(&self.header.l_floor_x100.to_le_bytes())?;
        w.write_all(&self.header.reserved.to_le_bytes())?;
        #[cfg(target_endian = "little")]
        {
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    self.slots.as_ptr() as *const u8,
                    self.slots.len() * std::mem::size_of::<u32>(),
                )
            };
            w.write_all(bytes)?;
        }
        #[cfg(not(target_endian = "little"))]
        {
            for &s in &self.slots {
                w.write_all(&s.to_le_bytes())?;
            }
        }
        w.flush()?;
        Ok(())
    }

    pub fn parse_header(data: &[u8]) -> Result<Vht2Header> {
        ensure!(
            data.len() >= VHT2_HEADER_BYTES,
            "VHT2 truncated header: {} < {VHT2_HEADER_BYTES}",
            data.len()
        );
        let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
        ensure!(
            magic == MAGIC_VHT2,
            "Bad VHT2 magic: 0x{magic:08X} (expected 0x{MAGIC_VHT2:08X})"
        );
        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        ensure!(
            version == VHT2_VERSION,
            "Unsupported VHT2 version={version} (expected {VHT2_VERSION})"
        );
        let num_slots = u64::from_le_bytes(data[8..16].try_into().unwrap());
        ensure!(
            num_slots >= 1 && num_slots.is_power_of_two(),
            "VHT2 num_slots={num_slots} must be a power of 2 >= 1"
        );
        let num_entries = u64::from_le_bytes(data[16..24].try_into().unwrap());
        ensure!(
            num_entries <= num_slots,
            "VHT2 num_entries={num_entries} > num_slots={num_slots}"
        );
        let l_floor_x100 = i32::from_le_bytes(data[24..28].try_into().unwrap());
        ensure!(
            l_floor_x100 == VHT2_L_FLOOR_X100,
            "VHT2 l_floor_x100={l_floor_x100} (expected {VHT2_L_FLOOR_X100})"
        );
        let reserved = u32::from_le_bytes(data[28..32].try_into().unwrap());
        ensure!(reserved == 0, "VHT2 reserved={reserved} (expected 0)");

        let expected_u64 = (VHT2_HEADER_BYTES as u64)
            .checked_add(num_slots.checked_mul(4).context("VHT2 slots bytes overflow")?)
            .context("VHT2 total bytes overflow")?;
        let expected_len = usize::try_from(expected_u64).context("VHT2 size exceeds usize")?;
        ensure!(
            data.len() == expected_len,
            "VHT2 file length {} != expected {expected_len}",
            data.len()
        );

        Ok(Vht2Header {
            version,
            num_slots,
            num_entries,
            l_floor_x100,
            reserved,
        })
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        let header = Self::parse_header(data)?;
        let n = header.num_slots as usize;
        let mut slots = Vec::with_capacity(n);
        let mut off = VHT2_HEADER_BYTES;
        for _ in 0..n {
            slots.push(u32::from_le_bytes(data[off..off + 4].try_into().unwrap()));
            off += 4;
        }
        Ok(Self { header, slots })
    }

    pub fn open_file(path: impl AsRef<Path>) -> Result<Self> {
        let mut f = File::open(path.as_ref())
            .with_context(|| format!("open {}", path.as_ref().display()))?;
        let fsize = f.metadata()?.len();
        ensure!(
            fsize >= VHT2_HEADER_BYTES as u64,
            "VHT2 truncated header: {} < {VHT2_HEADER_BYTES}",
            fsize
        );
        let mut hdr = [0u8; VHT2_HEADER_BYTES];
        f.read_exact(&mut hdr)?;
        let magic = u32::from_le_bytes(hdr[0..4].try_into().unwrap());
        ensure!(
            magic == MAGIC_VHT2,
            "Bad VHT2 magic: 0x{magic:08X} (expected 0x{MAGIC_VHT2:08X})"
        );
        let version = u32::from_le_bytes(hdr[4..8].try_into().unwrap());
        ensure!(
            version == VHT2_VERSION,
            "Unsupported VHT2 version={version} (expected {VHT2_VERSION})"
        );
        let num_slots = u64::from_le_bytes(hdr[8..16].try_into().unwrap());
        ensure!(
            num_slots >= 1 && num_slots.is_power_of_two(),
            "VHT2 num_slots={num_slots} must be a power of 2 >= 1"
        );
        let num_entries = u64::from_le_bytes(hdr[16..24].try_into().unwrap());
        ensure!(
            num_entries <= num_slots,
            "VHT2 num_entries={num_entries} > num_slots={num_slots}"
        );
        let l_floor_x100 = i32::from_le_bytes(hdr[24..28].try_into().unwrap());
        ensure!(
            l_floor_x100 == VHT2_L_FLOOR_X100,
            "VHT2 l_floor_x100={l_floor_x100} (expected {VHT2_L_FLOOR_X100})"
        );
        let reserved = u32::from_le_bytes(hdr[28..32].try_into().unwrap());
        ensure!(reserved == 0, "VHT2 reserved={reserved} (expected 0)");
        let expected_u64 = (VHT2_HEADER_BYTES as u64)
            .checked_add(num_slots.checked_mul(4).context("VHT2 slots bytes overflow")?)
            .context("VHT2 total bytes overflow")?;
        ensure!(
            fsize == expected_u64,
            "VHT2 file length {fsize} != expected {expected_u64}"
        );
        let n = usize::try_from(num_slots).context("VHT2 num_slots exceeds usize")?;
        let mut slots = vec![0u32; n];
        #[cfg(target_endian = "little")]
        {
            let bytes = unsafe {
                std::slice::from_raw_parts_mut(
                    slots.as_mut_ptr() as *mut u8,
                    n * std::mem::size_of::<u32>(),
                )
            };
            f.read_exact(bytes)?;
        }
        #[cfg(not(target_endian = "little"))]
        {
            let mut tmp = vec![0u8; n * 4];
            f.read_exact(&mut tmp)?;
            for i in 0..n {
                slots[i] = u32::from_le_bytes(tmp[4 * i..4 * i + 4].try_into().unwrap());
            }
        }
        Ok(Self {
            header: Vht2Header {
                version,
                num_slots,
                num_entries,
                l_floor_x100,
                reserved,
            },
            slots,
        })
    }

    /// Probe canonical board `cb`, returning `Some((q_u8, cmask4, log_survival))` on hit.
    #[inline]
    pub fn lookup_canon(&self, cb: u64) -> Option<(u8, u8, f32)> {
        if self.slots.is_empty() {
            return None;
        }
        let mask = self.header.num_slots - 1;
        let h = mix64(cb);
        let tag20 = vht2_tag20(h);
        for probe in 0..4u64 {
            let slot = ((h.wrapping_add(probe)) & mask) as usize;
            let entry = self.slots[slot];
            if entry == 0 {
                return None;
            }
            let cmask4 = (entry & 0xF) as u8;
            if cmask4 == 0 {
                continue;
            }
            let slot_tag = (entry >> 12) & 0xF_FFFF;
            if slot_tag == tag20 {
                let q_u8 = ((entry >> 4) & 0xFF) as u8;
                return Some((q_u8, cmask4, decode_quad_log_f32(q_u8)));
            }
        }
        None
    }

    /// Probe original board `b` (canonicalizes `b -> cb`), returning `Some((q_u8, cmask4, log_survival))`.
    #[inline]
    pub fn lookup(&self, b: u64) -> Option<(u8, u8, f32)> {
        self.lookup_canon(canon_board(b))
    }

    /// Probe original board `b` and remap `cmask4` to original board coordinates via `INV_DIR`.
    #[inline]
    pub fn lookup_orig(&self, b: u64) -> Option<(u8, u8, f32)> {
        let (cb, best_k) = canon_board_with_k(b);
        let (q_u8, cmask4, log_s) = self.lookup_canon(cb)?;
        Some((q_u8, map_mask_to_orig(best_k, cmask4), log_s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Rng, Tables};

    #[test]
    fn mix64_splitmix_vectors() {
        // Exact SplitMix64 (30, 27, 31) test vectors
        assert_eq!(mix64(0), 0);
        assert_eq!(mix64(1), 0x5692_161d_100b_05e5);
        assert_eq!(mix64(0x9E37_79B9_7F4A_7C15), 0xe220_a839_7b1d_cdaf);
        // Verify exact formula step-by-step for a non-zero input
        let mut z = 0x1234_5678_9ABC_DEF0u64;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        assert_eq!(mix64(0x1234_5678_9ABC_DEF0), z);
        // Distinct from typo shifts (30, 30, 31)
        let typo = {
            let mut x = 0x1234_5678_9ABC_DEF0u64;
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            x = (x ^ (x >> 30)).wrapping_mul(0x94d0_49bb_1331_11eb);
            x ^ (x >> 31)
        };
        assert_ne!(mix64(0x1234_5678_9ABC_DEF0), typo);
    }

    #[test]
    fn move_board_alu_matches_tables() {
        let tables = Tables::new();
        let mut rng = Rng(0xA1F4_4820_2048);
        for i in 0..50_000u64 {
            let mut b = rng.next();
            if i % 3 == 0 {
                b &= rng.next();
            }
            for d in 0..4u8 {
                assert_eq!(
                    move_board_alu(b, d),
                    tables.mv(b, d as usize),
                    "ALU mismatch at i={i}, b=0x{b:016x}, d={d}"
                );
            }
        }
        // Verify 15+15 non-merge saturation
        let sat = 0x0000_0000_0000_00FFu64;
        assert_eq!(move_board_alu(sat, 0), (sat, 0));
    }

    #[test]
    fn d4_canon_and_k5_k6_roundtrip() {
        let mut rng = Rng(42);
        for _ in 0..10_000 {
            let b = rng.next();
            let (cb, best_k) = canon_board_with_k(b);
            assert_eq!(cb, fsym(b, best_k as usize));
            for k in 0..8usize {
                assert!(cb <= fsym(b, k));
                assert_eq!(canon_board(fsym(b, k)), cb);
            }
            for cd in 0..4u8 {
                let d_orig = map_dir_to_orig(best_k, cd);
                assert_eq!(map_dir_to_canon(best_k, d_orig), cd);
                let (a_orig, _) = move_board_alu(b, d_orig);
                let (a_canon, _) = move_board_alu(cb, cd);
                assert_eq!(fsym(a_orig, best_k as usize), a_canon);
            }
            for omask in 0..16u8 {
                let cm = canon_move_mask(b, omask);
                let rt = map_move_mask_from_canon(b, cm);
                // Legal bits present in omask must roundtrip when afterstates are distinct
                let mut legal_orig = 0u8;
                for d in 0..4u8 {
                    if ((omask >> d) & 1) != 0 && move_board_alu(b, d).0 != b {
                        legal_orig |= 1 << d;
                    }
                }
                assert_eq!(rt & legal_orig, legal_orig);
            }
        }
        // Explicit non-self-inverse k=5 and k=6 check
        // Construct board whose unique minimum under D4 occurs at k=5 and at k=6
        let base_k5 = 0x1234_5678_9ABC_DEF0u64;
        assert_ne!(fsym(base_k5, 5), fsym(base_k5, 6));
        assert_eq!(fsym(fsym(base_k5, 5), 6), base_k5);
        assert_eq!(fsym(fsym(base_k5, 6), 5), base_k5);
        for k in [5u8, 6u8] {
            let orig = fsym(base_k5, if k == 5 { 6 } else { 5 });
            assert_eq!(fsym(orig, k as usize), base_k5);
            for cd in 0..4u8 {
                let d_orig = map_dir_to_orig(k, cd);
                assert_eq!(
                    fsym(move_board_alu(orig, d_orig).0, k as usize),
                    move_board_alu(base_k5, cd).0
                );
            }
        }
    }

    #[test]
    fn base_policy_d0_properties_and_invariance() {
        // Empty board -> no legal moves -> 0xFF
        assert_eq!(base_policy_d0(0), 0xFF);
        // Terminal board (checkerboard 1..=15 without adjacent equals)
        let term = 0x1234_2345_3456_4567u64;
        assert_eq!(base_policy_d0(term), 0xFF);
        assert_eq!(base_policy_d0_board(term), 0xFF);

        // 15+15 saturation board: only UP/DOWN or RIGHT may be legal depending on placement
        let sat = 0x0000_0000_0000_00FFu64;
        let d_sat = base_policy_d0(sat);
        assert!(d_sat < 4);
        assert_ne!(move_board_alu(sat, d_sat).0, sat);

        // D4 invariance on canonical boards + legality across 10k random boards
        let mut rng = Rng(999);
        for _ in 0..10_000 {
            let b = rng.next() & rng.next();
            let d_orig = base_policy_d0_board(b);
            if d_orig == 0xFF {
                for d in 0..4u8 {
                    assert_eq!(move_board_alu(b, d).0, b);
                }
            } else {
                assert!(d_orig < 4);
                assert_ne!(move_board_alu(b, d_orig).0, b);
            }
            let cb = canon_board(b);
            let cd = base_policy_d0(cb);
            for k in 0..8usize {
                let rot = fsym(b, k);
                assert_eq!(canon_board(rot), cb);
                assert_eq!(base_policy_d0(canon_board(rot)), cd);
                let rd = base_policy_d0_board(rot);
                if cd == 0xFF {
                    assert_eq!(rd, 0xFF);
                } else {
                    assert!(rd < 4);
                    assert_ne!(move_board_alu(rot, rd).0, rot);
                }
            }
        }
    }

    #[test]
    fn sro1_and_srob_codec_and_ribbon_roundtrip() {
        // 1. l1_blocks = 0, l2_blocks = 0 edge case
        let empty_chunk = Sro1Chunk::new(224, 0, 0, 1, 2, vec![], vec![]).unwrap();
        let bytes_unpadded = empty_chunk.to_bytes(false).unwrap();
        assert_eq!(bytes_unpadded.len(), 40);
        assert!(Sro1Chunk::from_bytes(&bytes_unpadded, false).is_err());
        assert_eq!(
            Sro1Chunk::from_bytes(&bytes_unpadded, true).unwrap(),
            empty_chunk
        );
        let bytes_padded = empty_chunk.to_bytes(true).unwrap();
        assert_eq!(bytes_padded.len(), 64);
        assert_eq!(
            Sro1Chunk::from_bytes(&bytes_padded, false).unwrap(),
            empty_chunk
        );

        // 2. Multi-block Banded-Ribbon solve & lookup across all 4 kinds
        let mut rng = Rng(7777);
        let mut states_rung = Vec::new();
        for _ in 0..500 {
            let b = rng.next() & rng.next();
            let cb = canon_board(b);
            if base_policy_d0(cb) == 0xFF {
                continue;
            }
            if states_rung.iter().any(|&(x, _)| x == cb) {
                continue;
            }
            // Force a deterministic optimal move (mix of non-blunder and blunder)
            let mut legal_mask = 0u8;
            for d in 0..4u8 {
                if move_board_alu(cb, d).0 != cb {
                    legal_mask |= 1 << d;
                }
            }
            // Pick one legal direction deterministically
            let pick = (mix64(cb) & 3) as u8;
            let best_d = (0..4u8)
                .map(|off| (pick + off) & 3)
                .find(|&d| ((legal_mask >> d) & 1) != 0)
                .unwrap();
            states_rung.push((cb, 1u8 << best_d));
        }

        let chunk0 = build_sro1_chunk(224, &states_rung, 2).unwrap();
        assert!(chunk0.l1_blocks >= 2);
        assert!(chunk0.l2_blocks >= 2);
        for &(cb, cmask4) in &states_rung {
            let got = lookup_sro1_canon(cb, &chunk0);
            assert_eq!(1u8 << got, cmask4);
            for k in 0..8usize {
                let rot = fsym(cb, k);
                let orig_d = lookup_sro1(rot, &chunk0);
                let (a_rot, _) = move_board_alu(rot, orig_d);
                let (a_cb, _) = move_board_alu(cb, got);
                assert_eq!(canon_board(a_rot), canon_board(a_cb));
            }
        }

        let chunk1 = build_sro1_chunk(zipper_id(225, 13), &states_rung[..50], 1).unwrap();
        let chunk2 = build_sro1_chunk(16384, &states_rung[50..100], 1).unwrap();
        let chunk3 = build_sro1_chunk(65408, &states_rung[100..160], 2).unwrap();

        let bundle = SrobBundle::from_items(vec![
            (SRO_KIND_RUNG, 224, 7, 3, chunk0.clone()),
            (SRO_KIND_ZIPPER, zipper_id(225, 13), 7, 4, chunk1),
            (SRO_KIND_CARRY, 16384, 6, 8, chunk2),
            (SRO_KIND_WAVEGUIDE, 65408, 7, 9, chunk3),
        ])
        .unwrap();
        for e in &bundle.entries {
            assert_eq!(e.byte_offset % 64, 0);
        }
        let raw = bundle.to_bytes().unwrap();
        let parsed = SrobBundle::from_bytes(&raw).unwrap();
        assert_eq!(parsed, bundle);
        for &(cb, cmask4) in &states_rung {
            let rot = fsym(cb, 5);
            let d = lookup_srob(rot, &parsed, SRO_KIND_RUNG, 224).unwrap();
            assert_eq!(
                canon_board(move_board_alu(rot, d).0),
                canon_board(move_board_alu(cb, cmask4.trailing_zeros() as u8).0)
            );
        }

        // 3. Negative corruption tests
        let mut bad_magic = raw.clone();
        bad_magic[0] ^= 0xFF;
        assert!(SrobBundle::from_bytes(&bad_magic).is_err());

        let mut bad_ver = raw.clone();
        bad_ver[4] = 2;
        assert!(SrobBundle::from_bytes(&bad_ver).is_err());

        let mut bad_flags = raw.clone();
        bad_flags[12] = 1;
        assert!(SrobBundle::from_bytes(&bad_flags).is_err());

        let mut bad_kind = raw.clone();
        bad_kind[16] = 4;
        assert!(SrobBundle::from_bytes(&bad_kind).is_err());

        let mut bad_align = raw.clone();
        bad_align[16 + 16] |= 1; // byte_offset not % 64
        assert!(SrobBundle::from_bytes(&bad_align).is_err());

        let mut bad_id = raw.clone();
        bad_id[16 + 4] ^= 1;
        assert!(SrobBundle::from_bytes(&bad_id).is_err());
    }

    #[test]
    fn vht2_codec_tag20_clamp_and_4probe_overflow() {
        // Find a board whose mix64(canon_board(b)) has (h >> 44) & 0xFFFFF == 0
        let mut zero_tag_cb = None;
        let mut rng = Rng(1);
        for _ in 0..5_000_000 {
            let cb = canon_board(rng.next());
            if ((mix64(cb) >> 44) & 0xF_FFFF) == 0 {
                zero_tag_cb = Some(cb);
                break;
            }
        }
        let zero_cb = zero_tag_cb.expect("should find tag20 == 0 board within 5M trials");

        let mut bld = Vht2Builder::new(64).unwrap();
        bld.insert_board_strict(zero_cb, 255, 0b0101).unwrap();
        let cb2 = canon_board(0x1111_2222_3333_4444);
        bld.insert_board_strict(cb2, 0, 0b0010).unwrap();
        let tbl = bld.build();
        let bytes = tbl.to_bytes().unwrap();
        assert_eq!(bytes.len(), 32 + 64 * 4);
        let parsed = Vht2Table::from_bytes(&bytes).unwrap();
        assert_eq!(parsed.lookup(fsym(zero_cb, 5)), Some((255, 0b0101, 0.0)));
        assert_eq!(parsed.lookup(fsym(cb2, 6)), Some((0, 0b0010, -30.0)));
        assert_eq!(parsed.lookup(0xDEAD_BEEF_CAFE_BABE), None);

        // Verify slot stored tag20 == 1 for zero_cb
        let slot_idx = (mix64(zero_cb) & 63) as usize;
        assert_eq!((parsed.slots[slot_idx] >> 12) & 0xF_FFFF, 1);

        // 4-probe overflow on num_slots = 4 with 5 distinct boards
        let mut full = Vht2Builder::new(4).unwrap();
        let mut inserted = Vec::new();
        let mut cand = 100u64;
        while inserted.len() < 4 {
            let cb = canon_board(cand);
            cand += 1;
            if !inserted.contains(&cb) {
                full.insert_board_strict(cb, 128, 1).unwrap();
                inserted.push(cb);
            }
        }
        loop {
            let cb5 = canon_board(cand);
            cand += 1;
            if !inserted.contains(&cb5) {
                assert!(full.insert_board_strict(cb5, 128, 1).is_err());
                break;
            }
        }

        // Duplicate canonical key rejection & cmask4==0 rejection
        let mut dup = Vht2Builder::new(16).unwrap();
        assert!(dup.insert_board_strict(zero_cb, 10, 0).is_err());
        dup.insert_board_strict(zero_cb, 10, 1).unwrap();
        assert!(dup.insert_board_strict(fsym(zero_cb, 5), 10, 1).is_err());

        // Negative header checks
        let mut bad_floor = bytes.clone();
        bad_floor[24..28].copy_from_slice(&(-2999i32).to_le_bytes());
        assert!(Vht2Table::from_bytes(&bad_floor).is_err());

        let mut bad_res = bytes.clone();
        bad_res[28] = 1;
        assert!(Vht2Table::from_bytes(&bad_res).is_err());

        let mut bad_slots = bytes.clone();
        bad_slots[8..16].copy_from_slice(&3u64.to_le_bytes());
        assert!(Vht2Table::from_bytes(&bad_slots).is_err());

        // encode_log_quad_u8 roundtrip sanity
        assert_eq!(encode_log_quad_u8(-30.0, -30.0), 0);
        assert_eq!(encode_log_quad_u8(0.0, -30.0), 255);
        assert_eq!(encode_log_quad_u8(f32::NAN, -30.0), 0);
        for q in [1u8, 64, 128, 200, 254, 255] {
            let l = decode_quad_log_f32(q);
            let q2 = encode_log_quad_u8(l, -30.0);
            assert!((q as i32 - q2 as i32).abs() <= 1, "q={q}, l={l}, q2={q2}");
        }
    }
}
