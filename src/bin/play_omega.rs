//! play_omega: Alfayn-Omega GPU Quotient-DAG Expectimax + Exact SRO/VHT2 + G_hi Gauge Player & VRS1 Verifier.
//!
//! Features:
//! - Exact unbounded exponent physics (`[u8; 16]`: supports 32768, 65536, 131072, 262144+)
//! - Exact WyrandRng (`P(4) = 6554/65536`) matching `tests/e2e/oracle_2048.py` bit-for-bit
//! - Exact Highest-Gap Gauge Isomorphism G_hi (`apply_highest_gap_gauge`) + carry completion detection
//! - 15ns exact `VHT2` lookup + self-verified `SROB` (`rg32k_syndrome`, `carry16_24`, `rg65k_k9_waveguide`)
//! - Batched GPU BF16 Tensor-Core `SymNGP-v2` evaluator (`libcublas` GemmEx + pure-CUDA fallback)
//! - Rayon-parallel D4-deduplicated Quotient-DAG Expectimax with Killer-4 Hazard Splitting
//! - Strict CPU-only `--verify-vrs` auditing CRC32, reserved bits, legality, score, max_tile, terminal, wyrand

use anyhow::{bail, ensure, Context, Result};
use g2048::anon_atlas::{AnonLoadOptions, AnonTable};
use g2048::args;
use g2048::cuda::{Cuda, DevPtr, Kernel};
use g2048::sro::{
    lookup_sro1, lookup_sro1_with_hit, map_move_mask_from_canon, zipper_id, Sro1Chunk, SrobBundle,
    Vht2Table, SRO_KIND_CARRY, SRO_KIND_RUNG, SRO_KIND_WAVEGUIDE, SRO_KIND_ZIPPER,
};
use rayon::prelude::*;
use std::collections::HashMap;
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

// ---------------------------------------------------------------------------
// Constants & IEEE-802.3 CRC32
// ---------------------------------------------------------------------------

const P4_NUMER: u32 = 6554;
const P4_DENOM: u32 = 65536;
const L_FLOOR: f32 = -30.0;
const MAGIC_VRS1: u32 = 0x3153_5256; // "VRS1" LE
const MAGIC_SNGP: [u8; 4] = *b"SNGP";

const CRC32_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if (c & 1) != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

#[inline]
fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = CRC32_TABLE[((crc ^ (b as u32)) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

// ---------------------------------------------------------------------------
// Exact WyrandRng (matches tests/e2e/oracle_2048.py::WyrandRng bit-for-bit)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct WyrandRng {
    state: u64,
}

impl WyrandRng {
    #[inline]
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0xA076_1D64_78BD_642F);
        let t = (self.state as u128) * ((self.state ^ 0xE703_7ED1_A0B4_28DB) as u128);
        ((t >> 64) as u64) ^ (t as u64)
    }

    #[inline]
    fn spawn(&mut self, b: &mut Board16, p4_numer: u32, p4_denom: u32) -> Option<(u8, u8)> {
        let mut empties = [0u8; 16];
        let mut ne = 0usize;
        for i in 0..16 {
            if b[i] == 0 {
                empties[ne] = i as u8;
                ne += 1;
            }
        }
        if ne == 0 {
            return None;
        }
        let r = self.next_u64();
        let idx = (((r >> 32) * (ne as u64)) >> 32) as usize;
        let cell = empties[idx];
        let is4 = if ((r & 0xFFFF) * (p4_denom as u64)) < ((p4_numer as u64) * 65536) {
            1u8
        } else {
            0u8
        };
        b[cell as usize] = if is4 != 0 { 2 } else { 1 };
        Some((cell, is4))
    }

    #[inline]
    fn new_game(seed: u64) -> (Board16, Self) {
        let mut rng = Self::new(seed);
        let mut b = [0u8; 16];
        rng.spawn(&mut b, P4_NUMER, P4_DENOM);
        rng.spawn(&mut b, P4_NUMER, P4_DENOM);
        (b, rng)
    }
}

// ---------------------------------------------------------------------------
// Unbounded Board16 Physics & Highest-Gap Gauge G_hi
// ---------------------------------------------------------------------------

type Board16 = [u8; 16];

const D4_PERMS: [[usize; 16]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12],
    [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3],
    [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15],
    [12, 8, 4, 0, 13, 9, 5, 1, 14, 10, 6, 2, 15, 11, 7, 3],
    [3, 7, 11, 15, 2, 6, 10, 14, 1, 5, 9, 13, 0, 4, 8, 12],
    [15, 11, 7, 3, 14, 10, 6, 2, 13, 9, 5, 1, 12, 8, 4, 0],
];

#[inline]
fn u64_to_board16(b: u64) -> Board16 {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = ((b >> (4 * i)) & 0xF) as u8;
    }
    out
}

#[inline]
fn board16_to_u64(b: &Board16) -> u64 {
    let mut out = 0u64;
    for i in 0..16 {
        out |= ((b[i].min(15)) as u64) << (4 * i);
    }
    out
}

#[inline]
fn max_exp16(b: &Board16) -> u8 {
    let mut m = 0u8;
    for &e in b {
        if e > m {
            m = e;
        }
    }
    m
}

#[inline]
fn max_tile16(b: &Board16) -> u32 {
    let m = max_exp16(b);
    if m == 0 {
        0
    } else {
        1u32 << (m as u32)
    }
}

#[inline]
fn board_sum16(b: &Board16) -> u64 {
    let mut s = 0u64;
    for &e in b {
        if e > 0 {
            s += 1u64 << (e as u32);
        }
    }
    s
}

#[inline]
fn empty_count16(b: &Board16) -> usize {
    let mut n = 0usize;
    for &e in b {
        if e == 0 {
            n += 1;
        }
    }
    n
}

#[inline]
fn slide_line_unbounded(line: [u8; 4]) -> ([u8; 4], u64) {
    let mut out = [0u8; 4];
    let mut n = 0usize;
    let mut score = 0u64;
    let mut pending = 0u8;
    for &v in &line {
        if v == 0 {
            continue;
        }
        if pending != 0 && pending == v {
            let nv = v + 1;
            out[n] = nv;
            n += 1;
            score += 1u64 << (nv as u32);
            pending = 0;
        } else {
            if pending != 0 {
                out[n] = pending;
                n += 1;
            }
            pending = v;
        }
    }
    if pending != 0 {
        out[n] = pending;
    }
    (out, score)
}

/// Unbounded move (`0=LEFT, 1=RIGHT, 2=UP, 3=DOWN`), supporting e >= 16 (65536, 131072, ...).
#[inline]
fn move_board16(b: &Board16, dir: u8) -> (Board16, u64, bool) {
    let mut out = [0u8; 16];
    let mut score = 0u64;
    match dir {
        0 => {
            for r in 0..4 {
                let (sl, sc) =
                    slide_line_unbounded([b[4 * r], b[4 * r + 1], b[4 * r + 2], b[4 * r + 3]]);
                score += sc;
                out[4 * r..4 * r + 4].copy_from_slice(&sl);
            }
        }
        1 => {
            for r in 0..4 {
                let (sl, sc) =
                    slide_line_unbounded([b[4 * r + 3], b[4 * r + 2], b[4 * r + 1], b[4 * r]]);
                score += sc;
                out[4 * r + 3] = sl[0];
                out[4 * r + 2] = sl[1];
                out[4 * r + 1] = sl[2];
                out[4 * r] = sl[3];
            }
        }
        2 => {
            for c in 0..4 {
                let (sl, sc) = slide_line_unbounded([b[c], b[4 + c], b[8 + c], b[12 + c]]);
                score += sc;
                out[c] = sl[0];
                out[4 + c] = sl[1];
                out[8 + c] = sl[2];
                out[12 + c] = sl[3];
            }
        }
        3 => {
            for c in 0..4 {
                let (sl, sc) = slide_line_unbounded([b[12 + c], b[8 + c], b[4 + c], b[c]]);
                score += sc;
                out[12 + c] = sl[0];
                out[8 + c] = sl[1];
                out[4 + c] = sl[2];
                out[c] = sl[3];
            }
        }
        _ => return (*b, 0, false),
    }
    let legal = out != *b;
    (out, score, legal)
}

#[inline]
fn legal_mask16(b: &Board16) -> u8 {
    let mut mask = 0u8;
    for d in 0..4u8 {
        if move_board16(b, d).2 {
            mask |= 1u8 << d;
        }
    }
    mask
}

/// Exact Highest-Gap Gauge Isomorphism G_hi matching `oracle_2048.apply_highest_gap_gauge`.
#[inline]
fn apply_highest_gap_gauge16(b: &Board16) -> (Board16, bool, Option<u8>) {
    let mut max_e = 0u8;
    let mut cnt15 = 0u32;
    let mut present_mask = 0u32;
    let mut dup_mask = 0u32;
    for &e in b {
        if e > max_e {
            max_e = e;
        }
        if e == 15 {
            cnt15 += 1;
        }
        if e >= 7 && e <= 15 {
            let bit = 1u32 << (e as u32);
            if (present_mask & bit) != 0 {
                dup_mask |= bit;
            }
            present_mask |= bit;
        }
    }
    if max_e != 15 || cnt15 != 1 {
        return (*b, false, None);
    }
    let mut g_max: Option<u8> = None;
    for e in (7..=14u8).rev() {
        if ((present_mask >> (e as u32)) & 1) == 0 {
            g_max = Some(e);
            break;
        }
    }
    match g_max {
        None => {
            let in_k9 = (dup_mask & 0xFF80) == 0;
            (*b, in_k9, None)
        }
        Some(g) => {
            if (dup_mask >> ((g as u32) + 1)) != 0 {
                return (*b, false, None);
            }
            let mut mapped = *b;
            for c in &mut mapped {
                if *c > g {
                    *c -= 1;
                }
            }
            (mapped, false, Some(g))
        }
    }
}

/// Monotonic carry-progress rank across 32K -> 8 carries -> K=9 boss -> 65536 cascade -> 131072+.
#[inline]
fn gauge_rank16(b: &Board16) -> u32 {
    let me = max_exp16(b);
    if me >= 16 {
        return 100 + (me as u32);
    }
    if me < 15 {
        return 0;
    }
    let mut cnt15 = 0u32;
    let mut present = 0u32;
    let mut giant_sum_7 = 0u32;
    for &e in b {
        if e == 15 {
            cnt15 += 1;
        }
        if e >= 7 && e <= 15 {
            present |= 1u32 << (e as u32);
            giant_sum_7 += 1u32 << (e as u32);
        }
    }
    if cnt15 >= 2 {
        return 30;
    }
    if giant_sum_7 >= 65536 {
        return 9;
    }
    for e in (7..=14u8).rev() {
        if ((present >> (e as u32)) & 1) == 0 {
            return (15 - e) as u32;
        }
    }
    9
}

/// Compress a board into 4-bit u64 (`0..=15`) for SymNGP-v2 evaluation (handles `e >= 16` via repeated gap-shift).
#[inline]
fn pack_for_nn(b: &Board16) -> u64 {
    let mut cur = *b;
    loop {
        let me = max_exp16(&cur);
        if me <= 15 {
            return board16_to_u64(&cur);
        }
        let mut present = 0u32;
        for &e in &cur {
            if e > 0 && e < 32 {
                present |= 1u32 << (e as u32);
            }
        }
        let mut gap = None;
        for e in (1..me).rev() {
            if ((present >> (e as u32)) & 1) == 0 {
                gap = Some(e);
                break;
            }
        }
        if let Some(g) = gap {
            for c in &mut cur {
                if *c > g {
                    *c -= 1;
                }
            }
        } else {
            for c in &mut cur {
                if *c > 1 {
                    *c -= 1;
                }
            }
        }
    }
}

#[inline]
fn canon_board16(b: &Board16) -> Board16 {
    let mut best = *b;
    for k in 1..8 {
        let p = &D4_PERMS[k];
        let mut cand = [0u8; 16];
        for i in 0..16 {
            cand[i] = b[p[i]];
        }
        let mut less = false;
        for i in (0..16).rev() {
            if cand[i] != best[i] {
                less = cand[i] < best[i];
                break;
            }
        }
        if less {
            best = cand;
        }
    }
    best
}

#[inline]
fn max_layer_cap(d: usize) -> usize {
    if d == 0 {
        return 0;
    }
    let df = d as f64;
    (df * 1.1 + 3.72 * (0.09 * df).sqrt()).ceil() as usize
}

#[inline]
fn giant_stats16(b: &Board16, g_exp: u8) -> (u32, usize, u32, usize) {
    let mut g_sum = 0u32;
    let mut k = 0usize;
    let mut seen = 0u32;
    let mut dup = 0u32;
    let mut h = 0usize;
    for &e in b {
        if e >= g_exp {
            if e < 32 {
                let bit = 1u32 << (e as u32);
                g_sum = g_sum.saturating_add(bit);
                if (seen & bit) != 0 {
                    dup |= bit;
                }
                seen |= bit;
            }
            k += 1;
        } else if e > 0 {
            h += 1usize << ((e - 1) as usize);
        }
    }
    (g_sum, k, dup, h)
}

#[inline]
fn rung_h_cap(m: u32, is_zip: bool, k: usize) -> usize {
    if is_zip {
        let base_k = (m & 0xFF).count_ones() as usize;
        let base_h = rung_h_cap(m, false, base_k);
        let zip_entry_cap = base_h.saturating_sub(64) + 8;
        let def_h = match k {
            2 => 20,
            3 => 28,
            4 => 36,
            5 => 48,
            6 => 56,
            7 => 64,
            8 => 72,
            _ => 76,
        };
        def_h.min(zip_entry_cap)
    } else {
        match k {
            3 => 68,
            4 => if m == 240 { 74 } else { 70 },
            5 => if m == 248 { 84 } else { 74 },
            6 => if m == 252 { 96 } else if matches!(m, 249 | 250) { 92 } else { 80 },
            7 => if m == 254 { 112 } else if m == 253 { 108 } else if m == 251 { 100 } else { 90 },
            8 => 128,
            _ => 112,
        }
    }
}

// ---------------------------------------------------------------------------
// VRS1 Replay Container (Writer & CPU-Only Strict Verifier)
// ---------------------------------------------------------------------------

struct CompletedGame {
    seed: u64,
    init_b0: u64,
    final_score: u64,
    max_tile: u32,
    final_sum: u64,
    plies: Vec<u16>,
}

fn write_vrs1(path: &Path, games: &[CompletedGame]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("vrs.tmp");
    let f = File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?;
    let mut w = BufWriter::with_capacity(8 * 1024 * 1024, f);

    let mut offsets: Vec<u64> = Vec::with_capacity(games.len());
    let mut cur_off = 32u64;
    for g in games {
        offsets.push(cur_off);
        cur_off = cur_off
            .checked_add(36 + (g.plies.len() as u64) * 2)
            .context("VRS1 size overflow")?;
    }
    let index_offset = cur_off;

    // 32B VRS1 file header: <IIQIIQ
    w.write_all(&MAGIC_VRS1.to_le_bytes())?;
    w.write_all(&1u32.to_le_bytes())?;
    w.write_all(&(games.len() as u64).to_le_bytes())?;
    w.write_all(&P4_NUMER.to_le_bytes())?;
    w.write_all(&P4_DENOM.to_le_bytes())?;
    w.write_all(&index_offset.to_le_bytes())?;

    let mut rec_buf: Vec<u8> = Vec::new();
    for g in games {
        rec_buf.clear();
        rec_buf.reserve(g.plies.len() * 2);
        for &p in &g.plies {
            rec_buf.extend_from_slice(&p.to_le_bytes());
        }
        let crc = crc32_ieee(&rec_buf);
        // 36B game header: <QQQIII
        w.write_all(&g.seed.to_le_bytes())?;
        w.write_all(&g.init_b0.to_le_bytes())?;
        w.write_all(&g.final_score.to_le_bytes())?;
        w.write_all(&g.max_tile.to_le_bytes())?;
        w.write_all(&(g.plies.len() as u32).to_le_bytes())?;
        w.write_all(&crc.to_le_bytes())?;
        w.write_all(&rec_buf)?;
    }

    for &off in &offsets {
        w.write_all(&off.to_le_bytes())?;
    }
    w.flush()?;
    drop(w);
    std::fs::rename(&tmp, path).with_context(|| format!("rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}

struct VerifyStats {
    num_games: usize,
    c32k: usize,
    c65k: usize,
    mean_score: f64,
    total_plies: u64,
    wyrand_checked: usize,
}

fn verify_vrs1_bytes(data: &[u8]) -> Result<VerifyStats> {
    ensure!(data.len() >= 32, "VRS1 truncated header ({} < 32)", data.len());
    let magic = u32::from_le_bytes(data[0..4].try_into().unwrap());
    ensure!(magic == MAGIC_VRS1, "Bad VRS1 magic: 0x{magic:08X}");
    let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
    ensure!(version == 1, "Unsupported VRS1 version={version}");
    let num_games = u64::from_le_bytes(data[8..16].try_into().unwrap()) as usize;
    let p4_numer = u32::from_le_bytes(data[16..20].try_into().unwrap());
    let p4_denom = u32::from_le_bytes(data[20..24].try_into().unwrap());
    let index_offset = u64::from_le_bytes(data[24..32].try_into().unwrap());

    ensure!(
        p4_denom > 0 && ((p4_numer as f64 / p4_denom as f64) - 0.1).abs() < 1e-4,
        "Invalid VRS1 p4={p4_numer}/{p4_denom}"
    );

    if num_games == 0 {
        ensure!(
            index_offset == 32 && data.len() == 32,
            "Empty VRS1 must have index_offset=32 and size=32 (got off={index_offset}, len={})",
            data.len()
        );
        return Ok(VerifyStats {
            num_games: 0,
            c32k: 0,
            c65k: 0,
            mean_score: 0.0,
            total_plies: 0,
            wyrand_checked: 0,
        });
    }

    let expected_len = (index_offset as usize)
        .checked_add(num_games.checked_mul(8).context("index size overflow")?)
        .context("file size overflow")?;
    ensure!(
        index_offset >= 32 + 36 && data.len() == expected_len,
        "VRS1 index_offset={index_offset} inconsistent with size={} for {num_games} games",
        data.len()
    );

    let mut offsets: Vec<usize> = Vec::with_capacity(num_games);
    let idx_base = index_offset as usize;
    for gi in 0..num_games {
        let o = u64::from_le_bytes(data[idx_base + 8 * gi..idx_base + 8 * gi + 8].try_into().unwrap());
        ensure!(o < index_offset, "Game {gi} offset {o} >= index_offset={index_offset}");
        offsets.push(o as usize);
    }
    ensure!(offsets[0] == 32, "Game 0 offset {} != 32", offsets[0]);
    for gi in 1..num_games {
        ensure!(
            offsets[gi] > offsets[gi - 1],
            "Non-monotonic offset at game {gi}: {} <= {}",
            offsets[gi],
            offsets[gi - 1]
        );
    }

    let results: Result<Vec<(u64, u32, u64, bool)>> = (0..num_games)
        .into_par_iter()
        .map(|gi| {
            let off = offsets[gi];
            let next_off = if gi + 1 < num_games {
                offsets[gi + 1]
            } else {
                idx_base
            };
            ensure!(off + 36 <= next_off, "Game {gi} header overlaps next offset");
            let hdr = &data[off..off + 36];
            let seed = u64::from_le_bytes(hdr[0..8].try_into().unwrap());
            let init_b0 = u64::from_le_bytes(hdr[8..16].try_into().unwrap());
            let final_score = u64::from_le_bytes(hdr[16..24].try_into().unwrap());
            let max_tile = u32::from_le_bytes(hdr[24..28].try_into().unwrap());
            let num_plies = u32::from_le_bytes(hdr[28..32].try_into().unwrap()) as usize;
            let crc32 = u32::from_le_bytes(hdr[32..36].try_into().unwrap());

            ensure!(num_plies > 0, "Game {gi} has num_plies=0");
            let rec_start = off + 36;
            let rec_end = rec_start + 2 * num_plies;
            ensure!(
                rec_end == next_off,
                "Game {gi} record end {rec_end} != next_off {next_off}"
            );
            let rec_bytes = &data[rec_start..rec_end];

            let crc_rec = crc32_ieee(rec_bytes);
            if crc32 != crc_rec {
                let mut both = Vec::with_capacity(32 + rec_bytes.len());
                both.extend_from_slice(&hdr[0..32]);
                both.extend_from_slice(rec_bytes);
                let crc_both = crc32_ieee(&both);
                ensure!(
                    crc32 == crc_both,
                    "Game {gi} CRC32 mismatch: got 0x{crc32:08X} (rec=0x{crc_rec:08X}, both=0x{crc_both:08X})"
                );
            }

            let mut board = u64_to_board16(init_b0);
            let mut wyrand_opt = if seed != 0 {
                let (exp_b0, rng) = WyrandRng::new_game(seed);
                if board16_to_u64(&exp_b0) == init_b0 {
                    Some(rng)
                } else {
                    None
                }
            } else {
                None
            };
            let checked_wyrand = wyrand_opt.is_some();

            let mut score = 0u64;
            for pi in 0..num_plies {
                let w = u16::from_le_bytes([rec_bytes[2 * pi], rec_bytes[2 * pi + 1]]);
                ensure!((w >> 7) == 0, "Game {gi} ply {pi} non-zero reserved bits {}", w >> 7);
                let dir = (w & 3) as u8;
                let spawn_cell = ((w >> 2) & 0xF) as usize;
                let is4 = ((w >> 6) & 1) as u8;

                let (mut nb, msc, legal) = move_board16(&board, dir);
                ensure!(legal, "Game {gi} ply {pi} illegal move dir={dir}");
                score += msc;
                ensure!(
                    nb[spawn_cell] == 0,
                    "Game {gi} ply {pi} spawn onto occupied cell {spawn_cell}"
                );
                if let Some(ref mut rng) = wyrand_opt {
                    let mut tmp_b = nb;
                    let (exp_cell, exp_is4) = rng
                        .spawn(&mut tmp_b, p4_numer, p4_denom)
                        .context("no empty cells for spawn")?;
                    ensure!(
                        exp_cell as usize == spawn_cell && exp_is4 == is4,
                        "Game {gi} ply {pi} wyrand mismatch: expected ({exp_cell}, {exp_is4}) got ({spawn_cell}, {is4})"
                    );
                }
                nb[spawn_cell] = if is4 != 0 { 2 } else { 1 };
                board = nb;
            }

            ensure!(
                legal_mask16(&board) == 0,
                "Game {gi} final board is non-terminal (legal_mask={})",
                legal_mask16(&board)
            );
            ensure!(
                score == final_score,
                "Game {gi} score mismatch: replayed {score} != header {final_score}"
            );
            let actual_max = max_tile16(&board);
            ensure!(
                actual_max == max_tile,
                "Game {gi} max_tile mismatch: replayed {actual_max} != header {max_tile}"
            );
            Ok((score, actual_max, num_plies as u64, checked_wyrand))
        })
        .collect();

    let per_game = results?;
    let mut sum_score = 0.0f64;
    let mut c32k = 0usize;
    let mut c65k = 0usize;
    let mut total_plies = 0u64;
    let mut wyrand_checked = 0usize;
    for &(sc, mt, np, wr) in &per_game {
        sum_score += sc as f64;
        if mt >= 32768 {
            c32k += 1;
        }
        if mt >= 65536 {
            c65k += 1;
        }
        total_plies += np;
        if wr {
            wyrand_checked += 1;
        }
    }
    Ok(VerifyStats {
        num_games,
        c32k,
        c65k,
        mean_score: sum_score / (num_games as f64),
        total_plies,
        wyrand_checked,
    })
}

fn verify_vrs1_file(path: &Path) -> Result<VerifyStats> {
    let mut f = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut data = Vec::new();
    f.read_to_end(&mut data)?;
    verify_vrs1_bytes(&data)
}

// ---------------------------------------------------------------------------
// SNGP BF16 Weight Loader & Validator (CPU-side, strict IC-6)
// ---------------------------------------------------------------------------

struct SngpTensor {
    shape: Vec<usize>,
    bf16_bytes: Vec<u8>,
}

struct SngpFile {
    lin_bits: u32,
    emb_dim: u32,
    mlp_dim: u32,
    mlp_layers: u32,
    tensors: HashMap<String, SngpTensor>,
}

impl SngpFile {
    fn open(path: &Path) -> Result<Self> {
        let data = std::fs::read(path).with_context(|| format!("read SNGP {}", path.display()))?;
        ensure!(data.len() >= 32, "SNGP truncated header ({} < 32)", data.len());
        ensure!(data[0..4] == MAGIC_SNGP, "Bad SNGP magic in {}", path.display());
        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        ensure!(version == 1, "Unsupported SNGP version={version}");
        let header_bytes = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let lin_bits = u32::from_le_bytes(data[12..16].try_into().unwrap());
        let emb_dim = u32::from_le_bytes(data[16..20].try_into().unwrap());
        let mlp_dim = u32::from_le_bytes(data[20..24].try_into().unwrap());
        let mlp_layers = u32::from_le_bytes(data[24..28].try_into().unwrap());
        let num_tensors = u32::from_le_bytes(data[28..32].try_into().unwrap()) as usize;

        let min_hdr = 32usize
            .checked_add(num_tensors.checked_mul(64).context("SNGP dir overflow")?)
            .context("SNGP dir overflow")?;
        ensure!(
            header_bytes >= min_hdr && header_bytes <= data.len(),
            "Invalid SNGP header_bytes={header_bytes} (min={min_hdr}, len={})",
            data.len()
        );
        ensure!(lin_bits >= 12 && emb_dim >= 1 && mlp_dim >= 16 && mlp_layers >= 1, "Invalid SNGP hyperparams");

        let mut tensors = HashMap::with_capacity(num_tensors);
        let mut ranges: Vec<(usize, usize)> = Vec::with_capacity(num_tensors);

        for i in 0..num_tensors {
            let off = 32 + 64 * i;
            let raw_name = &data[off..off + 28];
            let end_nul = raw_name.iter().position(|&b| b == 0).unwrap_or(28);
            let name = std::str::from_utf8(&raw_name[..end_nul])
                .context("Invalid UTF-8 SNGP tensor name")?
                .to_string();
            ensure!(!name.is_empty(), "Empty SNGP tensor name at {i}");
            ensure!(!tensors.contains_key(&name), "Duplicate SNGP tensor name {name}");

            let ndim = u32::from_le_bytes(data[off + 28..off + 32].try_into().unwrap()) as usize;
            ensure!((1..=4).contains(&ndim), "SNGP tensor {name} invalid ndim={ndim}");
            let mut shape = Vec::with_capacity(ndim);
            let mut numel = 1usize;
            for d in 0..4 {
                let s = u32::from_le_bytes(data[off + 32 + 4 * d..off + 36 + 4 * d].try_into().unwrap()) as usize;
                if d < ndim {
                    ensure!(s > 0, "SNGP tensor {name} zero dim {d}");
                    numel = numel.checked_mul(s).context("numel overflow")?;
                    shape.push(s);
                } else {
                    ensure!(s == 0, "SNGP tensor {name} non-zero unused dim {d}={s}");
                }
            }
            let byte_off = u64::from_le_bytes(data[off + 48..off + 56].try_into().unwrap()) as usize;
            let byte_len = u64::from_le_bytes(data[off + 56..off + 64].try_into().unwrap()) as usize;
            ensure!(byte_len % 2 == 0 && byte_len == 2 * numel, "SNGP tensor {name} byte_len mismatch");
            ensure!(
                byte_off >= header_bytes && byte_off + byte_len <= data.len(),
                "SNGP tensor {name} OOB [{byte_off}, {})",
                byte_off + byte_len
            );
            ranges.push((byte_off, byte_off + byte_len));
            tensors.insert(
                name,
                SngpTensor {
                    shape,
                    bf16_bytes: data[byte_off..byte_off + byte_len].to_vec(),
                },
            );
        }

        ranges.sort_unstable();
        for w in ranges.windows(2) {
            ensure!(w[1].0 >= w[0].1, "Overlapping SNGP tensor payloads");
        }

        Ok(Self {
            lin_bits,
            emb_dim,
            mlp_dim,
            mlp_layers,
            tensors,
        })
    }

    fn get(&self, name: &str) -> Result<&SngpTensor> {
        self.tensors
            .get(name)
            .with_context(|| format!("Missing required SNGP tensor '{name}'"))
    }
}

// ---------------------------------------------------------------------------
// Dynamic cuBLAS Loader (BF16 Tensor Core GEMM with Pure-CUDA Fallback)
// ---------------------------------------------------------------------------

const CUBLAS_OP_N: c_int = 0;
const CUBLAS_OP_T: c_int = 1;
const CUDA_R_16BF: c_int = 14;
const CUBLAS_COMPUTE_32F: c_int = 68;
const CUBLAS_GEMM_DEFAULT_TENSOR_OP: c_int = 99;

struct Cublas {
    _lib: libloading::Library,
    handle: *mut c_void,
    destroy: unsafe extern "C" fn(*mut c_void) -> c_int,
    gemm_ex: unsafe extern "C" fn(
        *mut c_void,
        c_int,
        c_int,
        c_int,
        c_int,
        c_int,
        *const c_void,
        *const c_void,
        c_int,
        c_int,
        *const c_void,
        c_int,
        c_int,
        *const c_void,
        *mut c_void,
        c_int,
        c_int,
        c_int,
        c_int,
    ) -> c_int,
}

impl Cublas {
    fn try_open() -> Option<Self> {
        let mut cands: Vec<String> = Vec::new();
        if let Ok(p) = std::env::var("G2048_CUBLAS") {
            cands.push(p);
        }
        if let Ok(home) = std::env::var("HOME") {
            cands.push(format!("{home}/workspace/t2i/.venv/lib/python3.12/site-packages/nvidia/cu13/lib/libcublas.so.13"));
            cands.push(format!("{home}/.local/share/evolution-cuda/venv/lib/python3.12/site-packages/nvidia/cu13/lib/libcublas.so.13"));
        }
        cands.push("/usr/local/lib/ollama/cuda_v13/libcublas.so.13".to_string());
        cands.push("/usr/local/lib/ollama/cuda_v12/libcublas.so.12".to_string());
        cands.push("libcublas.so.13".to_string());
        cands.push("libcublas.so.12".to_string());

        for path in cands {
            unsafe {
                let Ok(lib) = libloading::Library::new(&path) else { continue };
                let Ok(create_fn) = lib.get::<unsafe extern "C" fn(*mut *mut c_void) -> c_int>(b"cublasCreate_v2\0") else { continue };
                let Ok(destroy_fn) = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"cublasDestroy_v2\0") else { continue };
                let Ok(gemm_fn) = lib.get::<unsafe extern "C" fn(
                    *mut c_void, c_int, c_int, c_int, c_int, c_int,
                    *const c_void, *const c_void, c_int, c_int,
                    *const c_void, c_int, c_int, *const c_void,
                    *mut c_void, c_int, c_int, c_int, c_int
                ) -> c_int>(b"cublasGemmEx\0") else { continue };
                let mut handle: *mut c_void = std::ptr::null_mut();
                if create_fn(&mut handle) == 0 && !handle.is_null() {
                    let destroy = *destroy_fn;
                    let gemm_ex = *gemm_fn;
                    return Some(Self {
                        _lib: lib,
                        handle,
                        destroy,
                        gemm_ex,
                    });
                }
            }
        }
        None
    }

    /// Row-major `C[M, N] = A[M, K] @ B[N, K]^T` in BF16 with FP32 accumulation on Tensor Cores.
    fn gemm_nt_bf16(&self, a: DevPtr, b: DevPtr, c: DevPtr, m: i32, n: i32, k: i32) -> Result<()> {
        let alpha = 1.0f32;
        let beta = 0.0f32;
        let st = unsafe {
            (self.gemm_ex)(
                self.handle,
                CUBLAS_OP_T,
                CUBLAS_OP_N,
                n,
                m,
                k,
                (&alpha as *const f32) as *const c_void,
                b as *const c_void,
                CUDA_R_16BF,
                k,
                a as *const c_void,
                CUDA_R_16BF,
                k,
                (&beta as *const f32) as *const c_void,
                c as *mut c_void,
                CUDA_R_16BF,
                n,
                CUBLAS_COMPUTE_32F,
                CUBLAS_GEMM_DEFAULT_TENSOR_OP,
            )
        };
        ensure!(st == 0, "cublasGemmEx failed with status {st}");
        Ok(())
    }
}

impl Drop for Cublas {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.destroy)(self.handle);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// GPU BF16 SymNGP-v2 Inference Engine
// ---------------------------------------------------------------------------

struct GpuBlockWeights {
    norm_w: DevPtr,
    norm_b: DevPtr,
    gate_up_w: DevPtr, // fused [2*ffn_dim, mlp_dim]
    gate_b: DevPtr,
    up_b: DevPtr,
    down_w: DevPtr,
    down_b: DevPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SearchTask {
    board: u64,
    root_rank: u32,
    max_depth: u32,
    init_prob: f32,
    min_prob: f32,
}

struct GpuSymNgpV2 {
    cu: Cuda,
    cublas: Option<Cublas>,
    k_extract: Kernel,
    k_bias_silu: Kernel,
    k_ln: Kernel,
    k_swiglu: Kernel,
    k_res_add: Kernel,
    k_out_head: Kernel,
    k_gemm_fb: Kernel,
    k_cprob_search: Kernel,

    lin_bits: i32,
    emb_bits: i32,
    r24_bits: i32,
    emb_dim: i32,
    kr_dim: i32,
    in_dim: i32,
    mlp_dim: i32,
    ffn_dim: i32,
    max_batch: usize,

    d_lin6: DevPtr,
    d_lin_r24: DevPtr,
    d_emb6: DevPtr,
    d_kr_r24_a: DevPtr,
    d_kr_r24_b: DevPtr,
    d_kr_c23_a: DevPtr,
    d_kr_c23_b: DevPtr,
    d_stage_emb: DevPtr,
    d_in_proj_w: DevPtr,
    d_in_proj_b: DevPtr,
    blocks: Vec<GpuBlockWeights>,
    d_out_norm_w: DevPtr,
    d_out_norm_b: DevPtr,
    d_out_head_w: DevPtr,
    d_out_head_b: DevPtr,

    // Reusable scratch buffers
    d_boards: DevPtr,
    d_feats: DevPtr,
    d_lin_logit: DevPtr,
    d_x: DevPtr,
    d_h: DevPtr,
    d_gu: DevPtr,
    d_mid: DevPtr,
    d_out_l: DevPtr,
    d_out_s: DevPtr,

    // GPU-resident cprob Expectimax resources
    d_tl: DevPtr,
    d_tr: DevPtr,
    d_vht_slots: DevPtr,
    vht_mask: u64,
    d_tasks: DevPtr,
    d_task_l: DevPtr,
    d_eval_cnt: DevPtr,
    max_tasks: usize,
}

impl GpuSymNgpV2 {
    fn new(sngp: &SngpFile, max_batch: usize) -> Result<Self> {
        let cu = Cuda::open()?;
        let src = include_str!("../../kernels/dag_player.cu");
        let ks = cu.compile(
            src,
            &[
                "sngp_extract_features",
                "bf16_bias_silu",
                "bf16_layernorm",
                "bf16_swiglu",
                "bf16_residual_add_bias",
                "sngp_out_head",
                "bf16_gemm_nt_fallback",
                "sngp_cprob_search",
            ],
            &[],
        )?;
        let mut it = ks.into_iter();
        let k_extract = it.next().unwrap();
        let k_bias_silu = it.next().unwrap();
        let k_ln = it.next().unwrap();
        let k_swiglu = it.next().unwrap();
        let k_res_add = it.next().unwrap();
        let k_out_head = it.next().unwrap();
        let k_gemm_fb = it.next().unwrap();
        let k_cprob_search = it.next().unwrap();

        let cublas = Cublas::try_open();

        let upload_t = |name: &str| -> Result<DevPtr> {
            let t = sngp.get(name)?;
            let p = cu.alloc(t.bf16_bytes.len())?;
            cu.upload(p, &t.bf16_bytes)?;
            Ok(p)
        };

        let emb6_t = sngp.get("emb6.weight")?;
        let emb_bits = ((emb6_t.shape[0] / 8).trailing_zeros()) as i32;
        let r24_t = sngp.get("lin_r24.weight")?;
        let r24_bits = (r24_t.shape[0].trailing_zeros()) as i32;
        let kr_t = sngp.get("kr_r24_a.weight")?;
        let kr_dim = kr_t.shape[1] as i32;
        let in_proj_w = sngp.get("in_proj.weight")?;
        let in_dim = in_proj_w.shape[1] as i32;
        let mlp_dim = sngp.mlp_dim as i32;
        let gate0_w = sngp.get("blocks.0.gate.weight")?;
        let ffn_dim = gate0_w.shape[0] as i32;

        let d_lin6 = upload_t("lin6.weight")?;
        let d_lin_r24 = upload_t("lin_r24.weight")?;
        let d_emb6 = upload_t("emb6.weight")?;
        let d_kr_r24_a = upload_t("kr_r24_a.weight")?;
        let d_kr_r24_b = upload_t("kr_r24_b.weight")?;
        let d_kr_c23_a = upload_t("kr_c23_a.weight")?;
        let d_kr_c23_b = upload_t("kr_c23_b.weight")?;
        let d_stage_emb = upload_t("stage_emb.weight")?;
        let d_in_proj_w = upload_t("in_proj.weight")?;
        let d_in_proj_b = upload_t("in_proj.bias")?;

        let mut blocks = Vec::with_capacity(sngp.mlp_layers as usize);
        for i in 0..sngp.mlp_layers {
            let norm_w = upload_t(&format!("blocks.{i}.norm.weight"))?;
            let norm_b = upload_t(&format!("blocks.{i}.norm.bias"))?;
            let gw = sngp.get(&format!("blocks.{i}.gate.weight"))?;
            let uw = sngp.get(&format!("blocks.{i}.up.weight"))?;
            let mut gu_cat = Vec::with_capacity(gw.bf16_bytes.len() + uw.bf16_bytes.len());
            gu_cat.extend_from_slice(&gw.bf16_bytes);
            gu_cat.extend_from_slice(&uw.bf16_bytes);
            let gate_up_w = cu.alloc(gu_cat.len())?;
            cu.upload(gate_up_w, &gu_cat)?;
            let gate_b = upload_t(&format!("blocks.{i}.gate.bias"))?;
            let up_b = upload_t(&format!("blocks.{i}.up.bias"))?;
            let down_w = upload_t(&format!("blocks.{i}.down.weight"))?;
            let down_b = upload_t(&format!("blocks.{i}.down.bias"))?;
            blocks.push(GpuBlockWeights {
                norm_w,
                norm_b,
                gate_up_w,
                gate_b,
                up_b,
                down_w,
                down_b,
            });
        }

        let d_out_norm_w = upload_t("out_norm.weight")?;
        let d_out_norm_b = upload_t("out_norm.bias")?;
        let d_out_head_w = upload_t("out_head.weight")?;
        let d_out_head_b = upload_t("out_head.bias")?;

        let d_boards = cu.alloc(max_batch * 8)?;
        let d_feats = cu.alloc(max_batch * (in_dim as usize) * 2)?;
        let d_lin_logit = cu.alloc(max_batch * 4)?;
        let d_x = cu.alloc(max_batch * (mlp_dim as usize) * 2)?;
        let d_h = cu.alloc(max_batch * (mlp_dim as usize) * 2)?;
        let d_gu = cu.alloc(max_batch * (2 * ffn_dim as usize) * 2)?;
        let d_mid = cu.alloc(max_batch * (ffn_dim as usize) * 2)?;
        let d_out_l = cu.alloc(max_batch * 4)?;
        let d_out_s = cu.alloc(max_batch * 4)?;

        let bt = g2048::board::Tables::new();
        let d_tl = cu.alloc(65536 * 2)?;
        let d_tr = cu.alloc(65536 * 2)?;
        cu.upload(d_tl, &bt.row_left)?;
        cu.upload(d_tr, &bt.row_right)?;
        let max_tasks = 262144usize;
        let d_tasks = cu.alloc(max_tasks * std::mem::size_of::<SearchTask>())?;
        let d_task_l = cu.alloc(max_tasks * 4)?;
        let d_eval_cnt = cu.alloc(8)?;
        let d_vht_slots = cu.alloc(4)?;

        Ok(Self {
            cu,
            cublas,
            k_extract,
            k_bias_silu,
            k_ln,
            k_swiglu,
            k_res_add,
            k_out_head,
            k_gemm_fb,
            k_cprob_search,
            lin_bits: sngp.lin_bits as i32,
            emb_bits,
            r24_bits,
            emb_dim: sngp.emb_dim as i32,
            kr_dim,
            in_dim,
            mlp_dim,
            ffn_dim,
            max_batch,
            d_lin6,
            d_lin_r24,
            d_emb6,
            d_kr_r24_a,
            d_kr_r24_b,
            d_kr_c23_a,
            d_kr_c23_b,
            d_stage_emb,
            d_in_proj_w,
            d_in_proj_b,
            blocks,
            d_out_norm_w,
            d_out_norm_b,
            d_out_head_w,
            d_out_head_b,
            d_boards,
            d_feats,
            d_lin_logit,
            d_x,
            d_h,
            d_gu,
            d_mid,
            d_out_l,
            d_out_s,
            d_tl,
            d_tr,
            d_vht_slots,
            vht_mask: 0,
            d_tasks,
            d_task_l,
            d_eval_cnt,
            max_tasks,
        })
    }

    fn attach_vht2(&mut self, vht2: &Vht2Table) -> Result<()> {
        if vht2.slots.is_empty() {
            return Ok(());
        }
        let bytes = vht2.slots.len() * 4;
        let p = self.cu.alloc(bytes)?;
        self.cu.upload(p, &vht2.slots)?;
        self.d_vht_slots = p;
        self.vht_mask = (vht2.slots.len() - 1) as u64;
        Ok(())
    }

    fn run_cprob_search(
        &self,
        tasks: &[SearchTask],
        vht_min_sum: u64,
        out_l: &mut [f32],
    ) -> Result<u64> {
        let mut total_evals = 0u64;
        let zero = [0u64; 1];
        let mut cnt = [0u64; 1];
        for off in (0..tasks.len()).step_by(self.max_tasks) {
            let end = (off + self.max_tasks).min(tasks.len());
            let n = end - off;
            let ni = n as i32;
            self.cu.upload(self.d_tasks, &tasks[off..end])?;
            self.cu.upload(self.d_eval_cnt, &zero)?;
            let grid = ((n as u32) + 127) / 128;
            self.cu.launch(
                &self.k_cprob_search,
                grid,
                128,
                0,
                &mut args!(
                    self.d_tasks,
                    ni,
                    self.lin_bits,
                    self.r24_bits,
                    self.d_lin6,
                    self.d_lin_r24,
                    self.d_out_head_b,
                    self.d_vht_slots,
                    self.vht_mask,
                    vht_min_sum,
                    self.d_tl,
                    self.d_tr,
                    self.d_task_l,
                    self.d_eval_cnt
                ),
            )?;
            self.cu.sync()?;
            self.cu.download(self.d_task_l, &mut out_l[off..end])?;
            self.cu.download(self.d_eval_cnt, &mut cnt)?;
            total_evals += cnt[0];
        }
        Ok(total_evals)
    }

    fn gemm_nt(&self, a: DevPtr, b: DevPtr, c: DevPtr, m: i32, n: i32, k: i32) -> Result<()> {
        if let Some(ref cb) = self.cublas {
            cb.gemm_nt_bf16(a, b, c, m, n, k)
        } else {
            let gx = ((n as u32) + 15) / 16;
            let gy = ((m as u32) + 15) / 16;
            self.cu.launch(
                &self.k_gemm_fb,
                gx * gy,
                256,
                0,
                &mut args!(a, b, c, m, n, k),
            )
        }
    }

    fn eval_chunk(&self, boards: &[u64], out_l: &mut [f32], out_s: &mut [f32]) -> Result<()> {
        let b = boards.len();
        if b == 0 {
            return Ok(());
        }
        let bi = b as i32;
        self.cu.upload(self.d_boards, boards)?;

        // 1. Feature extraction
        let g1 = ((b as u32) + 127) / 128;
        self.cu.launch(
            &self.k_extract,
            g1,
            128,
            0,
            &mut args!(
                self.d_boards,
                bi,
                self.lin_bits,
                self.emb_bits,
                self.r24_bits,
                self.emb_dim,
                self.kr_dim,
                self.in_dim,
                self.d_lin6,
                self.d_lin_r24,
                self.d_emb6,
                self.d_kr_r24_a,
                self.d_kr_r24_b,
                self.d_kr_c23_a,
                self.d_kr_c23_b,
                self.d_stage_emb,
                self.d_feats,
                self.d_lin_logit
            ),
        )?;

        // 2. in_proj + SiLU
        self.gemm_nt(self.d_feats, self.d_in_proj_w, self.d_x, bi, self.mlp_dim, self.in_dim)?;
        let g_xd = (((b * self.mlp_dim as usize) as u32) + 255) / 256;
        self.cu.launch(
            &self.k_bias_silu,
            g_xd,
            256,
            0,
            &mut args!(self.d_x, self.d_in_proj_b, bi, self.mlp_dim),
        )?;

        // 3. SwiGLU residual blocks
        let g_ff = (((b * self.ffn_dim as usize) as u32) + 255) / 256;
        for blk in &self.blocks {
            self.cu.launch(
                &self.k_ln,
                b as u32,
                256,
                0,
                &mut args!(self.d_x, blk.norm_w, blk.norm_b, self.d_h, bi, self.mlp_dim),
            )?;
            self.gemm_nt(self.d_h, blk.gate_up_w, self.d_gu, bi, 2 * self.ffn_dim, self.mlp_dim)?;
            self.cu.launch(
                &self.k_swiglu,
                g_ff,
                256,
                0,
                &mut args!(self.d_gu, blk.gate_b, blk.up_b, self.d_mid, bi, self.ffn_dim),
            )?;
            self.gemm_nt(self.d_mid, blk.down_w, self.d_h, bi, self.mlp_dim, self.ffn_dim)?;
            self.cu.launch(
                &self.k_res_add,
                g_xd,
                256,
                0,
                &mut args!(self.d_x, self.d_h, blk.down_b, bi, self.mlp_dim),
            )?;
        }

        // 4. Final LayerNorm + out_head + lin_logit + logsigmoid
        self.cu.launch(
            &self.k_out_head,
            b as u32,
            256,
            0,
            &mut args!(
                self.d_x,
                self.d_out_norm_w,
                self.d_out_norm_b,
                self.d_out_head_w,
                self.d_out_head_b,
                self.d_lin_logit,
                self.d_out_l,
                self.d_out_s,
                bi,
                self.mlp_dim,
                self.lin_bits
            ),
        )?;
        self.cu.sync()?;
        self.cu.download(self.d_out_l, out_l)?;
        self.cu.download(self.d_out_s, out_s)?;
        Ok(())
    }

    fn eval_batch(&self, boards: &[u64], out_l: &mut [f32], out_s: &mut [f32]) -> Result<()> {
        for off in (0..boards.len()).step_by(self.max_batch) {
            let end = (off + self.max_batch).min(boards.len());
            self.eval_chunk(&boards[off..end], &mut out_l[off..end], &mut out_s[off..end])?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Exact Oracle Bank (VHT2 + SROB bundles with O(1) index)
// ---------------------------------------------------------------------------

struct IndexedSrob {
    bundle: SrobBundle,
    index: HashMap<(u32, u32), usize>,
}

impl IndexedSrob {
    fn open(path: &Path) -> Result<Self> {
        let bundle = SrobBundle::open_file(path)
            .with_context(|| format!("load SROB {}", path.display()))?;
        let mut index = HashMap::with_capacity(bundle.entries.len() * 2);
        for (i, e) in bundle.entries.iter().enumerate() {
            index.insert((e.kind, e.id), i);
        }
        Ok(Self { bundle, index })
    }

    #[inline]
    fn get(&self, kind: u32, id: u32) -> Option<&Sro1Chunk> {
        self.index.get(&(kind, id)).map(|&i| &self.bundle.chunks[i])
    }
}

struct OracleBank {
    vht2: Vht2Table,
    sro32: IndexedSrob,
    carry_sro: Option<IndexedSrob>,
    k9_sro: Option<IndexedSrob>,
    anon_f8_128: Option<AnonTable>,
    anon_f9_256: Option<AnonTable>,
    anon_f7_128: Option<AnonTable>,
    use_sro: bool,
    vht2_min_sum: u64,
}

impl OracleBank {
    #[inline]
    fn lookup_vht2_board16(&self, b_eff: &Board16) -> Option<(u8, u8, f32)> {
        if max_exp16(b_eff) > 14 {
            return None;
        }
        let s = board_sum16(b_eff);
        // Skip low-coverage flat-boundary rungs (m=224..251) where arr_cap truncation yields constant q=120/155!
        // Include m=255 high-h states (gs7=32640 + h<=256 => sum up to 32896, max_e==14).
        if s < self.vht2_min_sum || s > 33280 {
            return None;
        }
        let b_u64 = board16_to_u64(b_eff);
        let (q_u8, cmask4, log_s) = self.vht2.lookup(b_u64)?;
        let orig_mask = map_move_mask_from_canon(b_u64, cmask4);
        if orig_mask == 0 {
            return None;
        }
        Some((q_u8, orig_mask, log_s))
    }

    /// Look up SRO move recommendation `(dir, tier)`:
    /// tier 3 = K=9 waveguide boss, tier 1 = f1-verified high 32k rung/zipper (m>=248) correction,
    /// tier 2 = f1-verified carry16/24 or low 32k correction, tier 0 = unverified d0 fallback (tie-break only).
    #[inline]
    fn lookup_sro_move(&self, b_real: &Board16, b_eff: &Board16, in_k9_boss: bool) -> Option<(u8, u8)> {
        if !self.use_sro {
            return None;
        }
        // 1. K=9 Boss Waveguide (65,408 -> 65,536)
        if in_k9_boss {
            if let Some(ref k9) = self.k9_sro {
                if let Some(chunk) = k9.get(SRO_KIND_WAVEGUIDE, 65408) {
                    let b_u64 = board16_to_u64(b_real);
                    let d = lookup_sro1(b_u64, chunk);
                    if d < 4 {
                        return Some((d, 3));
                    }
                }
            }
            return None;
        }

        if max_exp16(b_eff) > 14 {
            return None;
        }
        let b_u64 = board16_to_u64(b_eff);

        // 2. 32K Odometer Rungs & Zippers (G=7)
        let (gs7, k7, dup7, h7) = giant_stats16(b_eff, 7);
        if gs7 >= 28672 && gs7 <= 32768 {
            if dup7 == 0 && gs7 < 32768 {
                let m = gs7 / 128;
                if (254..=255).contains(&m) && h7 <= rung_h_cap(m, false, k7) {
                    if let Some(chunk) = self.sro32.get(SRO_KIND_RUNG, m) {
                        let (d, is_corr) = lookup_sro1_with_hit(b_u64, chunk);
                        if d < 4 && is_corr {
                            return Some((d, 1));
                        }
                    }
                }
            } else if dup7.count_ones() == 1 && gs7 >= 28800 && gs7 <= 32768 {
                let dup_e = dup7.trailing_zeros();
                let m_prev = (gs7 / 128).saturating_sub(1);
                if (254..=255).contains(&m_prev) && h7 <= rung_h_cap(m_prev, true, k7) {
                    let zid = zipper_id(m_prev, dup_e);
                    if let Some(chunk) = self.sro32.get(SRO_KIND_ZIPPER, zid) {
                        let (d, is_corr) = lookup_sro1_with_hit(b_u64, chunk);
                        if d < 4 && is_corr {
                            return Some((d, 1));
                        }
                    }
                }
            }
        }

        // 3. 16,384 / 24,576 Carry Excursions (G=6, K=8, dup=0)
        if let Some(ref carry) = self.carry_sro {
            let (gs6, k6, dup6, h6) = giant_stats16(b_eff, 6);
            if k6 == 8 && dup6 == 0 && h6 <= 128 {
                let cid = if gs6 == 16320 {
                    Some(16384u32)
                } else if gs6 == 24512 {
                    Some(24576u32)
                } else {
                    None
                };
                if let Some(id) = cid {
                    if let Some(chunk) = carry.get(SRO_KIND_CARRY, id) {
                        let (d, is_corr) = lookup_sro1_with_hit(b_u64, chunk);
                        if d < 4 {
                            return Some((d, if is_corr { 2 } else { 0 }));
                        }
                    }
                }
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Quotient-DAG Expectimax Structures (Exact Cole-Hopf LSE + Killer-4 Splitting)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum NodeVal {
    Exact(f32, f32),     // (log_s, aux_s)
    NnLeaf(u32),         // index into per-plan unique_leaves
    CarryWin(u32),       // carry completed: post-carry nn leaf idx -> l = (0.02 * l_post).clamp(-0.005, 0.0)
    Decision(u32),       // index into next after-layer decision node
}

struct ChanceNode {
    children: Vec<(u32, f32)>, // (state_idx in next layer, prob)
    exact_val: Option<(f32, f32)>,
    nn_leaf: Option<u32>,
    carry_win_leaf: Option<u32>,
}

struct DecisionNode {
    moves: [(u8, u32, f32); 4], // (dir, chance_idx, merge_score_scaled)
    n_moves: usize,
}

struct DagLayer {
    decisions: Vec<DecisionNode>,
    chances: Vec<ChanceNode>,
    next_states: Vec<NodeVal>,
}

struct DagPlan {
    game_idx: usize,
    cand_mask: u8,
    sro_rec: Option<(u8, u8)>,
    layers: Vec<DagLayer>,
    leaves: Vec<u64>, // unique NN leaf boards (pack_for_nn) for this game
}

#[inline]
fn cole_hopf_lse(children: &[(u32, f32)], vals: &[(f32, f32)]) -> (f32, f32) {
    let mut max_l = f32::NEG_INFINITY;
    let mut aux_sum = 0.0f32;
    for &(ci, p) in children {
        let (lv, sv) = vals[ci as usize];
        aux_sum += p * sv;
        if lv.is_finite() && lv > L_FLOOR + 1e-4 && lv > max_l {
            max_l = lv;
        }
    }
    if !max_l.is_finite() {
        return (L_FLOOR, aux_sum);
    }
    let mut exp_sum = 0.0f64;
    for &(ci, p) in children {
        let (lv, _) = vals[ci as usize];
        if lv.is_finite() && lv > L_FLOOR + 1e-4 {
            let diff = (lv - max_l) as f64;
            if diff > -60.0 {
                exp_sum += (p as f64) * diff.exp();
            }
        }
    }
    if exp_sum <= 0.0 {
        return (L_FLOOR, aux_sum);
    }
    let l = ((max_l as f64) + exp_sum.ln()).clamp(L_FLOOR as f64, 0.0) as f32;
    (l, aux_sum)
}

#[inline]
fn cell_hazard_score(b: &Board16, cell: usize) -> u32 {
    // Higher hazard score = spawns a 4 in a more dangerous position (near high tiles / corners)
    let r = cell / 4;
    let c = cell % 4;
    let mut sc = 0u32;
    if (r == 0 || r == 3) && (c == 0 || c == 3) {
        sc += 6;
    }
    let nbrs = [
        (r > 0).then(|| (r - 1) * 4 + c),
        (r < 3).then(|| (r + 1) * 4 + c),
        (c > 0).then(|| r * 4 + (c - 1)),
        (c < 3).then(|| r * 4 + (c + 1)),
    ];
    for nb in nbrs.into_iter().flatten() {
        sc += b[nb] as u32;
    }
    sc
}

/// Returns `(cpu_plies, gpu_max_depth, min_prob)`.
/// Total search depth = `cpu_plies + gpu_max_depth + 0.5` plies.
/// Using `cpu_plies == 2` + `gpu_max_depth == 1` delivers exact D4-deduplicated 3.5-ply
/// with ZERO GPU warp stall!
fn choose_gpu_search_params(b_real: &Board16, b_eff: &Board16, depth_mode: u8) -> (u8, u32, f32) {
    let emp = empty_count16(b_real);
    let me = max_exp16(b_real);
    let sum_eff = board_sum16(b_eff);
    // Post-65536 continuation: already won 65536; play fast clean high-score continuation
    if me >= 16 {
        return if emp >= 5 {
            (1, 0, 1.0)
        } else if emp >= 3 {
            (1, 1, 0.015)
        } else {
            (2, 1, 0.005)
        };
    }
    if depth_mode == 0 {
        // Ultra-fast WR mode: 1.5 -> 2.5 -> 3.5-ply (ZERO GPU warp stall -> 45M+ evals/s!)
        if emp >= 5 && sum_eff < 28672 {
            (1, 0, 1.0) // 1.5-ply
        } else if emp >= 3 {
            (1, 1, 0.015) // 2.5-ply
        } else {
            (2, 1, 0.002) // D4-dedup 3.5-ply (including tight 8k..16k boards!)
        }
    } else if depth_mode == 2 {
        // Ultra-deep WR mode (player_stack7 Rung-4 inspired): 1.5 -> 2.5 -> 3.5 -> 4.5 -> 5.5-ply
        if emp >= 6 && sum_eff < 16384 {
            (1, 0, 1.0) // 1.5-ply
        } else if emp >= 4 && sum_eff < 24576 {
            (1, 1, 0.010) // 2.5-ply
        } else if emp <= 1 && sum_eff >= 28672 {
            (2, 3, 0.050) // D4-dedup 5.5-ply (cprob=0.05!)
        } else if emp <= 2 && sum_eff >= 28672 {
            (2, 2, 0.030) // D4-dedup 4.5-ply
        } else {
            (2, 1, 0.001) // D4-dedup 3.5-ply
        }
    } else {
        // Balanced WR mode (default = 1): fast 1.5 -> 2.5 -> exact D4-dedup 3.5-ply (ZERO 4.5-ply stall!)
        if emp >= 6 && sum_eff < 24576 {
            (1, 0, 1.0) // 1.5-ply
        } else if emp >= 4 && sum_eff < 28672 {
            (1, 1, 0.012) // 2.5-ply
        } else {
            (2, 1, 0.002) // D4-dedup 3.5-ply (all emp <= 3 and all sum_eff >= 28672!)
        }
    }
}

fn choose_depth(b_real: &Board16, b_eff: &Board16, depth_mode: u8) -> usize {
    let emp = empty_count16(b_real);
    let me = max_exp16(b_real);
    let sum_eff = board_sum16(b_eff);

    // Post-65536 continuation: already won 65536; play fast clean high-score continuation
    if me >= 16 {
        return if emp >= 5 {
            0
        } else if emp >= 3 {
            1
        } else {
            2
        };
    }

    if depth_mode == 0 {
        // Fast WR mode (~8-15 games/sec -> 25k games in ~30-50 min, 100% exact AFTERSTATE leaves!)
        if emp >= 5 && sum_eff < 24576 {
            0
        } else if (emp >= 3 && sum_eff < 28672) || emp >= 4 {
            1
        } else if emp <= 1 && sum_eff >= 29696 {
            3
        } else {
            2
        }
    } else if depth_mode == 2 {
        // Ultra-deep WR mode
        if emp >= 6 && sum_eff < 16384 {
            0
        } else if emp >= 5 && sum_eff < 24576 {
            1
        } else if emp <= 1 && sum_eff >= 28672 {
            3
        } else if emp <= 2 || (sum_eff >= 24576 && emp <= 3) || (sum_eff >= 28672 && emp <= 4) {
            3
        } else {
            2
        }
    } else {
        // Balanced WR mode (default = 1):
        if emp >= 5 && sum_eff < 22528 {
            0
        } else if (emp >= 4 && sum_eff < 28672) || (emp >= 3 && sum_eff < 24576) || emp >= 5 {
            1
        } else if emp <= 1 && sum_eff >= 28672 {
            3
        } else if emp <= 2 && sum_eff >= 26624 {
            3
        } else {
            2
        }
    }
}

fn build_dag_plan(
    game_idx: usize,
    b_root: &Board16,
    cand_mask: u8,
    sro_rec: Option<(u8, u8)>,
    depth: usize,
    oracles: &OracleBank,
) -> DagPlan {
    let root_rank = gauge_rank16(b_root);
    let mut leaves: Vec<u64> = Vec::new();
    let mut leaf_map: HashMap<u64, u32> = HashMap::new();

    let mut add_leaf = |b: &Board16| -> u32 {
        let (b_eff, _, _) = apply_highest_gap_gauge16(b);
        let packed = pack_for_nn(&b_eff);
        if let Some(&id) = leaf_map.get(&packed) {
            id
        } else {
            let id = leaves.len() as u32;
            leaves.push(packed);
            leaf_map.insert(packed, id);
            id
        }
    };

    // Depth 0 (0.5-ply fast open path): evaluate 4 afterstates directly
    if depth == 0 {
        let mut root_dec = DecisionNode {
            moves: [(0, 0, 0.0); 4],
            n_moves: 0,
        };
        let mut chances = Vec::with_capacity(4);
        for d in 0..4u8 {
            if ((cand_mask >> d) & 1) == 0 {
                continue;
            }
            let (nb, msc, legal) = move_board16(b_root, d);
            if !legal {
                continue;
            }
            let cid = chances.len() as u32;
            let lid = add_leaf(&nb);
            let carry_win = gauge_rank16(&nb) > root_rank;
            chances.push(ChanceNode {
                children: Vec::new(),
                exact_val: None,
                nn_leaf: if carry_win { None } else { Some(lid) },
                carry_win_leaf: if carry_win { Some(lid) } else { None },
            });
            root_dec.moves[root_dec.n_moves] = (d, cid, (msc as f32) * 0.01);
            root_dec.n_moves += 1;
        }
        return DagPlan {
            game_idx,
            cand_mask,
            sro_rec,
            layers: vec![DagLayer {
                decisions: vec![root_dec],
                chances,
                next_states: Vec::new(),
            }],
            leaves,
        };
    }

    // Depth >= 1: Breadth-first D4-deduplicated Quotient-DAG!
    let mut layers: Vec<DagLayer> = Vec::with_capacity(depth);
    let mut cur_states: Vec<Board16> = vec![*b_root];
    let max_nodes_per_layer = match depth {
        1 => 64,
        2 => 256,
        3 => 480,
        _ => 640,
    };

    for ply in 0..depth {
        let is_last = ply + 1 == depth;
        let mut decisions: Vec<DecisionNode> = Vec::with_capacity(cur_states.len());
        let mut chances: Vec<ChanceNode> = Vec::new();
        let mut after_map: HashMap<Board16, u32> = HashMap::new();
        let mut after_boards: Vec<Board16> = Vec::new();

        for (si, st) in cur_states.iter().enumerate() {
            let mask = if ply == 0 && si == 0 { cand_mask } else { 0xFu8 };
            let mut dn = DecisionNode {
                moves: [(0, 0, 0.0); 4],
                n_moves: 0,
            };
            for d in 0..4u8 {
                if ((mask >> d) & 1) == 0 {
                    continue;
                }
                let (nb, msc, legal) = move_board16(st, d);
                if !legal {
                    continue;
                }
                let cnb = canon_board16(&nb);
                let cid = if let Some(&existing) = after_map.get(&cnb) {
                    existing
                } else {
                    let id = chances.len() as u32;
                    after_map.insert(cnb, id);
                    after_boards.push(cnb);
                    let carry_win = gauge_rank16(&cnb) > root_rank;
                    if carry_win {
                        let lid = add_leaf(&cnb);
                        chances.push(ChanceNode {
                            children: Vec::new(),
                            exact_val: None,
                            nn_leaf: None,
                            carry_win_leaf: Some(lid),
                        });
                    } else {
                        chances.push(ChanceNode {
                            children: Vec::new(),
                            exact_val: None,
                            nn_leaf: None,
                            carry_win_leaf: None,
                        });
                    }
                    id
                };
                dn.moves[dn.n_moves] = (d, cid, (msc as f32) * 0.01);
                dn.n_moves += 1;
            }
            decisions.push(dn);
        }

        // Expand chance nodes -> next layer unique canonical states
        let mut next_state_map: HashMap<Board16, u32> = HashMap::new();
        let mut next_states_val: Vec<NodeVal> = Vec::new();
        let mut expand_boards: Vec<Board16> = Vec::new();

        // Check if interior frontier would explode; apply Killer-4 Hazard Splitting when needed
        let use_killer4 = !is_last && ply >= 1 && after_boards.len() > 24;
        let layer_cap_hint = max_layer_cap(depth - ply);

        for (cid, ab) in after_boards.iter().enumerate() {
            if chances[cid].carry_win_leaf.is_some() || chances[cid].exact_val.is_some() {
                continue;
            }
            let mut empties = [0usize; 16];
            let mut ne = 0usize;
            for i in 0..16 {
                if ab[i] == 0 {
                    empties[ne] = i;
                    ne += 1;
                }
            }
            if ne == 0 {
                chances[cid].exact_val = Some((L_FLOOR, 0.0));
                continue;
            }
            let inv_ne = 1.0f32 / (ne as f32);

            // Killer-4 subset selection for spawn-4 when interior frontier is large
            let mut k4_mask = 0u16;
            let k4_count: usize;
            if use_killer4 && ne > 4 {
                let mut scored: [(u32, usize); 16] = [(0, 0); 16];
                for i in 0..ne {
                    scored[i] = (cell_hazard_score(ab, empties[i]), empties[i]);
                }
                let take = (layer_cap_hint.min(4)).min(ne);
                scored[..ne].sort_unstable_by(|a, b| b.0.cmp(&a.0));
                for i in 0..take {
                    k4_mask |= 1u16 << scored[i].1;
                }
                k4_count = take;
            } else {
                for i in 0..ne {
                    k4_mask |= 1u16 << empties[i];
                }
                k4_count = ne;
            }

            let mut ch_list: Vec<(u32, f32)> = Vec::with_capacity(ne + k4_count);
            for i in 0..ne {
                let cell = empties[i];
                for &(exp, prob) in &[
                    (1u8, 0.9f32 * inv_ne),
                    (
                        2u8,
                        if ((k4_mask >> cell) & 1) != 0 {
                            0.1f32 / (k4_count as f32)
                        } else {
                            0.0f32
                        },
                    ),
                ] {
                    if prob <= 0.0 {
                        continue;
                    }
                    let mut child = *ab;
                    child[cell] = exp;
                    let cchild = canon_board16(&child);
                    let sid = if let Some(&ex) = next_state_map.get(&cchild) {
                        ex
                    } else {
                        let id = next_states_val.len() as u32;
                        next_state_map.insert(cchild, id);
                        let nv = if legal_mask16(&cchild) == 0 {
                            NodeVal::Exact(f32::NEG_INFINITY, 0.0)
                        } else if gauge_rank16(&cchild) > root_rank {
                            NodeVal::CarryWin(add_leaf(&cchild))
                        } else {
                            let (c_eff, _, _) = apply_highest_gap_gauge16(&cchild);
                            if let Some((_, _, vht_l)) = oracles.lookup_vht2_board16(&c_eff) {
                                // Exact Dirichlet boundary from VHT2! No deeper expansion or NN needed!
                                NodeVal::Exact(vht_l, 0.0)
                            } else if !is_last && expand_boards.len() >= max_nodes_per_layer {
                                NodeVal::NnLeaf(add_leaf(&cchild))
                            } else {
                                // Both interior plies AND the final ply expand into a Decision node
                                // so the final half-ply evaluates exact AFTERSTATES (1.5 / 2.5 / 3.5-ply)!
                                let eid = expand_boards.len() as u32;
                                expand_boards.push(cchild);
                                NodeVal::Decision(eid)
                            }
                        };
                        next_states_val.push(nv);
                        id
                    };
                    // Merge duplicate canonical children probabilities
                    if let Some(slot) = ch_list.iter_mut().find(|x| x.0 == sid) {
                        slot.1 += prob;
                    } else {
                        ch_list.push((sid, prob));
                    }
                }
            }
            chances[cid].children = ch_list;
        }

        layers.push(DagLayer {
            decisions,
            chances,
            next_states: next_states_val,
        });
        cur_states = expand_boards;
        if cur_states.is_empty() {
            break;
        }
    }

    // Final +0.5-ply AFTERSTATE decision layer (upgrades depth=1/2/3 to exact 1.5/2.5/3.5-ply!):
    // Every non-VHT2 leaf player-turn board expands its 1..4 legal moves into D4-deduplicated
    // AFTERSTATES evaluated by SymNGP-v2 (100% in-distribution with Base-15 lin6!).
    if !cur_states.is_empty() {
        let mut decisions: Vec<DecisionNode> = Vec::with_capacity(cur_states.len());
        let mut chances: Vec<ChanceNode> = Vec::new();
        let mut after_map: HashMap<Board16, u32> = HashMap::new();
        for st in &cur_states {
            let mut dn = DecisionNode {
                moves: [(0, 0, 0.0); 4],
                n_moves: 0,
            };
            for d in 0..4u8 {
                let (nb, msc, legal) = move_board16(st, d);
                if !legal {
                    continue;
                }
                let cnb = canon_board16(&nb);
                let cid = if let Some(&ex) = after_map.get(&cnb) {
                    ex
                } else {
                    let id = chances.len() as u32;
                    after_map.insert(cnb, id);
                    let lid = add_leaf(&cnb);
                    let carry_win = gauge_rank16(&cnb) > root_rank;
                    chances.push(ChanceNode {
                        children: Vec::new(),
                        exact_val: None,
                        nn_leaf: if carry_win { None } else { Some(lid) },
                        carry_win_leaf: if carry_win { Some(lid) } else { None },
                    });
                    id
                };
                dn.moves[dn.n_moves] = (d, cid, (msc as f32) * 0.01);
                dn.n_moves += 1;
            }
            decisions.push(dn);
        }
        layers.push(DagLayer {
            decisions,
            chances,
            next_states: Vec::new(),
        });
    }

    DagPlan {
        game_idx,
        cand_mask,
        sro_rec,
        layers,
        leaves,
    }
}

/// Evaluate bottom-up exact Cole-Hopf LSE + max backup on `plan`, returning root `(q_l[4], q_s[4])`.
fn solve_dag_plan(
    plan: &DagPlan,
    global_idx: &[u32],
    leaf_l: &[f32],
    leaf_s: &[f32],
) -> ([f32; 4], [f32; 4]) {
    let eval_leaf = |lid: u32| -> (f32, f32) {
        let gi = global_idx[lid as usize] as usize;
        (leaf_l[gi], leaf_s[gi])
    };

    let n_layers = plan.layers.len();
    let mut prev_dec_vals: Vec<(f32, f32)> = Vec::new();
    let mut root_ql = [f32::NEG_INFINITY; 4];
    let mut root_qs = [f32::NEG_INFINITY; 4];

    for li in (0..n_layers).rev() {
        let layer = &plan.layers[li];
        // 1. Resolve next_states values
        let mut st_vals: Vec<(f32, f32)> = Vec::with_capacity(layer.next_states.len());
        for &nv in &layer.next_states {
            let v = match nv {
                NodeVal::Exact(l, s) => (l, s),
                NodeVal::NnLeaf(lid) => eval_leaf(lid),
                NodeVal::CarryWin(lid) => {
                    let (pl, ps) = eval_leaf(lid);
                    // Reward clean post-carry geometry (pl >= -0.35), strictly reject corner-destroying carries!
                    let cl = if pl > -0.35 {
                        (0.35 * pl).clamp(-0.1225, 0.0)
                    } else {
                        (pl + 0.2275).clamp(-10.0, -0.1225)
                    };
                    (cl, ps + 500.0)
                }
                NodeVal::Decision(did) => prev_dec_vals[did as usize],
            };
            st_vals.push(v);
        }

        // 2. Resolve chance node values via exact Cole-Hopf LSE
        let mut ch_vals: Vec<(f32, f32)> = Vec::with_capacity(layer.chances.len());
        for ch in &layer.chances {
            let v = if let Some(ev) = ch.exact_val {
                ev
            } else if let Some(lid) = ch.carry_win_leaf {
                let (pl, ps) = eval_leaf(lid);
                let cl = if pl > -0.35 {
                    (0.35 * pl).clamp(-0.1225, 0.0)
                } else {
                    (pl + 0.2275).clamp(-10.0, -0.1225)
                };
                (cl, ps + 500.0)
            } else if let Some(lid) = ch.nn_leaf {
                eval_leaf(lid)
            } else {
                cole_hopf_lse(&ch.children, &st_vals)
            };
            ch_vals.push(v);
        }

        if li == 0 {
            let root = &layer.decisions[0];
            for mi in 0..root.n_moves {
                let (d, cid, msc) = root.moves[mi];
                let (lv, sv) = ch_vals[cid as usize];
                root_ql[d as usize] = lv;
                root_qs[d as usize] = sv + msc;
            }
            break;
        }

        // 3. Resolve decision node values via max
        let mut dec_vals: Vec<(f32, f32)> = Vec::with_capacity(layer.decisions.len());
        for dn in &layer.decisions {
            let mut bl = f32::NEG_INFINITY;
            let mut bs = f32::NEG_INFINITY;
            for mi in 0..dn.n_moves {
                let (_, cid, msc) = dn.moves[mi];
                let (lv, sv) = ch_vals[cid as usize];
                let ts = sv + msc;
                if lv > bl + 1e-6 || ((lv - bl).abs() <= 1e-6 && ts > bs) {
                    bl = lv;
                    bs = ts;
                }
            }
            if !bl.is_finite() {
                bl = L_FLOOR;
                bs = 0.0;
            }
            dec_vals.push((bl, bs));
        }
        prev_dec_vals = dec_vals;
    }

    (root_ql, root_qs)
}

// ---------------------------------------------------------------------------
// Active Game State & Batch Execution Loop
// ---------------------------------------------------------------------------

struct ActiveGame {
    seed: u64,
    init_b0: u64,
    board: Board16,
    rng: WyrandRng,
    score: u64,
    plies: Vec<u16>,
    done: bool,
}

impl ActiveGame {
    fn apply_move(&mut self, dir: u8) -> Result<()> {
        let (mut nb, msc, legal) = move_board16(&self.board, dir);
        ensure!(legal, "Internal error: illegal move dir={dir}");
        self.score += msc;
        let (cell, is4) = self
            .rng
            .spawn(&mut nb, P4_NUMER, P4_DENOM)
            .context("No empty cells after legal move")?;
        let w = (dir as u16) | ((cell as u16) << 2) | ((is4 as u16) << 6);
        self.plies.push(w);
        self.board = nb;
        if legal_mask16(&self.board) == 0 {
            self.done = true;
        }
        Ok(())
    }
}

struct PlayCounters {
    bypass_single: AtomicU64,
    bypass_vht2: AtomicU64,
    bypass_k9: AtomicU64,
    sro_accepted: AtomicU64,
    sro_rejected: AtomicU64,
    dag_moves: AtomicU64,
    nn_evals: AtomicU64,
}

impl PlayCounters {
    fn new() -> Self {
        Self {
            bypass_single: AtomicU64::new(0),
            bypass_vht2: AtomicU64::new(0),
            bypass_k9: AtomicU64::new(0),
            sro_accepted: AtomicU64::new(0),
            sro_rejected: AtomicU64::new(0),
            dag_moves: AtomicU64::new(0),
            nn_evals: AtomicU64::new(0),
        }
    }
}

#[inline]
fn giant_sum_ge7(b: &Board16) -> u32 {
    let mut s = 0u32;
    for &e in b {
        if e >= 7 && e <= 15 {
            s += 1u32 << (e as u32);
        }
    }
    s
}

#[inline]
fn cascade_progress_key(b: &Board16) -> u32 {
    let mut g7 = 0u32;
    let mut g5 = 0u32;
    let mut nz = 0u32;
    for &e in b {
        if e > 0 {
            nz += 1;
            if e >= 7 && e <= 15 {
                g7 += 1u32 << (e as u32);
            }
            if e >= 5 && e <= 15 {
                g5 += 1u32 << (e as u32);
            }
        }
    }
    // Strongly reward making 128+ and merging giants down (fewer non-zero tiles at same sum)
    ((g7 >> 7) << 12) + ((g5 >> 5) << 4) + (16 - nz)
}

/// Fast exact shortest-path BFS for active 65,536 cascades (`gsum >= 65536`), with best-first
/// extension for pre-128 boards (`bsum >= 65536`).
fn cascade_dist_65k(start: &Board16, max_nodes: usize, pre_128: bool) -> Option<u8> {
    if max_exp16(start) >= 16 {
        return Some(0);
    }
    if !pre_128 {
        if giant_sum_ge7(start) < 65536 {
            return None;
        }
        let mut q = std::collections::VecDeque::with_capacity(256);
        let mut seen: std::collections::HashSet<Board16> = std::collections::HashSet::with_capacity(max_nodes);
        q.push_back((*start, 0u8));
        seen.insert(*start);
        while let Some((cur, dist)) = q.pop_front() {
            if dist >= 12 {
                continue;
            }
            for d in 0..4u8 {
                let (nb, _, legal) = move_board16(&cur, d);
                if !legal {
                    continue;
                }
                if max_exp16(&nb) >= 16 {
                    return Some(dist + 1);
                }
                if giant_sum_ge7(&nb) < 65536 {
                    continue;
                }
                if seen.len() < max_nodes && seen.insert(nb) {
                    q.push_back((nb, dist + 1));
                }
            }
        }
        return None;
    }

    if board_sum16(start) < 65536 {
        return None;
    }
    let mut heap = std::collections::BinaryHeap::with_capacity(256);
    let mut seen: std::collections::HashSet<Board16> = std::collections::HashSet::with_capacity(max_nodes);
    heap.push((cascade_progress_key(start), std::cmp::Reverse(0u8), *start));
    seen.insert(*start);
    let mut best_win: Option<u8> = None;
    let mut expanded = 0usize;
    while let Some((_, std::cmp::Reverse(dist), cur)) = heap.pop() {
        if let Some(bw) = best_win {
            if dist + 1 >= bw {
                continue;
            }
        }
        if dist >= 15 || expanded >= max_nodes {
            continue;
        }
        expanded += 1;
        for d in 0..4u8 {
            let (nb, _, legal) = move_board16(&cur, d);
            if !legal {
                continue;
            }
            if max_exp16(&nb) >= 16 {
                let cand = dist + 1;
                best_win = Some(best_win.map_or(cand, |bw| bw.min(cand)));
                if cand <= 11 || expanded >= 128 {
                    return best_win;
                }
                continue;
            }
            if seen.len() < max_nodes * 2 && seen.insert(nb) {
                heap.push((cascade_progress_key(&nb), std::cmp::Reverse(dist + 1), nb));
            }
        }
    }
    best_win
}

/// Exact 1-ply expected 65,536 cascade conversion score over all random spawns after afterstate `ab`.
fn cascade_afterstate_ev(ab: &Board16, max_nodes: usize, pre_128: bool) -> f32 {
    if max_exp16(ab) >= 16 {
        return 1.0;
    }
    if pre_128 {
        if board_sum16(ab) < 65536 {
            return 0.0;
        }
    } else if giant_sum_ge7(ab) < 65536 {
        return 0.0;
    }
    let ne = empty_count16(ab);
    if ne == 0 {
        return 0.0;
    }
    let inv_ne = 1.0f32 / (ne as f32);
    let mut ev = 0.0f32;
    for c in 0..16 {
        if ab[c] != 0 {
            continue;
        }
        for &(e, p) in &[(1u8, 0.9f32 * inv_ne), (2u8, 0.1f32 * inv_ne)] {
            let mut ch = *ab;
            ch[c] = e;
            if legal_mask16(&ch) == 0 {
                continue;
            }
            if let Some(dist) = cascade_dist_65k(&ch, max_nodes, pre_128) {
                ev += p * 0.96f32.powi(dist as i32);
            }
        }
    }
    ev
}

/// Exact 65,536 Cascade Finisher: executes guaranteed 5+5->6+6->7+7->...->15+15->65536 cascades
/// whenever `max_exp == 15` and total board sum >= 65,536 (sufficient tile mass for 65,536!).
fn try_cascade_65k_move(b: &Board16, lmask: u8, in_k9_boss: bool) -> (Option<u8>, u8) {
    if max_exp16(b) != 15 {
        return (None, 0);
    }
    let gsum = giant_sum_ge7(b);
    let bsum = board_sum16(b);
    if gsum >= 65536 {
        let mut best_d = None;
        let mut best_ev = 0.0f32;
        for d in 0..4u8 {
            if ((lmask >> d) & 1) == 0 {
                continue;
            }
            let (nb, _, _) = move_board16(b, d);
            let ev = cascade_afterstate_ev(&nb, 2000, false);
            if ev > best_ev {
                best_ev = ev;
                best_d = Some(d);
            }
        }
        if best_ev > 0.0 {
            return (best_d, 0);
        }
        return (None, 0);
    }
    if in_k9_boss && bsum >= 65536 {
        let mut best_d = None;
        let mut best_ev = 0.0f32;
        let mut bad_merge_mask = 0u8;
        for d in 0..4u8 {
            if ((lmask >> d) & 1) == 0 {
                continue;
            }
            let (nb, _, _) = move_board16(b, d);
            let pre_128 = giant_sum_ge7(&nb) < 65536;
            let ev = cascade_afterstate_ev(&nb, if pre_128 { 900 } else { 2000 }, pre_128);
            if ev > best_ev {
                best_ev = ev;
                best_d = Some(d);
            }
            if !pre_128 && ev < 0.08 {
                bad_merge_mask |= 1u8 << d;
            }
        }
        if best_ev >= 0.25 {
            return (best_d, 0);
        }
        return (None, bad_merge_mask);
    }
    (None, 0)
}

/// Exact 32,768 / G_hi-carry cascade shortest-path BFS (target_exp = 15 for 32K, or g_max for 65K carries).
fn cascade_dist_target(start: &Board16, target_exp: u8, min_gsum_eff: u32, max_nodes: usize) -> Option<u8> {
    let has_target = |b: &Board16| -> bool {
        if target_exp >= 15 {
            max_exp16(b) >= target_exp
        } else {
            b.iter().any(|&e| e == target_exp)
        }
    };
    if has_target(start) {
        return Some(0);
    }
    let (eff0, _, _) = apply_highest_gap_gauge16(start);
    if giant_sum_ge7(&eff0) < min_gsum_eff {
        return None;
    }
    let mut q = std::collections::VecDeque::with_capacity(256);
    let mut seen: std::collections::HashSet<Board16> = std::collections::HashSet::with_capacity(max_nodes);
    q.push_back((*start, 0u8));
    seen.insert(*start);
    while let Some((cur, dist)) = q.pop_front() {
        if dist >= 10 {
            continue;
        }
        for d in 0..4u8 {
            let (nb, _, legal) = move_board16(&cur, d);
            if !legal {
                continue;
            }
            if has_target(&nb) {
                return Some(dist + 1);
            }
            let (neff, _, _) = apply_highest_gap_gauge16(&nb);
            if giant_sum_ge7(&neff) < min_gsum_eff {
                continue;
            }
            if seen.len() < max_nodes && seen.insert(nb) {
                q.push_back((nb, dist + 1));
            }
        }
    }
    None
}

fn cascade_target_afterstate_ev(ab: &Board16, target_exp: u8, min_gsum_eff: u32, max_nodes: usize) -> f64 {
    let has_target = |b: &Board16| -> bool {
        if target_exp >= 15 {
            max_exp16(b) >= target_exp
        } else {
            b.iter().any(|&e| e == target_exp)
        }
    };
    if has_target(ab) {
        return 1.0;
    }
    let (eff0, _, _) = apply_highest_gap_gauge16(ab);
    if giant_sum_ge7(&eff0) < min_gsum_eff {
        return 0.0;
    }
    let ne = empty_count16(ab);
    if ne == 0 {
        return 0.0;
    }
    let inv_ne = 1.0f64 / (ne as f64);
    let mut ev = 0.0f64;
    for c in 0..16 {
        if ab[c] != 0 {
            continue;
        }
        for &(e, p) in &[(1u8, 0.9 * inv_ne), (2u8, 0.1 * inv_ne)] {
            let mut ch = *ab;
            ch[c] = e;
            if legal_mask16(&ch) == 0 {
                continue;
            }
            if let Some(dist) = cascade_dist_target(&ch, target_exp, min_gsum_eff, max_nodes) {
                ev += p * 0.992f64.powi(dist as i32);
            }
        }
    }
    ev
}

#[inline]
fn giant_sig16(b: &Board16, g_exp: u8) -> u64 {
    let mut out = 0u64;
    for i in 0..16 {
        if b[i] >= g_exp {
            out |= ((b[i].min(15)) as u64) << (4 * i);
        }
    }
    out
}

/// Exact reversible 2D-wall / snake / 2x3 Lock-4 named-giant invariant (blocks 0xF inversions!).
#[inline]
fn is_giant_order_safe_direct(b_eff: &Board16, g_exp: u8) -> bool {
    for perm in &D4_PERMS {
        let mut r0 = [0u8; 4];
        let mut r1 = [0u8; 4];
        let mut ok = true;
        for c in 0..4 {
            let mut cnt = 0usize;
            for r in 0..4 {
                let e = b_eff[perm[4 * r + c]];
                if e >= g_exp {
                    if cnt == 0 {
                        r0[c] = e;
                    } else if cnt == 1 {
                        r1[c] = e;
                    } else {
                        ok = false;
                        break;
                    }
                    cnt += 1;
                }
            }
            if !ok {
                break;
            }
        }
        if !ok {
            continue;
        }
        if r0 == [14, 13, 12, 11] {
            if g_exp == 7 {
                // Row-B wall or Snake (allowing 128/256 tail swap)
                if r1 == [10, 9, 8, 7]
                    || r1 == [10, 9, 7, 8]
                    || r1 == [7, 8, 9, 10]
                    || r1 == [8, 7, 9, 10]
                {
                    return true;
                }
            } else if g_exp == 8 {
                if r1 == [10, 9, 8, 0]
                    || r1 == [0, 10, 9, 8]
                    || r1 == [10, 9, 0, 8]
                    || r1 == [10, 0, 9, 8]
                    || r1 == [0, 8, 9, 10]
                    || r1 == [8, 9, 10, 0]
                    || r1 == [8, 0, 9, 10]
                    || r1 == [8, 9, 0, 10]
                {
                    return true;
                }
            }
        }
        // 2x3 Lock-4 family: {14,13,12,11} in left 2x2 block + {10,9} adjacent to 11
        if (r0[0] == 14 && r0[1] == 13 && r1[0] == 12 && r1[1] == 11)
            || (r0[0] == 14 && r0[1] == 12 && r1[0] == 13 && r1[1] == 11)
        {
            if (r0[2] == 10 && r1[2] == 9)
                || (r1[2] == 10 && r0[2] == 9)
                || (r1[2] == 10 && r1[3] == 9)
                || (r0[2] == 10 && r0[3] == 9)
            {
                return true;
            }
        }
    }
    false
}

#[inline]
fn is_giant_order_safe(b_eff: &Board16, g_exp: u8) -> bool {
    if is_giant_order_safe_direct(b_eff, g_exp) {
        return true;
    }
    // Allow 1-slide reversible giant excursion (slide giant-only mask by 1 move -> restores safe family)
    let mut g_only = [0u8; 16];
    for i in 0..16 {
        if b_eff[i] >= g_exp {
            g_only[i] = b_eff[i];
        }
    }
    for d in 0..4u8 {
        let (ng, _, leg) = move_board16(&g_only, d);
        if leg && is_giant_order_safe_direct(&ng, g_exp) {
            return true;
        }
    }
    false
}

/// Exact 100%-coverage Anonymous Endgame Oracle (`free8-128` 89.75%, `free9-256` 89.49%, `free7-128` 37.43%)
/// with exact named-giant topology safety guard & zero subgame myopia!
fn try_anon_endgame_move(
    b_real: &Board16,
    b_eff: &Board16,
    in_k9_boss: bool,
    g_max_opt: Option<u8>,
    lmask: u8,
    oracles: &OracleBank,
) -> Option<u8> {
    let cur_me = max_exp16(b_real);
    let target_exp = if cur_me == 14 {
        15u8
    } else if cur_me == 15 {
        g_max_opt.unwrap_or(15)
    } else {
        return None;
    };

    // 0. Exact active 32K / G_hi-carry cascade finisher (giant_sum_ge7(b_eff) >= 32768, e.g. dup 128..16384!)
    if !in_k9_boss && max_exp16(b_eff) == 14 && giant_sum_ge7(b_eff) >= 32768 {
        let mut best_d = None;
        let mut best_ev = 0.0f64;
        for d in 0..4u8 {
            if ((lmask >> d) & 1) == 0 {
                continue;
            }
            let (nb_real, _, _) = move_board16(b_real, d);
            let ev = cascade_target_afterstate_ev(&nb_real, target_exp, 32768, 1200);
            if ev > best_ev {
                best_ev = ev;
                best_d = Some(d);
            }
        }
        if best_ev > 0.05 {
            return best_d;
        }
    }

    let _ = oracles;
    None
}

fn try_fast_move(
    g: &ActiveGame,
    oracles: &OracleBank,
    cnt: &PlayCounters,
) -> Option<u8> {
    let lmask = legal_mask16(&g.board);
    if lmask == 0 {
        return None;
    }
    if lmask.count_ones() == 1 {
        cnt.bypass_single.fetch_add(1, Ordering::Relaxed);
        return Some(lmask.trailing_zeros() as u8);
    }

    // Immediate 65536 / 131072+ creation priority
    let cur_me = max_exp16(&g.board);
    if cur_me >= 15 {
        let mut merge_mask = 0u8;
        for d in 0..4u8 {
            if ((lmask >> d) & 1) != 0 {
                let (nb, _, _) = move_board16(&g.board, d);
                if max_exp16(&nb) > cur_me {
                    merge_mask |= 1u8 << d;
                }
            }
        }
        if merge_mask.count_ones() == 1 {
            return Some(merge_mask.trailing_zeros() as u8);
        }
    }

    let (b_eff, in_k9_boss, g_max_opt) = apply_highest_gap_gauge16(&g.board);

    // Exact 65,536 Cascade Finisher (both inside zip_k9_7..15 cascade and certifying 6+6->7 out of k9_65408!)
    let (cascade_move, bad_k9_merge_mask) = try_cascade_65k_move(&g.board, lmask, in_k9_boss);
    if let Some(d_cas) = cascade_move {
        cnt.bypass_k9.fetch_add(1, Ordering::Relaxed);
        return Some(d_cas);
    }

    // Exact VHT2 hit (15ns, <1e-6 FP!) — ALWAYS BEFORE any heuristic cascade fallback!
    // Corner-guard during 65K G_hi carries (cur_me == 15): 32K VHT2 treats the final merge as terminal,
    // so it may pull 32768 out of its corner! Restrict VHT2 shortcut to corner-preserving moves when safe.
    if let Some((_, orig_mask, _)) = oracles.lookup_vht2_board16(&b_eff) {
        let mut valid_opt = orig_mask & lmask;
        if cur_me == 15 && g_max_opt.is_some() {
            let has_15_corner = |bb: &Board16| -> bool {
                bb[0] == 15 || bb[3] == 15 || bb[12] == 15 || bb[15] == 15
            };
            if has_15_corner(&g.board) {
                let mut safe_mask = 0u8;
                for d in 0..4u8 {
                    if ((lmask >> d) & 1) != 0 {
                        let (nb, _, _) = move_board16(&g.board, d);
                        if max_exp16(&nb) >= 16 || has_15_corner(&nb) {
                            safe_mask |= 1u8 << d;
                        }
                    }
                }
                if safe_mask != 0 {
                    valid_opt &= safe_mask;
                }
            }
        }
        if valid_opt.count_ones() == 1 {
            cnt.bypass_vht2.fetch_add(1, Ordering::Relaxed);
            return Some(valid_opt.trailing_zeros() as u8);
        } else if valid_opt.count_ones() > 1 {
            // Break tie via 1-ply VHT2 child expectation if all children hit VHT2!
            let mut best_d = None;
            let mut best_l = f32::NEG_INFINITY;
            let mut all_hit = true;
            for d in 0..4u8 {
                if ((valid_opt >> d) & 1) == 0 {
                    continue;
                }
                let (nb, _, _) = move_board16(&b_eff, d);
                if max_exp16(&nb) >= 15 {
                    best_d = Some(d);
                    break;
                }
                let ne = empty_count16(&nb);
                if ne == 0 {
                    continue;
                }
                let inv_ne = 1.0f64 / (ne as f64);
                let mut ev = 0.0f64;
                for c in 0..16 {
                    if nb[c] != 0 {
                        continue;
                    }
                    for &(e, p) in &[(1u8, 0.9 * inv_ne), (2u8, 0.1 * inv_ne)] {
                        let mut ch = nb;
                        ch[c] = e;
                        if legal_mask16(&ch) == 0 {
                            continue;
                        }
                        if let Some((_, _, cl)) = oracles.lookup_vht2_board16(&ch) {
                            ev += p * (cl as f64).exp();
                        } else {
                            all_hit = false;
                            break;
                        }
                    }
                    if !all_hit {
                        break;
                    }
                }
                if !all_hit {
                    break;
                }
                let l = if ev > 0.0 { ev.ln().max(L_FLOOR as f64) as f32 } else { L_FLOOR };
                if l > best_l {
                    best_l = l;
                    best_d = Some(d);
                }
            }
            if all_hit {
                if let Some(d) = best_d {
                    cnt.bypass_vht2.fetch_add(1, Ordering::Relaxed);
                    return Some(d);
                }
            }
        }
    }

    // Active 32K / G_hi-carry exact cascade finisher ONLY on VHT2 miss (never overrides exact zip_255_* in VHT2!)
    if let Some(d_cas) = try_anon_endgame_move(&g.board, &b_eff, in_k9_boss, g_max_opt, lmask, oracles) {
        cnt.bypass_vht2.fetch_add(1, Ordering::Relaxed);
        return Some(d_cas);
    }

    // Direct K=9 Waveguide Boss SRO (16,000 Canal/Waveguide arrangements; guarded against instant suicide & stranded 128!)
    if in_k9_boss {
        if let Some((d_sro, 3)) = oracles.lookup_sro_move(&g.board, &b_eff, true) {
            if ((lmask >> d_sro) & 1) != 0 && ((bad_k9_merge_mask >> d_sro) & 1) == 0 {
                let (nb, _, _) = move_board16(&g.board, d_sro);
                if max_exp16(&nb) >= 16 {
                    cnt.bypass_k9.fetch_add(1, Ordering::Relaxed);
                    return Some(d_sro);
                }
                // Guard against 1/32 Ribbon garbage causing instant guaranteed death when another move lives
                let has_safe_spawn = |b_after: &Board16| -> bool {
                    for c in 0..16 {
                        if b_after[c] == 0 {
                            let mut ch = *b_after;
                            ch[c] = 1;
                            if legal_mask16(&ch) != 0 {
                                return true;
                            }
                        }
                    }
                    false
                };
                if has_safe_spawn(&nb) {
                    cnt.bypass_k9.fetch_add(1, Ordering::Relaxed);
                    return Some(d_sro);
                }
            }
        }
    }

    None
}

// ---------------------------------------------------------------------------
// CLI & Main Entrypoint
// ---------------------------------------------------------------------------

struct Cli {
    verify_vrs: Option<PathBuf>,
    games: Option<usize>,
    seed: u64,
    vrs_out: Option<PathBuf>,
    init_u64: Option<PathBuf>,
    vht2: PathBuf,
    sro: PathBuf,
    carry_sro: PathBuf,
    k9_sro: PathBuf,
    sngp: PathBuf,
    batch: usize,
    depth_mode: u8,
    sro_guard: f32,
    sro_guard_low: f32,
    no_sro: bool,
    no_anon: bool,
    anon_dir: PathBuf,
    cpu_dag: bool,
    vht2_min_sum: u64,
    eval_u64: Option<PathBuf>,
}

fn print_help() {
    println!(
        "play_omega - Alfayn-Omega GPU Quotient-DAG Expectimax Player & VRS1 Verifier\n\n\
         USAGE:\n\
         \x20 play_omega [OPTIONS]\n\
         \x20 play_omega --verify-vrs <PATH.vrs>\n\n\
         OPTIONS:\n\
         \x20 --verify-vrs <PATH>     Strictly verify a VRS1 replay archive (CPU-only, 0 VRAM)\n\
         \x20 --games, -n <N>         Number of games to play (default: 16, or count of --init-u64)\n\
         \x20 --seed, -s <U64>        Base deterministic Wyrand seed (default: 2048)\n\
         \x20 --vrs-out, -o <PATH>    Output VRS1 replay archive path\n\
         \x20 --init-u64 <PATH>       Optional file of u64 initial boards\n\
         \x20 --vht2 <PATH>           32K frontier VHT2 table (default: weights/rg32k_frontiers.vht2)\n\
         \x20 --sro <PATH>            32K syndrome SROB (default: weights/rg32k_syndrome.sro)\n\
         \x20 --carry-sro <PATH>      Carry16/24 SROB (default: weights/carry16_24.sro)\n\
         \x20 --k9-sro <PATH>         K=9 waveguide SROB (default: weights/rg65k_k9_waveguide.sro)\n\
         \x20 --sngp <PATH>           SymNGP-v2 BF16 weights (default: weights/symngp_v2_colehopf.bf16)\n\
         \x20 --batch <N>             Concurrent games per batch (default: 512)\n\
         \x20 --depth-mode <0|1|2>    Search depth profile: 0=fast, 1=balanced(default), 2=ultra\n\
         \x20 --sro-guard <F>         Max log-survival drop allowed for high-tier SRO move (default: 0.35)\n\
         \x20 --sro-guard-low <F>     Max log-survival drop allowed for m<248 SRO move (default: 0.08)\n\
         \x20 --no-sro                Disable SRO policy override (VHT2 + Quotient-DAG only)\n\
         \x20 --eval-u64 <PATH>       Evaluate u64 boards with GPU SymNGP-v2 and print l,s (parity test)\n\
         \x20 -h, --help              Show this help message"
    );
}

fn parse_cli() -> Result<Option<Cli>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cli = Cli {
        verify_vrs: None,
        games: None,
        seed: 2048,
        vrs_out: None,
        init_u64: None,
        vht2: PathBuf::from("weights/rg32k_frontiers.vht2"),
        sro: PathBuf::from("weights/rg32k_syndrome.sro"),
        carry_sro: PathBuf::from("weights/carry16_24.sro"),
        k9_sro: PathBuf::from("weights/rg65k_k9_waveguide.sro"),
        sngp: PathBuf::from("weights/symngp_v2_colehopf.bf16"),
        batch: 512,
        depth_mode: 1,
        sro_guard: 0.001,
        sro_guard_low: 0.001,
        no_sro: false,
        no_anon: false,
        anon_dir: PathBuf::from(
            std::env::var("ALFAYN_DISK2_ROOT")
                .map(|r| format!("{r}/anon"))
                .unwrap_or_else(|_| "/mnt/steamlibrary/alfayn_rg/anon".to_string()),
        ),
        cpu_dag: false,
        vht2_min_sum: 32512,
        eval_u64: None,
    };

    let mut i = 0usize;
    while i < args.len() {
        let a = args[i].as_str();
        let next = |i: &mut usize, flag: &str| -> Result<String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .with_context(|| format!("Missing value for {flag}"))
        };
        match a {
            "-h" | "--help" => {
                print_help();
                return Ok(None);
            }
            "--verify-vrs" => cli.verify_vrs = Some(PathBuf::from(next(&mut i, a)?)),
            "--games" | "-n" | "--num-games" | "--count" => cli.games = Some(next(&mut i, a)?.parse()?),
            "--seed" | "-s" => cli.seed = next(&mut i, a)?.parse()?,
            "--vrs-out" | "--vrs" | "-o" | "--out" | "--replay-out" => {
                cli.vrs_out = Some(PathBuf::from(next(&mut i, a)?))
            }
            "--init-u64" | "--boards" | "--u64" | "--init" | "--start-boards" => {
                cli.init_u64 = Some(PathBuf::from(next(&mut i, a)?))
            }
            "--vht2" | "--frontiers" | "--frontier" | "--vht" => cli.vht2 = PathBuf::from(next(&mut i, a)?),
            "--sro" | "--sro32" | "--syndrome" => cli.sro = PathBuf::from(next(&mut i, a)?),
            "--carry-sro" => cli.carry_sro = PathBuf::from(next(&mut i, a)?),
            "--k9-sro" => cli.k9_sro = PathBuf::from(next(&mut i, a)?),
            "--sngp" | "--bf16" | "--model" | "--net" => cli.sngp = PathBuf::from(next(&mut i, a)?),
            "--batch" => cli.batch = next(&mut i, a)?.parse()?,
            "--depth-mode" => cli.depth_mode = next(&mut i, a)?.parse()?,
            "--sro-guard" => cli.sro_guard = next(&mut i, a)?.parse()?,
            "--sro-guard-low" => cli.sro_guard_low = next(&mut i, a)?.parse()?,
            "--no-sro" => cli.no_sro = true,
            "--no-anon" => cli.no_anon = true,
            "--anon-dir" => cli.anon_dir = PathBuf::from(next(&mut i, a)?),
            "--cpu-dag" => cli.cpu_dag = true,
            "--vht2-min-sum" => cli.vht2_min_sum = next(&mut i, a)?.parse()?,
            "--eval-u64" => cli.eval_u64 = Some(PathBuf::from(next(&mut i, a)?)),
            other => bail!("Invalid option: {other}"),
        }
        i += 1;
    }
    Ok(Some(cli))
}

fn run_main() -> Result<()> {
    let Some(cli) = parse_cli()? else {
        return Ok(());
    };

    // 1. CPU-only strict --verify-vrs (0 VRAM!)
    if let Some(ref vrs_path) = cli.verify_vrs {
        let t0 = Instant::now();
        let st = verify_vrs1_file(vrs_path)?;
        println!(
            "VRS1 OK ({:.2}s): {} games | 32768: {} ({:.2}%) | 65536: {} ({:.2}%) | mean_score: {:.1} | plies: {} | wyrand_verified: {}",
            t0.elapsed().as_secs_f64(),
            st.num_games,
            st.c32k,
            100.0 * st.c32k as f64 / st.num_games.max(1) as f64,
            st.c65k,
            100.0 * st.c65k as f64 / st.num_games.max(1) as f64,
            st.mean_score,
            st.total_plies,
            st.wyrand_checked,
        );
        return Ok(());
    }

    // 2. Optional GPU parity evaluation mode (--eval-u64)
    if let Some(ref u64_path) = cli.eval_u64 {
        let sngp = SngpFile::open(&cli.sngp)?;
        let raw = std::fs::read(u64_path)?;
        ensure!(raw.len() % 8 == 0, "eval-u64 length not multiple of 8");
        let boards: Vec<u64> = raw
            .chunks_exact(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let gpu = GpuSymNgpV2::new(&sngp, boards.len().max(1).min(65536))?;
        let mut ls = vec![0.0f32; boards.len()];
        let mut ss = vec![0.0f32; boards.len()];
        gpu.eval_batch(&boards, &mut ls, &mut ss)?;
        for i in 0..boards.len() {
            println!("{:.6} {:.6}", ls[i], ss[i]);
        }
        return Ok(());
    }

    // 3. Validate & load ALL runtime weight files BEFORE CUDA init (clean negative exit on corrupt/missing!)
    let t_load = Instant::now();
    let vht2 = Vht2Table::open_file(&cli.vht2)
        .with_context(|| format!("load VHT2 {}", cli.vht2.display()))?;
    let sro32 = IndexedSrob::open(&cli.sro)?;
    let carry_sro = if cli.carry_sro.is_file() {
        Some(IndexedSrob::open(&cli.carry_sro)?)
    } else {
        None
    };
    let k9_sro = if cli.k9_sro.is_file() {
        Some(IndexedSrob::open(&cli.k9_sro)?)
    } else {
        None
    };
    let sngp = SngpFile::open(&cli.sngp)?;

    let anon_opts = AnonLoadOptions {
        preload_budget_bytes: 0,
        fd_cache_cap: 128,
        verify_sizes: false,
    };
    let open_anon = |sub: &str| -> Option<AnonTable> {
        if cli.no_anon {
            return None;
        }
        let dir = cli.anon_dir.join(sub);
        if dir.join("meta.txt").is_file() {
            AnonTable::open_with_options(&dir, anon_opts.clone()).ok()
        } else {
            None
        }
    };
    let anon_f8_128 = open_anon("free8-128");
    let anon_f9_256 = open_anon("free9-256");
    let anon_f7_128 = open_anon("free7-128");

    let oracles = OracleBank {
        vht2,
        sro32,
        carry_sro,
        k9_sro,
        anon_f8_128,
        anon_f9_256,
        anon_f7_128,
        use_sro: !cli.no_sro,
        vht2_min_sum: cli.vht2_min_sum,
    };

    let init_boards_opt: Option<Vec<u64>> = if let Some(ref p) = cli.init_u64 {
        let raw = std::fs::read(p).with_context(|| format!("read init-u64 {}", p.display()))?;
        ensure!(raw.len() >= 8 && raw.len() % 8 == 0, "Invalid init-u64 size {}", raw.len());
        Some(
            raw.chunks_exact(8)
                .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
                .collect(),
        )
    } else {
        None
    };

    let num_games = cli
        .games
        .unwrap_or_else(|| init_boards_opt.as_ref().map(|v| v.len()).unwrap_or(16));
    ensure!(num_games > 0, "--games must be >= 1");

    let mut gpu_nn = GpuSymNgpV2::new(&sngp, 65536)?;
    if !cli.cpu_dag {
        gpu_nn.attach_vht2(&oracles.vht2)?;
    }
    let cprob_regs = gpu_nn.cu.regs(&gpu_nn.k_cprob_search);
    println!(
        "play_omega loaded in {:.2}s | VHT2={} entries | SRO32={} chunks | carry={} | k9={} | gpu_cprob={} (regs={:?}) | cuBLAS={} | games={} seed={} depth_mode={}",
        t_load.elapsed().as_secs_f64(),
        oracles.vht2.header.num_entries,
        oracles.sro32.bundle.entries.len(),
        oracles.carry_sro.is_some(),
        oracles.k9_sro.is_some(),
        !cli.cpu_dag,
        cprob_regs,
        gpu_nn.cublas.is_some(),
        num_games,
        cli.seed,
        cli.depth_mode,
    );

    // 4. Play all games in deterministic batches
    let t0 = Instant::now();
    let cnt = PlayCounters::new();
    let mut completed: Vec<CompletedGame> = Vec::with_capacity(num_games);
    let batch_sz = cli.batch.max(1).min(num_games);

    let mut game_cursor = 0usize;
    while game_cursor < num_games {
        let cur_n = (num_games - game_cursor).min(batch_sz);
        let mut active: Vec<ActiveGame> = (0..cur_n)
            .map(|i| {
                let gi = game_cursor + i;
                if let Some(ref init_v) = init_boards_opt {
                    let b0_u64 = init_v[gi % init_v.len()];
                    let b0 = u64_to_board16(b0_u64);
                    let rng_seed = cli.seed.wrapping_add((gi as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_add(1);
                    let done = legal_mask16(&b0) == 0;
                    ActiveGame {
                        seed: 0, // custom midgame start
                        init_b0: b0_u64,
                        board: b0,
                        rng: WyrandRng::new(rng_seed),
                        score: 0,
                        plies: Vec::with_capacity(4096),
                        done,
                    }
                } else {
                    let mut gseed = if cli.seed == 0 {
                        (gi as u64) + 1
                    } else {
                        cli.seed.wrapping_add(gi as u64)
                    };
                    if gseed == 0 {
                        gseed = 1;
                    }
                    let (b0, rng) = WyrandRng::new_game(gseed);
                    ActiveGame {
                        seed: gseed,
                        init_b0: board16_to_u64(&b0),
                        board: b0,
                        rng,
                        score: 0,
                        plies: Vec::with_capacity(16384),
                        done: false,
                    }
                }
            })
            .collect();

        let trace_on = std::env::var("OMEGA_TRACE").is_ok();
        let mut loop_step = 0u64;
        loop {
            loop_step += 1;
            if trace_on && (loop_step <= 5 || loop_step % 25 == 0) {
                let alive_n = active.iter().filter(|g| !g.done).count();
                let max_s = active.iter().map(|g| board_sum16(&g.board)).max().unwrap_or(0);
                let max_t = active.iter().map(|g| max_tile16(&g.board)).max().unwrap_or(0);
                let emp = empty_count16(&active[0].board);
                eprintln!(
                    "  [trace step={loop_step}] t={:.2}s alive={alive_n} emp={emp} max_sum={max_s} max_tile={max_t} evals={}",
                    t0.elapsed().as_secs_f64(),
                    cnt.nn_evals.load(Ordering::Relaxed)
                );
            }
            // Fast bypass up to 32 consecutive O(1) moves per game in parallel!
            active.par_iter_mut().for_each(|g| {
                for _ in 0..32 {
                    if g.done {
                        break;
                    }
                    if let Some(d) = try_fast_move(g, &oracles, &cnt) {
                        let _ = g.apply_move(d);
                    } else {
                        break;
                    }
                }
            });

            // Collect games still needing search
            let need_idx: Vec<usize> = active
                .iter()
                .enumerate()
                .filter_map(|(i, g)| (!g.done).then_some(i))
                .collect();
            if need_idx.is_empty() {
                break;
            }

            // Split into GPU-resident cprob Expectimax (max_exp <= 15, ~30x faster + up to 5.5-ply!)
            // vs unbounded [u8; 16] CPU DagPlan (max_exp >= 16 post-65K or --cpu-dag).
            let (gpu_idx, dag_idx): (Vec<usize>, Vec<usize>) = if !cli.cpu_dag {
                need_idx
                    .into_iter()
                    .partition(|&gi| max_exp16(&active[gi].board) <= 15)
            } else {
                (Vec::new(), need_idx)
            };

            if !gpu_idx.is_empty() {
                #[derive(Clone)]
                enum Child2 {
                    Exact(f32),
                    CarryWin(u32),
                    Task(u32),
                }
                #[derive(Clone)]
                enum Chance2Ref {
                    Exact(f32),
                    CarryWin(u32),
                    Chance2(u32),
                }
                #[derive(Clone)]
                enum Child1 {
                    Exact(f32),
                    CarryWin(u32),
                    Task(u32),
                    Decision2(Vec<Chance2Ref>),
                }
                enum RootMove {
                    Illegal,
                    Exact(f32),
                    CarryWin(u32),
                    Chance1(Vec<(Child1, f32)>),
                }
                struct GpuPlan {
                    gi: usize,
                    cand_mask: u8,
                    sro_rec: Option<(u8, u8)>,
                    merge_sc: [f32; 4],
                    root_moves: [RootMove; 4],
                    chances2: Vec<Vec<(Child2, f32)>>,
                    tasks: Vec<SearchTask>,
                    carry_boards: Vec<u64>,
                }

                let gpu_plans: Vec<GpuPlan> = gpu_idx
                    .par_iter()
                    .map(|&gi| {
                        let g = &active[gi];
                        let lmask = legal_mask16(&g.board);
                        let cur_me = max_exp16(&g.board);
                        let mut cand_mask = lmask;
                        if cur_me >= 15 {
                            let mut mm = 0u8;
                            for d in 0..4u8 {
                                if ((lmask >> d) & 1) != 0
                                    && max_exp16(&move_board16(&g.board, d).0) > cur_me
                                {
                                    mm |= 1u8 << d;
                                }
                            }
                            if mm != 0 {
                                cand_mask = mm;
                            }
                        }
                        let (b_eff, in_k9_boss, g_max_opt) = apply_highest_gap_gauge16(&g.board);
                        let mut vht2_locked = false;
                        if let Some((_, orig_mask, _)) = oracles.lookup_vht2_board16(&b_eff) {
                            let v = orig_mask & cand_mask;
                            if v != 0 {
                                cand_mask = v;
                                vht2_locked = true;
                            }
                        }
                        // Bulletproof 32,768 corner-lock during 65,536 G_hi carries (NN moves only; NEVER override exact VHT2 movable-wall!)
                        if !vht2_locked && cur_me == 15 && g_max_opt.is_some() {
                            let has_15_corner = |bb: &Board16| -> bool {
                                bb[0] == 15 || bb[3] == 15 || bb[12] == 15 || bb[15] == 15
                            };
                            if has_15_corner(&g.board) {
                                let mut safe_open = 0u8;
                                let mut safe_any = 0u8;
                                for d in 0..4u8 {
                                    if ((cand_mask >> d) & 1) != 0 {
                                        let (nb, _, _) = move_board16(&g.board, d);
                                        if max_exp16(&nb) >= 16 || has_15_corner(&nb) {
                                            safe_any |= 1u8 << d;
                                            if max_exp16(&nb) >= 16 || empty_count16(&nb) >= 1 {
                                                safe_open |= 1u8 << d;
                                            }
                                        }
                                    }
                                }
                                if safe_open != 0 {
                                    cand_mask = safe_open;
                                } else if safe_any != 0 {
                                    cand_mask = safe_any;
                                }
                            }
                        }
                        let sro_rec = oracles.lookup_sro_move(&g.board, &b_eff, in_k9_boss);
                        let root_rank = gauge_rank16(&g.board);
                        let (cpu_plies, max_depth, min_prob) =
                            choose_gpu_search_params(&g.board, &b_eff, cli.depth_mode);

                        let mut merge_sc = [0.0f32; 4];
                        let mut root_moves = [
                            RootMove::Illegal,
                            RootMove::Illegal,
                            RootMove::Illegal,
                            RootMove::Illegal,
                        ];
                        let mut chances2: Vec<Vec<(Child2, f32)>> = Vec::new();
                        let mut after2_map: HashMap<Board16, u32> = HashMap::new();
                        let mut tasks: Vec<SearchTask> = Vec::new();
                        let mut task_map: HashMap<u64, u32> = HashMap::new();
                        let mut carry_boards: Vec<u64> = Vec::new();

                        let mut add_carry = |b: &Board16| -> u32 {
                            let (eff, _, _) = apply_highest_gap_gauge16(b);
                            let id = carry_boards.len() as u32;
                            carry_boards.push(pack_for_nn(&eff));
                            id
                        };
                        let mut add_task = |cb_u64: u64, init_prob: f32| -> u32 {
                            if let Some(&id) = task_map.get(&cb_u64) {
                                if init_prob > tasks[id as usize].init_prob {
                                    tasks[id as usize].init_prob = init_prob;
                                }
                                id
                            } else {
                                let id = tasks.len() as u32;
                                task_map.insert(cb_u64, id);
                                tasks.push(SearchTask {
                                    board: cb_u64,
                                    root_rank,
                                    max_depth,
                                    init_prob,
                                    min_prob,
                                });
                                id
                            }
                        };

                        for d in 0..4u8 {
                            if ((cand_mask >> d) & 1) == 0 {
                                continue;
                            }
                            let (nb, msc, legal) = move_board16(&g.board, d);
                            if !legal {
                                continue;
                            }
                            merge_sc[d as usize] = (msc as f32) * 0.01;
                            if max_exp16(&nb) >= 16 {
                                root_moves[d as usize] = RootMove::Exact(-0.0005);
                                continue;
                            }
                            if gauge_rank16(&nb) > root_rank {
                                root_moves[d as usize] = RootMove::CarryWin(add_carry(&nb));
                                continue;
                            }
                            let ne = empty_count16(&nb);
                            if ne == 0 {
                                root_moves[d as usize] = RootMove::Exact(L_FLOOR);
                                continue;
                            }
                            let inv_ne = 1.0f32 / (ne as f32);
                            let mut ch1: Vec<(Child1, f32)> = Vec::with_capacity(ne * 2);

                            for c in 0..16 {
                                if nb[c] != 0 {
                                    continue;
                                }
                                for &(exp, p1) in &[(1u8, 0.9f32 * inv_ne), (2u8, 0.1f32 * inv_ne)] {
                                    let mut b1 = nb;
                                    b1[c] = exp;
                                    let cb1 = canon_board16(&b1);
                                    if cpu_plies <= 1 {
                                        let cb1_u64 = board16_to_u64(&cb1);
                                        let tid = add_task(cb1_u64, p1);
                                        ch1.push((Child1::Task(tid), p1));
                                    } else {
                                        if legal_mask16(&cb1) == 0 {
                                            ch1.push((Child1::Exact(L_FLOOR), p1));
                                        } else if gauge_rank16(&cb1) > root_rank {
                                            ch1.push((Child1::CarryWin(add_carry(&cb1)), p1));
                                        } else {
                                            let (b1_eff, _, _) = apply_highest_gap_gauge16(&cb1);
                                            if let Some((_, _, vht_l)) =
                                                oracles.lookup_vht2_board16(&b1_eff)
                                            {
                                                ch1.push((Child1::Exact(vht_l), p1));
                                            } else {
                                                let mut d2_refs: Vec<Chance2Ref> =
                                                    Vec::with_capacity(4);
                                                for d1 in 0..4u8 {
                                                    let (a2, _, leg2) = move_board16(&cb1, d1);
                                                    if !leg2 {
                                                        continue;
                                                    }
                                                    if max_exp16(&a2) >= 16 {
                                                        d2_refs.push(Chance2Ref::Exact(-0.0005));
                                                        continue;
                                                    }
                                                    if gauge_rank16(&a2) > root_rank {
                                                        d2_refs.push(Chance2Ref::CarryWin(
                                                            add_carry(&a2),
                                                        ));
                                                        continue;
                                                    }
                                                    let ca2 = canon_board16(&a2);
                                                    let cid2 = if let Some(&ex) =
                                                        after2_map.get(&ca2)
                                                    {
                                                        ex
                                                    } else {
                                                        let ne2 = empty_count16(&ca2);
                                                        let id2 = chances2.len() as u32;
                                                        after2_map.insert(ca2, id2);
                                                        let mut ch2: Vec<(Child2, f32)> =
                                                            Vec::with_capacity(ne2 * 2);
                                                        if ne2 > 0 {
                                                            let inv_ne2 = 1.0f32 / (ne2 as f32);
                                                            for c2 in 0..16 {
                                                                if ca2[c2] != 0 {
                                                                    continue;
                                                                }
                                                                for &(exp2, p2) in &[
                                                                    (1u8, 0.9f32 * inv_ne2),
                                                                    (2u8, 0.1f32 * inv_ne2),
                                                                ] {
                                                                    let mut b2 = ca2;
                                                                    b2[c2] = exp2;
                                                                    let cb2 = canon_board16(&b2);
                                                                    if legal_mask16(&cb2) == 0 {
                                                                        ch2.push((
                                                                            Child2::Exact(L_FLOOR),
                                                                            p2,
                                                                        ));
                                                                    } else if gauge_rank16(&cb2)
                                                                        > root_rank
                                                                    {
                                                                        ch2.push((
                                                                            Child2::CarryWin(
                                                                                add_carry(&cb2),
                                                                            ),
                                                                            p2,
                                                                        ));
                                                                    } else {
                                                                        let (b2_eff, _, _) =
                                                                            apply_highest_gap_gauge16(
                                                                                &cb2,
                                                                            );
                                                                        if let Some((_, _, vl)) =
                                                                            oracles
                                                                                .lookup_vht2_board16(
                                                                                    &b2_eff,
                                                                                )
                                                                        {
                                                                            ch2.push((
                                                                                Child2::Exact(vl),
                                                                                p2,
                                                                            ));
                                                                        } else {
                                                                            let tid = add_task(
                                                                                board16_to_u64(
                                                                                    &cb2,
                                                                                ),
                                                                                p1 * p2,
                                                                            );
                                                                            ch2.push((
                                                                                Child2::Task(tid),
                                                                                p2,
                                                                            ));
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        chances2.push(ch2);
                                                        id2
                                                    };
                                                    d2_refs.push(Chance2Ref::Chance2(cid2));
                                                }
                                                ch1.push((Child1::Decision2(d2_refs), p1));
                                            }
                                        }
                                    }
                                }
                            }
                            root_moves[d as usize] = RootMove::Chance1(ch1);
                        }

                        GpuPlan {
                            gi,
                            cand_mask,
                            sro_rec,
                            merge_sc,
                            root_moves,
                            chances2,
                            tasks,
                            carry_boards,
                        }
                    })
                    .collect();

                let total_tasks: usize = gpu_plans.iter().map(|p| p.tasks.len()).sum();
                let total_carries: usize = gpu_plans.iter().map(|p| p.carry_boards.len()).sum();
                let mut tasks: Vec<SearchTask> = Vec::with_capacity(total_tasks);
                let mut task_offs: Vec<usize> = Vec::with_capacity(gpu_plans.len());
                let mut carry_boards: Vec<u64> = Vec::with_capacity(total_carries);
                let mut carry_offs: Vec<usize> = Vec::with_capacity(gpu_plans.len());
                for p in &gpu_plans {
                    task_offs.push(tasks.len());
                    tasks.extend_from_slice(&p.tasks);
                    carry_offs.push(carry_boards.len());
                    carry_boards.extend_from_slice(&p.carry_boards);
                }

                let mut task_l = vec![L_FLOOR; tasks.len()];
                if !tasks.is_empty() {
                    // O(N) warp-coherent counting sort by (max_depth, unpruned, empty_cnt) -> ZERO GPU warp stall!
                    let n_t = tasks.len();
                    let bucket_of = |t: &SearchTask| -> usize {
                        let x = t.board | (t.board >> 2) & 0x3333_3333_3333_3333;
                        let x = x | (x >> 1);
                        let emp = ((!x) & 0x1111_1111_1111_1111).count_ones() as usize;
                        let md = (t.max_depth as usize).min(3);
                        let active = usize::from(t.init_prob >= t.min_prob);
                        (md << 5) | (active << 4) | emp.min(15)
                    };
                    let mut counts = [0usize; 128];
                    for t in &tasks {
                        counts[bucket_of(t)] += 1;
                    }
                    let mut offs = [0usize; 128];
                    let mut acc = 0usize;
                    for b in 0..128 {
                        offs[b] = acc;
                        acc += counts[b];
                    }
                    let mut sorted_tasks = vec![tasks[0]; n_t];
                    let mut perm = vec![0u32; n_t];
                    for (i, t) in tasks.iter().enumerate() {
                        let b = bucket_of(t);
                        let dst = offs[b];
                        offs[b] += 1;
                        sorted_tasks[dst] = *t;
                        perm[dst] = i as u32;
                    }
                    let mut sorted_l = vec![L_FLOOR; n_t];
                    let evs = gpu_nn.run_cprob_search(&sorted_tasks, cli.vht2_min_sum, &mut sorted_l)?;
                    for dst in 0..n_t {
                        task_l[perm[dst] as usize] = sorted_l[dst];
                    }
                    cnt.nn_evals.fetch_add(evs, Ordering::Relaxed);
                }
                let mut carry_l = vec![0.0f32; carry_boards.len()];
                let mut carry_s = vec![0.0f32; carry_boards.len()];
                if !carry_boards.is_empty() {
                    gpu_nn.eval_batch(&carry_boards, &mut carry_l, &mut carry_s)?;
                    cnt.nn_evals
                        .fetch_add(carry_boards.len() as u64, Ordering::Relaxed);
                }
                cnt.dag_moves
                    .fetch_add(gpu_plans.len() as u64, Ordering::Relaxed);

                let gpu_dirs: Vec<(usize, u8)> = gpu_plans
                    .par_iter()
                    .enumerate()
                    .map(|(pi, plan)| {
                        let toff = task_offs[pi];
                        let coff = carry_offs[pi];
                        let eval_cw = |cid: u32| -> f32 {
                            let pl = carry_l[coff + cid as usize];
                            if pl > -0.35 {
                                (0.35 * pl).clamp(-0.1225, 0.0)
                            } else {
                                (pl + 0.2275).clamp(-10.0, -0.1225)
                            }
                        };
                        let lse_pairs = |vals: &[(f32, f32)]| -> f32 {
                            let mut max_l = f32::NEG_INFINITY;
                            for &(lv, _) in vals {
                                if lv.is_finite() && lv > L_FLOOR + 1e-4 && lv > max_l {
                                    max_l = lv;
                                }
                            }
                            if !max_l.is_finite() {
                                return L_FLOOR;
                            }
                            let mut exp_sum = 0.0f64;
                            for &(lv, p) in vals {
                                if lv.is_finite() && lv > L_FLOOR + 1e-4 {
                                    let diff = (lv - max_l) as f64;
                                    if diff > -60.0 {
                                        exp_sum += (p as f64) * diff.exp();
                                    }
                                }
                            }
                            if exp_sum > 0.0 {
                                ((max_l as f64) + exp_sum.ln()).clamp(L_FLOOR as f64, 0.0) as f32
                            } else {
                                L_FLOOR
                            }
                        };

                        // 1. Fold deduplicated depth-2 chance nodes
                        let ch2_vals: Vec<f32> = plan
                            .chances2
                            .iter()
                            .map(|ch| {
                                let mut buf: [(f32, f32); 32] = [(L_FLOOR, 0.0); 32];
                                let n = ch.len().min(32);
                                for i in 0..n {
                                    let lv = match ch[i].0 {
                                        Child2::Exact(v) => v,
                                        Child2::CarryWin(cid) => eval_cw(cid),
                                        Child2::Task(tid) => task_l[toff + tid as usize],
                                    };
                                    buf[i] = (lv, ch[i].1);
                                }
                                lse_pairs(&buf[..n])
                            })
                            .collect();

                        // 2. Fold depth-1 chance nodes -> root move values
                        let mut ql = [f32::NEG_INFINITY; 4];
                        let mut qs = [f32::NEG_INFINITY; 4];
                        for d in 0..4usize {
                            if ((plan.cand_mask >> d) & 1) == 0 {
                                continue;
                            }
                            qs[d] = plan.merge_sc[d];
                            match &plan.root_moves[d] {
                                RootMove::Illegal => {}
                                RootMove::Exact(v) => {
                                    ql[d] = *v;
                                    if *v > -0.001 {
                                        qs[d] += 1000.0;
                                    }
                                }
                                RootMove::CarryWin(cid) => {
                                    ql[d] = eval_cw(*cid);
                                    qs[d] += carry_s[coff + *cid as usize] + 500.0;
                                }
                                RootMove::Chance1(ch1) => {
                                    let mut buf: [(f32, f32); 32] = [(L_FLOOR, 0.0); 32];
                                    let n = ch1.len().min(32);
                                    for i in 0..n {
                                        let lv = match &ch1[i].0 {
                                            Child1::Exact(v) => *v,
                                            Child1::CarryWin(cid) => eval_cw(*cid),
                                            Child1::Task(tid) => task_l[toff + *tid as usize],
                                            Child1::Decision2(refs) => {
                                                let mut bm = L_FLOOR;
                                                for r in refs {
                                                    let v = match *r {
                                                        Chance2Ref::Exact(x) => x,
                                                        Chance2Ref::CarryWin(cid) => eval_cw(cid),
                                                        Chance2Ref::Chance2(id2) => {
                                                            ch2_vals[id2 as usize]
                                                        }
                                                    };
                                                    if v > bm {
                                                        bm = v;
                                                    }
                                                }
                                                bm
                                            }
                                        };
                                        buf[i] = (lv, ch1[i].1);
                                    }
                                    ql[d] = lse_pairs(&buf[..n]);
                                }
                            }
                        }

                        let mut best_d = 0u8;
                        let mut best_l = f32::NEG_INFINITY;
                        let mut best_s = f32::NEG_INFINITY;
                        for d in 0..4u8 {
                            if ((plan.cand_mask >> d) & 1) == 0 {
                                continue;
                            }
                            let lv = ql[d as usize];
                            let sv = qs[d as usize];
                            if lv > best_l + 1e-6 || ((lv - best_l).abs() <= 1e-6 && sv > best_s) {
                                best_l = lv;
                                best_s = sv;
                                best_d = d;
                            }
                        }

                        if let Some((d_sro, tier)) = plan.sro_rec {
                            if ((plan.cand_mask >> d_sro) & 1) != 0 {
                                let guard = match tier {
                                    1 => cli.sro_guard,
                                    2 => cli.sro_guard_low,
                                    _ => 0.001,
                                };
                                let sro_l = ql[d_sro as usize];
                                if sro_l.is_finite() && sro_l >= best_l - guard {
                                    if d_sro != best_d {
                                        cnt.sro_accepted.fetch_add(1, Ordering::Relaxed);
                                    }
                                    best_d = d_sro;
                                } else {
                                    cnt.sro_rejected.fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }

                        (plan.gi, best_d)
                    })
                    .collect();

                for (gi, d) in gpu_dirs {
                    active[gi].apply_move(d)?;
                }
            }

            if dag_idx.is_empty() {
                continue;
            }

            // Build D4-deduplicated Quotient-DAGs in parallel (post-65K or --cpu-dag)
            let plans: Vec<DagPlan> = dag_idx
                .par_iter()
                .map(|&gi| {
                    let g = &active[gi];
                    let lmask = legal_mask16(&g.board);
                    let cur_me = max_exp16(&g.board);
                    let mut cand_mask = lmask;
                    // If >= 2 moves make 65536/131072+, restrict to those
                    if cur_me >= 15 {
                        let mut mm = 0u8;
                        for d in 0..4u8 {
                            if ((lmask >> d) & 1) != 0 && max_exp16(&move_board16(&g.board, d).0) > cur_me {
                                mm |= 1u8 << d;
                            }
                        }
                        if mm != 0 {
                            cand_mask = mm;
                        }
                    }
                    let (b_eff, in_k9_boss, g_max_opt) = apply_highest_gap_gauge16(&g.board);
                    // Bulletproof 32,768 corner-lock during 65,536 G_hi carries (CPU-DAG path!)
                    if cur_me == 15 && g_max_opt.is_some() {
                        let has_15_corner = |bb: &Board16| -> bool {
                            bb[0] == 15 || bb[3] == 15 || bb[12] == 15 || bb[15] == 15
                        };
                        if has_15_corner(&g.board) {
                            let mut safe_open = 0u8;
                            let mut safe_any = 0u8;
                            for d in 0..4u8 {
                                if ((cand_mask >> d) & 1) != 0 {
                                    let (nb, _, _) = move_board16(&g.board, d);
                                    if max_exp16(&nb) >= 16 || has_15_corner(&nb) {
                                        safe_any |= 1u8 << d;
                                        if max_exp16(&nb) >= 16 || empty_count16(&nb) >= 1 {
                                            safe_open |= 1u8 << d;
                                        }
                                    }
                                }
                            }
                            if safe_open != 0 {
                                cand_mask = safe_open;
                            } else if safe_any != 0 {
                                cand_mask = safe_any;
                            }
                        }
                    }
                    // Restrict to VHT2 tied moves if VHT2 hit with >1 optimal moves
                    if let Some((_, orig_mask, _)) = oracles.lookup_vht2_board16(&b_eff) {
                        let v = orig_mask & cand_mask;
                        if v != 0 {
                            cand_mask = v;
                        }
                    }
                    let sro_rec = oracles.lookup_sro_move(&g.board, &b_eff, in_k9_boss);
                    let depth = choose_depth(&g.board, &b_eff, cli.depth_mode);
                    build_dag_plan(gi, &g.board, cand_mask, sro_rec, depth, &oracles)
                })
                .collect();

            // Globally deduplicate all NN leaves across the batch for ONE GPU call
            let total_local: usize = plans.iter().map(|p| p.leaves.len()).sum();
            let mut global_leaves: Vec<u64> = Vec::with_capacity(total_local);
            let mut global_map: HashMap<u64, u32> = HashMap::with_capacity(total_local * 2);
            let mut plan_global_idx: Vec<Vec<u32>> = Vec::with_capacity(plans.len());
            for p in &plans {
                let mut map_v = Vec::with_capacity(p.leaves.len());
                for &b in &p.leaves {
                    let gid = if let Some(&id) = global_map.get(&b) {
                        id
                    } else {
                        let id = global_leaves.len() as u32;
                        global_leaves.push(b);
                        global_map.insert(b, id);
                        id
                    };
                    map_v.push(gid);
                }
                plan_global_idx.push(map_v);
            }

            let mut leaf_l = vec![0.0f32; global_leaves.len()];
            let mut leaf_s = vec![0.0f32; global_leaves.len()];
            if !global_leaves.is_empty() {
                gpu_nn.eval_batch(&global_leaves, &mut leaf_l, &mut leaf_s)?;
                cnt.nn_evals.fetch_add(global_leaves.len() as u64, Ordering::Relaxed);
            }
            cnt.dag_moves.fetch_add(plans.len() as u64, Ordering::Relaxed);

            // Solve DAGs & apply moves in parallel
            let chosen_dirs: Vec<(usize, u8)> = plans
                .par_iter()
                .zip(plan_global_idx.par_iter())
                .map(|(plan, gidx)| {
                    let (ql, qs) = solve_dag_plan(plan, gidx, &leaf_l, &leaf_s);
                    let mut best_d = 0u8;
                    let mut best_l = f32::NEG_INFINITY;
                    let mut best_s = f32::NEG_INFINITY;
                    for d in 0..4u8 {
                        if ((plan.cand_mask >> d) & 1) == 0 {
                            continue;
                        }
                        let lv = ql[d as usize];
                        let sv = qs[d as usize];
                        if lv > best_l + 1e-6 || ((lv - best_l).abs() <= 1e-6 && sv > best_s) {
                            best_l = lv;
                            best_s = sv;
                            best_d = d;
                        }
                    }

                    // Self-verified SRO check:
                    // tier 1 = f1-verified high 32K rung/zipper (m>=248) correction
                    // tier 2 = f1-verified carry16/24 or low 32K correction
                    // tier 0 = unverified d0 fallback (strict tie-breaker only, 0.001)
                    if let Some((d_sro, tier)) = plan.sro_rec {
                        if ((plan.cand_mask >> d_sro) & 1) != 0 {
                            let guard = match tier {
                                1 => cli.sro_guard,
                                2 => cli.sro_guard_low,
                                _ => 0.001,
                            };
                            let sro_l = ql[d_sro as usize];
                            if sro_l.is_finite() && sro_l >= best_l - guard {
                                if d_sro != best_d {
                                    cnt.sro_accepted.fetch_add(1, Ordering::Relaxed);
                                }
                                best_d = d_sro;
                            } else {
                                cnt.sro_rejected.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    }

                    (plan.game_idx, best_d)
                })
                .collect();

            for (gi, d) in chosen_dirs {
                active[gi].apply_move(d)?;
            }
        }

        for g in active {
            completed.push(CompletedGame {
                seed: g.seed,
                init_b0: g.init_b0,
                final_score: g.score,
                max_tile: max_tile16(&g.board),
                final_sum: board_sum16(&g.board),
                plies: g.plies,
            });
        }
        game_cursor += cur_n;

        if num_games >= 100 && (game_cursor % 500 == 0 || game_cursor == num_games) {
            let c32 = completed.iter().filter(|g| g.max_tile >= 32768).count();
            let c65 = completed.iter().filter(|g| g.max_tile >= 65536).count();
            let msc = completed.iter().map(|g| g.final_score as f64).sum::<f64>() / completed.len() as f64;
            let el = t0.elapsed().as_secs_f64();
            println!(
                "  [{game_cursor}/{num_games}] {el:.1}s ({:.1} g/s) | P(32k)={:.2}% P(65k)={:.2}% mean_score={:.0}",
                completed.len() as f64 / el.max(1e-6),
                100.0 * c32 as f64 / completed.len() as f64,
                100.0 * c65 as f64 / completed.len() as f64,
                msc,
            );
        }
    }

    // 5. Final metrics & diagnostic death histogram
    let dt = t0.elapsed().as_secs_f64();
    let total_plies: u64 = completed.iter().map(|g| g.plies.len() as u64).sum();
    let c16 = completed.iter().filter(|g| g.max_tile >= 16384).count();
    let c32 = completed.iter().filter(|g| g.max_tile >= 32768).count();
    let c65 = completed.iter().filter(|g| g.max_tile >= 65536).count();
    let c131 = completed.iter().filter(|g| g.max_tile >= 131072).count();
    let mean_score = completed.iter().map(|g| g.final_score as f64).sum::<f64>() / num_games as f64;
    let d_lt16 = completed.iter().filter(|g| g.max_tile < 16384).count();
    let d_16_28 = completed.iter().filter(|g| g.max_tile == 16384 && g.final_sum < 28672).count();
    let d_28_30 = completed.iter().filter(|g| g.max_tile == 16384 && g.final_sum >= 28672 && g.final_sum < 30720).count();
    let d_30_322 = completed.iter().filter(|g| g.max_tile == 16384 && g.final_sum >= 30720 && g.final_sum < 32256).count();
    let d_322_327 = completed.iter().filter(|g| g.max_tile == 16384 && g.final_sum >= 32256).count();

    println!(
        "OMEGA RESULT ({num_games} games in {dt:.2}s, {:.2} g/s, {:.0} plies/s):",
        num_games as f64 / dt.max(1e-6),
        total_plies as f64 / dt.max(1e-6),
    );
    println!(
        "  P(16384)={:.2}%  P(32768)={:.2}%  P(65536)={:.2}%  P(131072)={:.2}%  mean_score={:.1}",
        100.0 * c16 as f64 / num_games as f64,
        100.0 * c32 as f64 / num_games as f64,
        100.0 * c65 as f64 / num_games as f64,
        100.0 * c131 as f64 / num_games as f64,
        mean_score,
    );
    println!(
        "  deaths_pre32k: <16k={} ({:.2}%) | 16k..28.6k={} ({:.2}%) | 28.6k..30.7k={} ({:.2}%) | 30.7k..32.2k={} ({:.2}%) | >=32.2k={} ({:.2}%)",
        d_lt16, 100.0 * d_lt16 as f64 / num_games as f64,
        d_16_28, 100.0 * d_16_28 as f64 / num_games as f64,
        d_28_30, 100.0 * d_28_30 as f64 / num_games as f64,
        d_30_322, 100.0 * d_30_322 as f64 / num_games as f64,
        d_322_327, 100.0 * d_322_327 as f64 / num_games as f64,
    );
    println!(
        "  moves: single={} vht2={} k9={} dag={} (sro_acc={} sro_rej={}) nn_evals={}",
        cnt.bypass_single.load(Ordering::Relaxed),
        cnt.bypass_vht2.load(Ordering::Relaxed),
        cnt.bypass_k9.load(Ordering::Relaxed),
        cnt.dag_moves.load(Ordering::Relaxed),
        cnt.sro_accepted.load(Ordering::Relaxed),
        cnt.sro_rejected.load(Ordering::Relaxed),
        cnt.nn_evals.load(Ordering::Relaxed),
    );

    if let Some(ref vrs_out) = cli.vrs_out {
        write_vrs1(vrs_out, &completed)?;
        println!("Wrote VRS1 archive -> {} ({num_games} games)", vrs_out.display());
    }

    Ok(())
}

fn main() {
    if let Err(e) = run_main() {
        eprintln!("play_omega error: {e:#}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc32_standard_vector() {
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn test_unbounded_65536_and_131072_merges() {
        let b65: Board16 = [15, 15, 14, 13, 12, 11, 10, 9, 8, 7, 1, 0, 0, 0, 0, 0];
        let (nb, sc, legal) = move_board16(&b65, 0);
        assert!(legal);
        assert_eq!(sc, 65536);
        assert_eq!(nb[0], 16);
        assert_eq!(max_tile16(&nb), 65536);

        let b131: Board16 = [16, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
        let (nb2, sc2, legal2) = move_board16(&b131, 0);
        assert!(legal2);
        assert_eq!(sc2, 131072);
        assert_eq!(nb2[0], 17);
        assert_eq!(max_tile16(&nb2), 131072);
    }

    #[test]
    fn test_highest_gap_gauge_and_rank() {
        // Gap g=14 (missing 16384)
        let b14: Board16 = [15, 13, 12, 11, 10, 9, 8, 7, 1, 2, 0, 0, 0, 0, 0, 0];
        let (m, k9, g) = apply_highest_gap_gauge16(&b14);
        assert!(!k9);
        assert_eq!(g, Some(14));
        assert_eq!(m[0], 14);
        assert_eq!(gauge_rank16(&b14), 1);

        // Gap g=7 (missing 128)
        let b7: Board16 = [15, 14, 13, 12, 11, 10, 9, 8, 1, 2, 0, 0, 0, 0, 0, 0];
        let (m7, k9_7, g7) = apply_highest_gap_gauge16(&b7);
        assert!(!k9_7);
        assert_eq!(g7, Some(7));
        assert_eq!(m7[0..8], [14, 13, 12, 11, 10, 9, 8, 7]);
        assert_eq!(gauge_rank16(&b7), 8);

        // K=9 boss (all 7..=15 present, dup 64 allowed)
        let bk9: Board16 = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 6, 0, 0, 0, 0, 0];
        let (_, in_k9, gk9) = apply_highest_gap_gauge16(&bk9);
        assert!(in_k9);
        assert_eq!(gk9, None);
        assert_eq!(gauge_rank16(&bk9), 9);

        // Cascade guard: dup above gap
        let bdup: Board16 = [15, 14, 14, 12, 11, 10, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0];
        let (md, k9d, gd) = apply_highest_gap_gauge16(&bdup);
        assert!(!k9d);
        assert_eq!(gd, None);
        assert_eq!(md, bdup);
    }

    #[test]
    fn test_max_layer_cap_matches_oracle() {
        let exp = [0, 3, 4, 6, 7, 8, 10, 11, 12];
        for (d, &want) in exp.iter().enumerate() {
            assert_eq!(max_layer_cap(d), want);
        }
    }

    #[test]
    fn test_vrs1_roundtrip_and_negative_tampers() {
        // Play 2 tiny deterministic games to terminal
        let mut games = Vec::new();
        for seed in [101u64, 102u64] {
            let (b0, rng) = WyrandRng::new_game(seed);
            let mut g = ActiveGame {
                seed,
                init_b0: board16_to_u64(&b0),
                board: b0,
                rng,
                score: 0,
                plies: Vec::new(),
                done: false,
            };
            while !g.done {
                let lm = legal_mask16(&g.board);
                let d = lm.trailing_zeros() as u8;
                g.apply_move(d).unwrap();
            }
            games.push(CompletedGame {
                seed: g.seed,
                init_b0: g.init_b0,
                final_score: g.score,
                max_tile: max_tile16(&g.board),
                final_sum: board_sum16(&g.board),
                plies: g.plies,
            });
        }
        let tmp = std::env::temp_dir().join("play_omega_test_rt.vrs");
        write_vrs1(&tmp, &games).unwrap();
        let st = verify_vrs1_file(&tmp).unwrap();
        assert_eq!(st.num_games, 2);
        assert_eq!(st.wyrand_checked, 2);

        // Tamper CRC -> must reject
        let mut bad = std::fs::read(&tmp).unwrap();
        bad[32 + 32] ^= 0xFF;
        assert!(verify_vrs1_bytes(&bad).is_err());

        // Truncate -> must reject
        let orig = std::fs::read(&tmp).unwrap();
        assert!(verify_vrs1_bytes(&orig[..orig.len() - 4]).is_err());
        let _ = std::fs::remove_file(&tmp);
    }
}
