//! fibre_rg: Generalized Footprint-Grouped Cascade-RG GPU Retrograde Solver (M2B / M3 / M4).
//!
//! Solves binary-odometer rungs + Transient Zipper Bridges (M2 `--mode 32k`),
//! K=8/G=6 carry excursion tables (M3 `--mode carry`), and K=9/G=7 65536 endgame
//! (M4 `--mode k9`), emitting self-describing `manifest.txt` + 12-byte `RungRecord`
//! `.bin` files (`IC-M2-3`) under `--out-dir`.

use anyhow::{bail, ensure, Context, Result};
use g2048::anon_atlas::AnonTable;
use g2048::args;
use g2048::blkt::{fsym, hv, Blk, LOW};
use g2048::blku::canon_arr;
use g2048::cuda::{Cuda, DevPtr, Kernel, Stream};
use g2048::sro::{base_policy_d0, canon_board, mix64, zipper_id};
use rayon::prelude::*;
use std::arch::x86_64::{_pdep_u64, _pext_u64};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const RG_INVALID_OFF: u64 = u64::MAX;
const RECORD_BYTES: usize = 12;
const DEFAULT_ANON_DIR: &str = "/mnt/steamlibrary/alfayn_rg/anon";
const DEFAULT_OUT_DIR: &str = "/mnt/steamlibrary/alfayn_rg/rungs";
const MAX_MANAGED_3CH_BYTES: usize = 5_000_000_000;
const MAX_VRAM_ALL_BYTES: usize = 4_800_000_000;
const MAX_VRAM_A_BYTES: usize = 5_100_000_000;
const STAGE_CAP_BYTES: usize = 64 * 1024 * 1024;
const PASS_V_CHUNK_STATES: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SolveMode {
    Mode32k,
    Carry,
    K9,
    TestRung,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VMode {
    Both,
    Plus,
    Minus,
    Pml,
}

impl VMode {
    fn kernel_override(self) -> i32 {
        match self {
            VMode::Both | VMode::Pml => 0,
            VMode::Plus => 1,
            VMode::Minus => 2,
        }
    }
}

#[derive(Clone, Debug)]
struct CliConfig {
    mode: SolveMode,
    g_exp: Option<usize>,
    k: Option<usize>,
    giant_mask: Option<u32>,
    carry_id: String,
    target_exp: Option<u32>,
    excursion_depth: Option<u32>,
    h_cap: Option<usize>,
    arr_cap: Option<usize>,
    only: Option<Vec<u32>>,
    anon_dir: Option<PathBuf>,
    anon_none: bool,
    out_dir: PathBuf,
    seed_boards: Vec<PathBuf>,
    v_mode: VMode,
    rungs: (u32, u32),
    v8out_test: Option<PathBuf>,
    arr_out: Option<PathBuf>,
    dump_all: bool,
    zip_test: bool,
    dup_exp: Option<u8>,
    dry_run: bool,
}

fn print_help() {
    println!(
        "fibre_rg — Footprint-Grouped Cascade-RG GPU Retrograde Solver\n\
         \n\
         USAGE:\n\
           fibre_rg [OPTIONS]\n\
         \n\
         OPTIONS:\n\
           --mode <32k|carry|k9|test-rung>   Solver mode (default: 32k)\n\
           --g <6|7>                         Giant-tile threshold exponent\n\
           --k <u32>                         Giant-tile count K\n\
           --giant-mask <0xHEX|e1,e2,...>    Bitmask or comma exponents of giant tiles\n\
           --carry-id <16384|24576|both>     Carry mode target (default: both)\n\
           --target-exp <u32>                Win exponent (13..=16, or 7 for Blk test)\n\
           --excursion-depth <u32>           BFS excursion depth D\n\
           --h-cap <u32>                     Content half-sum cap override\n\
           --arr-cap <u32>                   Arrangement cap override\n\
           --only <LAYOUT,LAYOUT,...>        Comma-separated 4x4 X/. or hex masks\n\
           --anon-dir <PATH|none>            M1 AnonAtlas root (default: {DEFAULT_ANON_DIR})\n\
           --out-dir <PATH>                  Output directory (default: {DEFAULT_OUT_DIR})\n\
           --seed-boards <CSV>               Comma-separated .u64 seed board files\n\
           --v-mode <both|plus|minus|pml>    PML boundary mode (default: both)\n\
           --rungs <m_lo..m_hi|m>            Rung range for --mode 32k (default: 224..255)\n\
           --v8out-test <DIR>                Export U{{h}}.bin + meta.txt in test-rung mode\n\
           --arr-out <FILE>                  Export canonical arrangements (.u64) in test-rung\n\
           --dump-all                        Export all non-terminal states in test-rung\n\
           --zip-test                        Test Rung 255 -> Zip(255,7) pair in test-rung\n\
           -h, --help                        Print this help and exit"
    );
}

fn parse_only_token(tok: &str) -> Result<u32> {
    let s = tok.trim();
    ensure!(!s.is_empty(), "empty --only token");
    if s.contains('/') {
        let rows: Vec<&str> = s.split('/').collect();
        ensure!(rows.len() == 4, "invalid --only layout rows in '{s}'");
        let mut m = 0u32;
        for (r, row) in rows.iter().enumerate() {
            ensure!(row.len() == 4, "invalid --only row len in '{s}'");
            for (c, ch) in row.chars().enumerate() {
                match ch {
                    'X' => m |= 1u32 << (4 * r + c),
                    '.' => {}
                    _ => bail!("invalid char '{ch}' in --only layout '{s}'"),
                }
            }
        }
        Ok(m)
    } else {
        let hex = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
        let m = u32::from_str_radix(hex, 16)
            .with_context(|| format!("invalid hex mask '{s}' in --only"))?;
        ensure!(m < (1 << 16), "--only mask 0x{m:x} exceeds 16 bits");
        Ok(m)
    }
}

fn parse_giant_mask(val: &str) -> Result<u32> {
    let s = val.trim();
    ensure!(!s.is_empty(), "empty --giant-mask");
    if s.starts_with("0x") || s.starts_with("0X") {
        let m = u32::from_str_radix(&s[2..], 16)
            .with_context(|| format!("invalid hex --giant-mask '{s}'"))?;
        ensure!(m != 0 && m < (1 << 16), "invalid --giant-mask 0x{m:x}");
        Ok(m)
    } else if s.contains(',') {
        let mut m = 0u32;
        for tok in s.split(',') {
            let e: u32 = tok.trim().parse().with_context(|| format!("invalid exponent '{tok}' in --giant-mask"))?;
            ensure!(e >= 1 && e <= 15, "exponent {e} out of 1..=15 in --giant-mask");
            m |= 1u32 << e;
        }
        ensure!(m != 0, "empty --giant-mask");
        Ok(m)
    } else {
        let m = u32::from_str_radix(s, 16)
            .or_else(|_| s.parse::<u32>())
            .with_context(|| format!("invalid --giant-mask '{s}'"))?;
        ensure!(m != 0 && m < (1 << 16), "invalid --giant-mask 0x{m:x}");
        Ok(m)
    }
}

fn parse_rungs_range(val: &str) -> Result<(u32, u32)> {
    let s = val.trim();
    if let Some((a, b)) = s.split_once("..=") {
        let lo: u32 = a.parse().with_context(|| format!("invalid rung start '{a}'"))?;
        let hi: u32 = b.parse().with_context(|| format!("invalid rung end '{b}'"))?;
        ensure!(lo >= 224 && hi <= 255 && lo <= hi, "rung range {lo}..={hi} must be within 224..=255");
        return Ok((lo, hi));
    }
    if let Some((a, b)) = s.split_once("..") {
        let lo: u32 = a.parse().with_context(|| format!("invalid rung start '{a}'"))?;
        let hi: u32 = b.parse().with_context(|| format!("invalid rung end '{b}'"))?;
        ensure!(lo >= 224 && hi <= 255 && lo <= hi, "rung range {lo}..{hi} must be within 224..=255");
        return Ok((lo, hi));
    }
    let single: u32 = s.parse().with_context(|| format!("invalid rung '{s}'"))?;
    ensure!(single >= 224 && single <= 255, "rung {single} must be within 224..=255");
    Ok((single, single))
}

fn parse_cli() -> Result<Option<CliConfig>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for a in &args {
        if a == "--help" || a == "-h" {
            print_help();
            return Ok(None);
        }
    }

    let mut cfg = CliConfig {
        mode: SolveMode::Mode32k,
        g_exp: None,
        k: None,
        giant_mask: None,
        carry_id: "both".to_string(),
        target_exp: None,
        excursion_depth: None,
        h_cap: None,
        arr_cap: None,
        only: None,
        anon_dir: None,
        anon_none: false,
        out_dir: PathBuf::from(DEFAULT_OUT_DIR),
        seed_boards: Vec::new(),
        v_mode: VMode::Both,
        rungs: (224, 255),
        v8out_test: None,
        arr_out: None,
        dump_all: false,
        zip_test: false,
        dup_exp: None,
        dry_run: false,
    };

    let mut i = 0usize;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_val = |idx: usize| -> Result<&str> {
            args.get(idx + 1)
                .map(|s| s.as_str())
                .with_context(|| format!("missing value for {flag}"))
        };
        match flag {
            "--mode" => {
                let v = next_val(i)?;
                cfg.mode = match v {
                    "32k" => SolveMode::Mode32k,
                    "carry" => SolveMode::Carry,
                    "k9" => SolveMode::K9,
                    "test-rung" => SolveMode::TestRung,
                    _ => bail!("unknown --mode '{v}' (expected 32k|carry|k9|test-rung)"),
                };
                i += 2;
            }
            "--g" => {
                let g: usize = next_val(i)?.parse().context("invalid --g")?;
                ensure!(g >= 3 && g <= 11, "--g {g} out of range 3..=11");
                cfg.g_exp = Some(g);
                i += 2;
            }
            "--k" => {
                let k: usize = next_val(i)?.parse().context("invalid --k")?;
                ensure!(k >= 1 && k <= 14, "--k {k} out of range 1..=14");
                cfg.k = Some(k);
                i += 2;
            }
            "--giant-mask" => {
                cfg.giant_mask = Some(parse_giant_mask(next_val(i)?)?);
                i += 2;
            }
            "--carry-id" => {
                let v = next_val(i)?;
                ensure!(
                    matches!(v, "16384" | "24576" | "both"),
                    "invalid --carry-id '{v}' (expected 16384|24576|both)"
                );
                cfg.carry_id = v.to_string();
                i += 2;
            }
            "--target-exp" => {
                let te: u32 = next_val(i)?.parse().context("invalid --target-exp")?;
                ensure!(te >= 3 && te <= 16, "--target-exp {te} out of range 3..=16");
                cfg.target_exp = Some(te);
                i += 2;
            }
            "--excursion-depth" => {
                let d: u32 = next_val(i)?.parse().context("invalid --excursion-depth")?;
                ensure!(d <= 8, "--excursion-depth {d} > 8");
                cfg.excursion_depth = Some(d);
                i += 2;
            }
            "--h-cap" => {
                let h: usize = next_val(i)?.parse().context("invalid --h-cap")?;
                ensure!(h >= 1, "--h-cap must be >= 1");
                cfg.h_cap = Some(h);
                i += 2;
            }
            "--arr-cap" => {
                let a: usize = next_val(i)?.parse().context("invalid --arr-cap")?;
                ensure!(a >= 1, "--arr-cap must be >= 1");
                cfg.arr_cap = Some(a);
                i += 2;
            }
            "--only" => {
                let v = next_val(i)?;
                let mut masks = Vec::new();
                for tok in v.split(',') {
                    masks.push(parse_only_token(tok)?);
                }
                ensure!(!masks.is_empty(), "empty --only");
                cfg.only = Some(masks);
                i += 2;
            }
            "--anon-dir" => {
                let v = next_val(i)?;
                if v.eq_ignore_ascii_case("none") {
                    cfg.anon_none = true;
                    cfg.anon_dir = None;
                } else {
                    let p = PathBuf::from(v);
                    ensure!(p.is_dir(), "--anon-dir does not exist: {}", p.display());
                    cfg.anon_none = false;
                    cfg.anon_dir = Some(p);
                }
                i += 2;
            }
            "--out-dir" => {
                let p = PathBuf::from(next_val(i)?);
                cfg.out_dir = p;
                i += 2;
            }
            "--seed-boards" => {
                let v = next_val(i)?;
                for tok in v.split(',') {
                    let t = tok.trim();
                    if !t.is_empty() {
                        let p = PathBuf::from(t);
                        ensure!(p.is_file(), "--seed-boards file not found: {}", p.display());
                        cfg.seed_boards.push(p);
                    }
                }
                i += 2;
            }
            "--v-mode" => {
                let v = next_val(i)?;
                cfg.v_mode = match v {
                    "both" => VMode::Both,
                    "plus" => VMode::Plus,
                    "minus" => VMode::Minus,
                    "pml" => VMode::Pml,
                    _ => bail!("unknown --v-mode '{v}' (expected both|plus|minus|pml)"),
                };
                i += 2;
            }
            "--rungs" => {
                cfg.rungs = parse_rungs_range(next_val(i)?)?;
                i += 2;
            }
            "--v8out-test" => {
                cfg.v8out_test = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            "--arr-out" => {
                cfg.arr_out = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            "--dump-all" => {
                cfg.dump_all = true;
                i += 1;
            }
            "--zip-test" => {
                cfg.zip_test = true;
                i += 1;
            }
            "--dup-exp" => {
                let de: u8 = next_val(i)?.parse().context("invalid --dup-exp")?;
                ensure!(de >= 3 && de <= 15, "--dup-exp {de} out of range 3..=15");
                cfg.dup_exp = Some(de);
                i += 2;
            }
            "--dry-run" => {
                cfg.dry_run = true;
                i += 1;
            }
            other => {
                bail!("unknown argument or unexpected positional parameter: '{other}'");
            }
        }
    }

    if !cfg.anon_none && cfg.anon_dir.is_none() {
        let p = PathBuf::from(DEFAULT_ANON_DIR);
        if p.is_dir() {
            cfg.anon_dir = Some(p);
        }
    }
    Ok(Some(cfg))
}

// ---------------------------------------------------------------------------
// Real-Slide Line Tables (supports target_exp == 16 without 4-bit saturation)
// ---------------------------------------------------------------------------

fn build_real_slide_tables(target_exp: u32) -> (Vec<u32>, Vec<u32>) {
    let flip = |r: usize| -> usize {
        ((r & 0xF) << 12) | ((r & 0xF0) << 4) | ((r & 0xF00) >> 4) | ((r & 0xF000) >> 12)
    };
    let slide = |rev: bool| -> Vec<u32> {
        (0..65536usize)
            .map(|r0| {
                let r = if rev { flip(r0) } else { r0 };
                let mut t = [0u32; 4];
                let mut m = 0usize;
                let mut win = false;
                let mut merged = true;
                for i in 0..4 {
                    let v = ((r >> (4 * i)) & 15) as u32;
                    if v == 0 {
                        continue;
                    }
                    if !merged && t[m - 1] == v {
                        if target_exp == 16 {
                            if v == 15 {
                                t[m - 1] = 15;
                                win = true;
                            } else {
                                t[m - 1] = v + 1;
                            }
                            merged = true;
                        } else if v != 15 {
                            t[m - 1] = v + 1;
                            if v + 1 == target_exp {
                                win = true;
                            }
                            merged = true;
                        } else {
                            t[m] = v;
                            m += 1;
                            merged = false;
                        }
                    } else {
                        t[m] = v;
                        m += 1;
                        merged = false;
                    }
                }
                let mut o = 0usize;
                for i in 0..4 {
                    o |= (t[i] as usize) << (4 * i);
                }
                let out_row = if rev { flip(o) } else { o };
                (out_row as u32) | if win { 1 << 16 } else { 0 }
            })
            .collect()
    };
    (slide(false), slide(true))
}

#[inline]
fn mv_real_host(b: u64, dir: usize, rl: &[u32], rr: &[u32]) -> (u64, bool) {
    let t = if dir >= 2 { g2048::board::transpose(b) } else { b };
    let tab = if (dir & 1) != 0 { rr } else { rl };
    let mut o = 0u64;
    let mut w = 0u32;
    for r in 0..4 {
        let e = tab[((t >> (16 * r)) & 0xFFFF) as usize];
        o |= ((e & 0xFFFF) as u64) << (16 * r);
        w |= e;
    }
    let out = if dir >= 2 { g2048::board::transpose(o) } else { o };
    (out, (w >> 16) != 0)
}

#[inline]
fn giant_stats_host(b: u64, g_exp: usize) -> (u64, u32, u32, usize) {
    let mut a = 0u64;
    let mut gs = 0u32;
    let mut seen = 0u32;
    let mut dup = 0u32;
    let mut k = 0usize;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as usize;
        if e >= g_exp {
            a |= (e as u64) << (4 * i);
            gs += 1u32 << e;
            let bit = 1u32 << e;
            if (seen & bit) != 0 {
                dup |= bit;
            }
            seen |= bit;
            k += 1;
        }
    }
    (a, gs, dup, k)
}

#[inline]
fn arr_mask16_host(a: u64) -> u32 {
    let nz = (a | (a >> 1) | (a >> 2) | (a >> 3)) & LOW;
    unsafe { _pext_u64(nz, LOW) as u32 }
}

// ---------------------------------------------------------------------------
// Solve Schedule & Tiered Budgets
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct SolveUnit {
    kind: u32,
    id: u32,
    tag: String,
    file_name: String,
    g_exp: usize,
    k: usize,
    tile_exps: Vec<u8>,
    g_sum: u32,
    dup_mask: u32,
    target_exp: u32,
    h_cap: usize,
    arr_cap: usize,
    excursion_depth: u32,
    only: Option<Vec<u32>>,
    next_idx: Option<usize>,
    h_shift: usize,
    next_g_sum: u32,
    next_dup_mask: u32,
    save_av_h_max: Option<usize>,
    emit_records: bool,
}

fn tier_budget_32k(k: usize, m: u32, is_zip: bool) -> (usize, usize, u32) {
    let scale: usize = std::env::var("G2048_ARR_SCALE")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let (h, a, d): (usize, usize, u32) = if is_zip {
        let late = m >= 248;
        match k {
            2 => (20, if late { 24 } else { 12 }, 1),
            3 => (28, if late { 32 } else { 16 }, 1),
            4 => (36, if late { 48 } else { 24 }, 2),
            5 => (48, if late { 96 } else { 48 }, 2),
            6 => (56, if late { 384 } else { 96 }, 2),
            7 => (68, if late { 1280 } else { 192 }, 3),
            8 => (76, if late { 2500 } else { 384 }, 3),
            _ => (76, if late { 1536 } else { 512 }, 3),
        }
    } else {
        match k {
            3 => (68, 6, 2),
            4 => {
                if m == 240 {
                    (74, 12, 2)
                } else {
                    (70, 8, 2)
                }
            }
            5 => {
                if m == 248 {
                    (92, 384, 2)
                } else {
                    (74, 24, 2)
                }
            }
            6 => {
                if m == 252 {
                    (108, 640, 3)
                } else if matches!(m, 249 | 250) {
                    (100, 512, 3)
                } else {
                    (80, 96, 3)
                }
            }
            7 => {
                if m == 254 {
                    (116, 2048, 3)
                } else if m == 253 {
                    (116, 1600, 3)
                } else if m == 251 {
                    (108, 1024, 3)
                } else {
                    (90, 256, 3)
                }
            }
            8 => (128, 5000, 3),
            _ => (112, 1000, 3),
        }
    };
    let eff_scale = if !is_zip && k >= 5 { scale } else { 1 };
    (h, a.saturating_mul(eff_scale).min(24000), d)
}

fn exps_from_mask(mask: u32) -> Vec<u8> {
    let mut v = Vec::new();
    for e in (1..16u8).rev() {
        if ((mask >> e) & 1) != 0 {
            v.push(e);
        }
    }
    v
}

fn build_schedule(cfg: &CliConfig) -> Result<Vec<SolveUnit>> {
    let mut units = Vec::new();
    match cfg.mode {
        SolveMode::Mode32k => {
            let g_exp = cfg.g_exp.unwrap_or(7);
            ensure!(g_exp == 7, "--mode 32k requires --g 7");
            let target_exp = cfg.target_exp.unwrap_or(15);
            let (m_lo, m_hi) = cfg.rungs;
            let mut unit_idx_by_key: HashMap<(u32, u32), usize> = HashMap::new();

            for m in (m_lo..=m_hi).rev() {
                let base_k = (m & 0xFF).count_ones() as usize;
                let (base_def_h, _, _) = tier_budget_32k(base_k, m, false);
                let base_h_cap = cfg.h_cap.unwrap_or(base_def_h).min((16 - base_k) * 32);
                let zip_entry_cap = base_h_cap.saturating_sub(64) + 12;
                if (m & 1) == 1 {
                    let steps = (!(m as u32) & 0x1FF).trailing_zeros();
                    let e_star = 7 + steps;
                    for e in (7..e_star).rev() {
                        let zid = zipper_id(m, e);
                        let mut exps = Vec::new();
                        exps.push(e as u8);
                        exps.push(e as u8);
                        for bit_e in ((e + 1)..15).rev() {
                            if ((m >> (bit_e - 7)) & 1) != 0 {
                                exps.push(bit_e as u8);
                            }
                        }
                        exps.sort_by(|a, b| b.cmp(a));
                        let k = exps.len();
                        let (def_h, def_a, def_d) = tier_budget_32k(k, m, true);
                        let h_cap = cfg
                            .h_cap
                            .unwrap_or(def_h.min(zip_entry_cap))
                            .min((16 - k) * 32);
                        let arr_cap = cfg.arr_cap.unwrap_or(def_a);
                        let d_exc = cfg.excursion_depth.unwrap_or(def_d);
                        let g_sum = exps.iter().map(|&x| 1u32 << x).sum();
                        let (next_idx, next_g_sum, next_dup_mask) = if e + 1 == 15 {
                            (None, 0, 0)
                        } else if e + 1 == e_star {
                            let ni = unit_idx_by_key.get(&(0, m + 1)).copied();
                            (ni, (m + 1) * 128, 0)
                        } else {
                            let nid = zipper_id(m, e + 1);
                            let ni = unit_idx_by_key.get(&(1, nid)).copied();
                            (ni, (m + 1) * 128, 1u32 << (e + 1))
                        };
                        let idx = units.len();
                        unit_idx_by_key.insert((1, zid), idx);
                        units.push(SolveUnit {
                            kind: 1,
                            id: zid,
                            tag: format!("zip_{m}_{e}"),
                            file_name: format!("zip_{m}_{e}.bin"),
                            g_exp,
                            k,
                            tile_exps: exps,
                            g_sum,
                            dup_mask: 1u32 << e,
                            target_exp,
                            h_cap,
                            arr_cap,
                            excursion_depth: d_exc,
                            only: cfg.only.clone(),
                            next_idx,
                            h_shift: 0,
                            next_g_sum,
                            next_dup_mask,
                            save_av_h_max: None,
                            emit_records: true,
                        });
                    }
                }
                let mut exps = Vec::new();
                for bit_e in (7..15).rev() {
                    if ((m >> (bit_e - 7)) & 1) != 0 {
                        exps.push(bit_e as u8);
                    }
                }
                let k = exps.len();
                let (def_h, def_a, def_d) = tier_budget_32k(k, m, false);
                let h_cap = cfg.h_cap.unwrap_or(def_h).min((16 - k) * 32);
                let arr_cap = cfg.arr_cap.unwrap_or(def_a);
                let d_exc = cfg.excursion_depth.unwrap_or(def_d);
                let g_sum = m * 128;
                let (next_idx, next_g_sum, next_dup_mask) = if (m & 1) == 1 {
                    let zid = zipper_id(m, 7);
                    (unit_idx_by_key.get(&(1, zid)).copied(), (m + 1) * 128, 1u32 << 7)
                } else {
                    (unit_idx_by_key.get(&(0, m + 1)).copied(), (m + 1) * 128, 0)
                };
                let idx = units.len();
                unit_idx_by_key.insert((0, m), idx);
                units.push(SolveUnit {
                    kind: 0,
                    id: m,
                    tag: format!("rung_{m}"),
                    file_name: format!("rung_{m}.bin"),
                    g_exp,
                    k,
                    tile_exps: exps,
                    g_sum,
                    dup_mask: 0,
                    target_exp,
                    h_cap,
                    arr_cap,
                    excursion_depth: d_exc,
                    only: cfg.only.clone(),
                    next_idx,
                    h_shift: 64,
                    next_g_sum,
                    next_dup_mask,
                    save_av_h_max: None,
                    emit_records: true,
                });
            }

            // Compute exact save_av_h_max for each unit that has a predecessor consumer
            for i in 0..units.len() {
                if let Some(ni) = units[i].next_idx {
                    if units[i].h_cap >= units[i].h_shift {
                        let needed = (units[i].h_cap - units[i].h_shift).min(units[ni].h_cap);
                        let cur = units[ni].save_av_h_max.unwrap_or(0);
                        units[ni].save_av_h_max = Some(cur.max(needed));
                    }
                }
            }
        }
        SolveMode::Carry => {
            let g_exp = cfg.g_exp.unwrap_or(6);
            ensure!(g_exp == 6, "--mode carry uses --g 6");
            let specs: Vec<(u32, u32, u32)> = if let Some(gm) = cfg.giant_mask {
                let te = cfg.target_exp.unwrap_or(if (gm & (1 << 14)) != 0 { 13 } else { 14 });
                let cid = if (gm & (1 << 14)) != 0 { 24576 } else { 16384 };
                vec![(cid, gm, te)]
            } else {
                match cfg.carry_id.as_str() {
                    "16384" => vec![(16384, 0x3FC0, cfg.target_exp.unwrap_or(14))],
                    "24576" => vec![(24576, 0x5FC0, cfg.target_exp.unwrap_or(13))],
                    _ => vec![
                        (16384, 0x3FC0, cfg.target_exp.unwrap_or(14)),
                        (24576, 0x5FC0, cfg.target_exp.unwrap_or(13)),
                    ],
                }
            };
            let h_shift_carry = 1usize << (g_exp - 1); // 32 for G=6 (64 = 2*32)
            for (cid, gm, te) in specs {
                let exps = exps_from_mask(gm);
                let k = cfg.k.unwrap_or(exps.len());
                ensure!(k == exps.len(), "--k {k} != popcount(giant_mask)={}", exps.len());
                let h_cap = cfg.h_cap.unwrap_or((16 - k) * (1 << (g_exp - 2)));
                let arr_cap = cfg.arr_cap.unwrap_or(20_000);
                let d_exc = cfg.excursion_depth.unwrap_or(3);
                let g_sum: u32 = exps.iter().map(|&e| 1u32 << e).sum();
                let next_gs_all = g_sum + (1u32 << g_exp);

                // Prepend internal zipper bridge chain (dup-6 -> dup-7 -> ... -> dup-(te-1) -> win te)
                // whenever h_cap >= h_shift_carry so making 64 prices exact cascade win probability!
                let mut prev_zip_idx: Option<usize> = None;
                if h_cap >= h_shift_carry && te > g_exp as u32 {
                    let h_entry_max = h_cap - h_shift_carry;
                    for e in ((g_exp as u32)..te).rev() {
                        let mut z_exps: Vec<u8> = exps
                            .iter()
                            .copied()
                            .filter(|&x| x as u32 > e)
                            .collect();
                        z_exps.push(e as u8);
                        z_exps.push(e as u8);
                        z_exps.sort_by(|a, b| b.cmp(a));
                        let zk = z_exps.len();
                        let z_hcap = match zk {
                            2 => 16,
                            3 => 20,
                            4 => 28,
                            5 => 36,
                            6 => 44,
                            7 => 52,
                            8 => 60,
                            _ => 68,
                        }
                        .min(h_entry_max.max(16))
                        .min((16 - zk) * (1 << (g_exp - 2)));
                        let z_ac = match zk {
                            2 => 24,
                            3 => 32,
                            4 => 48,
                            5 => 96,
                            6 => 256,
                            7 => 512,
                            8 => 1024,
                            _ => 2048,
                        }
                        .min(arr_cap);
                        let z_d = if zk <= 4 { 1 } else if zk <= 6 { 2 } else { 3 };
                        let next_idx = prev_zip_idx;
                        let (ngs, ndm) = if next_idx.is_some() {
                            (next_gs_all, 1u32 << (e + 1))
                        } else {
                            (0, 0)
                        };
                        let z_idx = units.len();
                        units.push(SolveUnit {
                            kind: 1,
                            id: zipper_id(cid & 0xFFFF, e),
                            tag: format!("zip_c{cid}_{e}"),
                            file_name: format!("zip_c{cid}_{e}.bin"),
                            g_exp,
                            k: zk,
                            tile_exps: z_exps,
                            g_sum: next_gs_all,
                            dup_mask: 1u32 << e,
                            target_exp: te,
                            h_cap: z_hcap,
                            arr_cap: z_ac,
                            excursion_depth: z_d,
                            only: cfg.only.clone(),
                            next_idx,
                            h_shift: 0,
                            next_g_sum: ngs,
                            next_dup_mask: ndm,
                            save_av_h_max: None,
                            emit_records: false,
                        });
                        prev_zip_idx = Some(z_idx);
                    }
                }

                let (n_idx, n_gs, n_dm, h_sh) = if let Some(zi) = prev_zip_idx {
                    (Some(zi), next_gs_all, 1u32 << g_exp, h_shift_carry)
                } else {
                    (None, 0, 0, 0)
                };
                units.push(SolveUnit {
                    kind: 2,
                    id: cid,
                    tag: format!("carry_{cid}"),
                    file_name: format!("carry_{cid}.bin"),
                    g_exp,
                    k,
                    tile_exps: exps,
                    g_sum,
                    dup_mask: 0,
                    target_exp: te,
                    h_cap,
                    arr_cap,
                    excursion_depth: d_exc,
                    only: cfg.only.clone(),
                    next_idx: n_idx,
                    h_shift: h_sh,
                    next_g_sum: n_gs,
                    next_dup_mask: n_dm,
                    save_av_h_max: None,
                    emit_records: true,
                });
            }
            for i in 0..units.len() {
                if let Some(ni) = units[i].next_idx {
                    if units[i].h_cap >= units[i].h_shift {
                        let needed = (units[i].h_cap - units[i].h_shift).min(units[ni].h_cap);
                        let cur = units[ni].save_av_h_max.unwrap_or(0);
                        units[ni].save_av_h_max = Some(cur.max(needed));
                    }
                }
            }
        }
        SolveMode::K9 => {
            let g_exp = cfg.g_exp.unwrap_or(7);
            let gm = cfg.giant_mask.unwrap_or(0xFF80);
            let exps = exps_from_mask(gm);
            let k = cfg.k.unwrap_or(exps.len());
            ensure!(k == exps.len(), "--k {k} != popcount(giant_mask)={}", exps.len());
            let te = cfg.target_exp.unwrap_or(16);
            let h_cap = cfg.h_cap.unwrap_or((16 - k) * (1 << (g_exp - 2)));
            let arr_cap = cfg.arr_cap.unwrap_or(16_000);
            let d_exc = cfg.excursion_depth.unwrap_or(3);
            let g_sum: u32 = exps.iter().map(|&e| 1u32 << e).sum();
            let h_shift_k9 = 1usize << (g_exp - 1); // 64 for G=7
            let next_gs_all = g_sum + (1u32 << g_exp);

            // Prepend internal zipper bridge chain (dup-7 -> dup-8 -> ... -> dup-15 -> win 16)
            // so 65408 -> 65536 prices exact Hamiltonian cascade merges!
            let mut prev_zip_idx: Option<usize> = None;
            if h_cap >= h_shift_k9 && te > g_exp as u32 {
                let h_entry_max = h_cap - h_shift_k9;
                for e in ((g_exp as u32)..te).rev() {
                    let mut z_exps: Vec<u8> = exps
                        .iter()
                        .copied()
                        .filter(|&x| x as u32 > e)
                        .collect();
                    z_exps.push(e as u8);
                    z_exps.push(e as u8);
                    z_exps.sort_by(|a, b| b.cmp(a));
                    let zk = z_exps.len();
                    let z_hcap = match zk {
                        2 => 16,
                        3 => 20,
                        4 => 24,
                        5 => 28,
                        6 => 36,
                        7 => 44,
                        8 => 52,
                        9 => 60,
                        _ => 68,
                    }
                    .min(h_entry_max.max(16))
                    .min((16 - zk) * (1 << (g_exp - 2)));
                    let z_ac = match zk {
                        2 => 32,
                        3 => 64,
                        4 => 96,
                        5 => 128,
                        6 => 160,
                        7 => 256,
                        8 => 512,
                        9 => 1024,
                        _ => 2048,
                    }
                    .min(arr_cap);
                    let z_d = if zk <= 4 { 1 } else if zk <= 6 { 2 } else { 3 };
                    let next_idx = prev_zip_idx;
                    let (ngs, ndm) = if next_idx.is_some() {
                        (next_gs_all, 1u32 << (e + 1))
                    } else {
                        (0, 0)
                    };
                    let z_idx = units.len();
                    units.push(SolveUnit {
                        kind: 1,
                        id: zipper_id(65408 & 0xFFFF, e),
                        tag: format!("zip_k9_{e}"),
                        file_name: format!("zip_k9_{e}.bin"),
                        g_exp,
                        k: zk,
                        tile_exps: z_exps,
                        g_sum: next_gs_all,
                        dup_mask: 1u32 << e,
                        target_exp: te,
                        h_cap: z_hcap,
                        arr_cap: z_ac,
                        excursion_depth: z_d,
                        only: cfg.only.clone(),
                        next_idx,
                        h_shift: 0,
                        next_g_sum: ngs,
                        next_dup_mask: ndm,
                        save_av_h_max: None,
                        emit_records: false,
                    });
                    prev_zip_idx = Some(z_idx);
                }
            }

            let (n_idx, n_gs, n_dm, h_sh) = if let Some(zi) = prev_zip_idx {
                (Some(zi), next_gs_all, 1u32 << g_exp, h_shift_k9)
            } else {
                (None, 0, 0, 0)
            };
            units.push(SolveUnit {
                kind: 3,
                id: 65408,
                tag: "k9_65408".to_string(),
                file_name: "k9_65408.bin".to_string(),
                g_exp,
                k,
                tile_exps: exps,
                g_sum,
                dup_mask: 0,
                target_exp: te,
                h_cap,
                arr_cap,
                excursion_depth: d_exc,
                only: cfg.only.clone(),
                next_idx: n_idx,
                h_shift: h_sh,
                next_g_sum: n_gs,
                next_dup_mask: n_dm,
                save_av_h_max: None,
                emit_records: true,
            });
            for i in 0..units.len() {
                if let Some(ni) = units[i].next_idx {
                    if units[i].h_cap >= units[i].h_shift {
                        let needed = (units[i].h_cap - units[i].h_shift).min(units[ni].h_cap);
                        let cur = units[ni].save_av_h_max.unwrap_or(0);
                        units[ni].save_av_h_max = Some(cur.max(needed));
                    }
                }
            }
        }
        SolveMode::TestRung => {
            if cfg.zip_test {
                let g_exp = 7;
                let te = cfg.target_exp.unwrap_or(15);
                let h_cap_z = cfg.h_cap.unwrap_or(4);
                let h_cap_m = (h_cap_z + 64).min(256);
                let arr_cap = cfg.arr_cap.unwrap_or(2);
                let d_exc = cfg.excursion_depth.unwrap_or(1);
                let mut prev_zip_idx: Option<usize> = None;
                for e in (7..15u32).rev() {
                    let mut exps = vec![e as u8, e as u8];
                    for bit_e in ((e + 1)..15).rev() {
                        exps.push(bit_e as u8);
                    }
                    exps.sort_by(|a, b| b.cmp(a));
                    let k = exps.len();
                    let next_idx = prev_zip_idx;
                    let (next_gs, next_dm) = if next_idx.is_some() {
                        (256 * 128, 1u32 << (e + 1))
                    } else {
                        (0, 0)
                    };
                    let idx = units.len();
                    units.push(SolveUnit {
                        kind: 1,
                        id: zipper_id(255, e),
                        tag: format!("zip_255_{e}"),
                        file_name: format!("zip_255_{e}.bin"),
                        g_exp,
                        k,
                        tile_exps: exps,
                        g_sum: 256 * 128,
                        dup_mask: 1u32 << e,
                        target_exp: te,
                        h_cap: h_cap_z,
                        arr_cap,
                        excursion_depth: d_exc,
                        only: cfg.only.clone(),
                        next_idx,
                        h_shift: 0,
                        next_g_sum: next_gs,
                        next_dup_mask: next_dm,
                        save_av_h_max: Some(h_cap_z),
                        emit_records: true,
                    });
                    prev_zip_idx = Some(idx);
                }
                let m_exps = vec![14, 13, 12, 11, 10, 9, 8, 7];
                units.push(SolveUnit {
                    kind: 0,
                    id: 255,
                    tag: "rung_255".to_string(),
                    file_name: "rung_255.bin".to_string(),
                    g_exp,
                    k: 8,
                    tile_exps: m_exps,
                    g_sum: 255 * 128,
                    dup_mask: 0,
                    target_exp: te,
                    h_cap: h_cap_m,
                    arr_cap,
                    excursion_depth: d_exc,
                    only: cfg.only.clone(),
                    next_idx: prev_zip_idx,
                    h_shift: 64,
                    next_g_sum: 256 * 128,
                    next_dup_mask: 1 << 7,
                    save_av_h_max: None,
                    emit_records: true,
                });
            } else {
                let g_exp = cfg.g_exp.unwrap_or(7);
                let gm = cfg.giant_mask.unwrap_or(0xFF80);
                let mut exps = exps_from_mask(gm);
                let dup_mask = if let Some(de) = cfg.dup_exp {
                    ensure!(de as usize >= g_exp, "--dup-exp {de} < g_exp {g_exp}");
                    ensure!(((gm >> de) & 1) != 0, "--dup-exp {de} bit must be set in --giant-mask 0x{gm:x}");
                    exps.push(de);
                    exps.sort_by(|a, b| b.cmp(a));
                    1u32 << de
                } else {
                    0u32
                };
                let k = cfg.k.unwrap_or(exps.len());
                ensure!(k == exps.len(), "--k {k} != giant tile count {}", exps.len());
                let te = cfg.target_exp.unwrap_or(15);
                let h_cap = cfg.h_cap.unwrap_or(32).min((16 - k) * (1 << (g_exp - 2)));
                let arr_cap = cfg.arr_cap.unwrap_or(8);
                let d_exc = cfg.excursion_depth.unwrap_or(1);
                let g_sum = exps.iter().map(|&e| 1u32 << e).sum();
                units.push(SolveUnit {
                    kind: if dup_mask != 0 { 1 } else { 0 },
                    id: g_sum / (1u32 << g_exp),
                    tag: format!("test_{g_sum}"),
                    file_name: format!("test_{g_sum}.bin"),
                    g_exp,
                    k,
                    tile_exps: exps,
                    g_sum,
                    dup_mask,
                    target_exp: te,
                    h_cap,
                    arr_cap,
                    excursion_depth: d_exc,
                    only: cfg.only.clone(),
                    next_idx: None,
                    h_shift: 0,
                    next_g_sum: 0,
                    next_dup_mask: 0,
                    save_av_h_max: None,
                    emit_records: true,
                });
            }
        }
    }
    Ok(units)
}

// ---------------------------------------------------------------------------
// Seed Board Loading & Canonical Arrangement Generation
// ---------------------------------------------------------------------------

struct SeedPool {
    by_bucket: HashMap<(u32, u32), HashMap<u64, u32>>, // (g_sum, dup_mask) -> { canon_arr -> count }
    boards_by_bucket: HashMap<(u32, u32), Vec<u64>>,   // (g_sum, dup_mask) -> sample real canon_boards
    projected_m224: Vec<u64>,
}

fn load_seed_pools(paths: &[PathBuf], g_exp: usize) -> Result<SeedPool> {
    let mut by_bucket: HashMap<(u32, u32), HashMap<u64, u32>> = HashMap::new();
    let mut boards_by_bucket: HashMap<(u32, u32), Vec<u64>> = HashMap::new();
    let mut proj_set: HashSet<u64> = HashSet::new();
    let mut m224_proj: Vec<u64> = Vec::new();

    for p in paths {
        let raw = fs::read(p).with_context(|| format!("reading seed boards {}", p.display()))?;
        for chunk in raw.chunks_exact(8) {
            let b = u64::from_le_bytes(chunk.try_into().unwrap());
            if b == 0 {
                continue;
            }
            let (a, gs, dup, _k) = giant_stats_host(b, g_exp);
            if gs == 0 {
                continue;
            }
            if dup.count_ones() <= 1 {
                let ca = canon_arr(a);
                let e = by_bucket
                    .entry((gs, dup))
                    .or_default()
                    .entry(ca)
                    .or_insert(0);
                *e = e.saturating_add(1);
                boards_by_bucket.entry((gs, dup)).or_default().push(canon_board(b));
            }
            // Prefix projection onto m=224 (16384+8192+4096) for G=7
            if g_exp == 7 && gs >= 240 * 128 && proj_set.len() < 4096 {
                let mut m224_b = 0u64;
                let mut cnt14 = 0u32;
                let mut cnt13 = 0u32;
                let mut cnt12 = 0u32;
                for i in 0..16 {
                    let e = ((b >> (4 * i)) & 0xF) as u32;
                    if e == 14 {
                        cnt14 += 1;
                        m224_b |= (e as u64) << (4 * i);
                    } else if e == 13 {
                        cnt13 += 1;
                        m224_b |= (e as u64) << (4 * i);
                    } else if e == 12 {
                        cnt12 += 1;
                        m224_b |= (e as u64) << (4 * i);
                    } else if e > 0 && e < 7 {
                        m224_b |= (e as u64) << (4 * i);
                    }
                }
                if cnt14 == 1 && cnt13 == 1 && cnt12 == 1 {
                    let cb = canon_board(m224_b);
                    if proj_set.insert(cb) {
                        m224_proj.push(cb);
                    }
                }
            }
        }
    }
    for v in boards_by_bucket.values_mut() {
        v.par_sort_unstable();
        v.dedup();
    }
    Ok(SeedPool {
        by_bucket,
        boards_by_bucket,
        projected_m224: m224_proj,
    })
}

const CANON_ORDERS: [[usize; 16]; 19] = [
    [0, 4, 1, 5, 2, 6, 3, 7, 8, 9, 10, 11, 12, 13, 14, 15], // 0: 2x4 Col-Zigzag
    [0, 1, 4, 5, 2, 6, 3, 7, 8, 9, 10, 11, 12, 13, 14, 15], // 1: 2x3 Lock-4 Col-Pair
    [0, 4, 1, 5, 2, 6, 8, 9, 10, 3, 7, 11, 12, 13, 14, 15], // 2: 2x4 + Row-2 Spill
    [0, 1, 4, 5, 2, 6, 8, 9, 10, 3, 7, 11, 12, 13, 14, 15], // 3: 2x3 + Row-2 Spill
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], // 4: Row-A Straight
    [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 12, 13, 14, 15], // 5: Row-B Snake
    [0, 1, 5, 4, 2, 6, 3, 7, 8, 9, 10, 11, 12, 13, 14, 15], // 6: 2x2 Square
    [12, 8, 4, 5, 9, 11, 7, 3, 1, 0, 2, 6, 10, 13, 14, 15], // 7: Canal Phase 0 (Base)
    [12, 8, 9, 5, 4, 1, 3, 7, 11, 0, 2, 6, 10, 13, 14, 15], // 8: Canal Alt Chain
    [0, 1, 2, 3, 7, 6, 5, 4, 11, 10, 9, 8, 12, 13, 14, 15], // 9: Row-B Double-Snake (R2 R->L)
    [1, 3, 7, 5, 4, 8, 9, 11, 12, 0, 2, 6, 10, 13, 14, 15], // 10: Canal / Waveguide A
    [3, 1, 7, 5, 4, 11, 9, 8, 12, 0, 2, 6, 10, 13, 14, 15], // 11: Canal / Waveguide B
    [8, 4, 0, 5, 9, 11, 7, 3, 1, 12, 13, 14, 15, 2, 6, 10], // 12: Canal Phase 1 (Col0-Up working phase!)
    [12, 8, 4, 9, 13, 11, 7, 3, 5, 0, 1, 2, 6, 10, 14, 15], // 13: Canal Phase 2 (Col1-Down phase!)
    [12, 8, 4, 9, 13, 15, 11, 7, 5, 0, 1, 2, 3, 6, 10, 14], // 14: Canal Phase 3 (All-Down phase!)
    [0, 1, 2, 3, 4, 5, 9, 8, 6, 7, 10, 11, 12, 13, 14, 15], // 15: L-cavity XXXX/XX../.X.. (88.84% free9-256!)
    [0, 1, 2, 3, 7, 6, 10, 11, 5, 4, 9, 8, 12, 13, 14, 15], // 16: L-cavity XXXX/..XX/..X. (88.84% free9-256!)
    [0, 1, 2, 4, 5, 6, 9, 8, 3, 7, 10, 11, 12, 13, 14, 15], // 17: DPDF L-cavity XXX./XXX./.X.. (88.18% free9-256!)
    [0, 1, 2, 3, 5, 6, 7, 4, 8, 9, 10, 11, 12, 13, 14, 15], // 18: Shifted Row-A Comb (14 13 12 11 | . 10 9 8)
];

fn corner_score(a: u64) -> i32 {
    let mut best = i32::MIN;
    let mut mx = 0u32;
    for i in 0..16 {
        mx = mx.max(((a >> (4 * i)) & 0xF) as u32);
    }
    for s in 0..8 {
        let t = fsym(a, s);
        let c0 = (t & 0xF) as u32;
        let mut sc = if c0 == mx { 1000 } else { 0 };
        for i in 0..16 {
            let e = ((t >> (4 * i)) & 0xF) as i32;
            if e > 0 {
                let r = (i / 4) as i32;
                let c = (i % 4) as i32;
                sc += e * (12 - 2 * r - c);
            }
        }
        best = best.max(sc);
    }
    best
}

fn generate_arrangements(
    unit: &SolveUnit,
    seeds: &SeedPool,
    extra_seeds: &[(u64, u32)],
    rl: &[u32],
    rr: &[u32],
) -> Vec<(u64, u32)> {
    // Returns Vec<(canon_arr, priority_score)> sorted descending by priority
    let only_set: Option<HashSet<u32>> = unit.only.as_ref().map(|v| {
        let blk_sym = Blk::new(4, unit.g_exp, unit.k, None, true);
        v.iter().map(|&m| blk_sym.masks[blk_sym.lidx[m as usize] as usize]).collect()
    });
    let blk_sym = if only_set.is_some() {
        Some(Blk::new(4, unit.g_exp, unit.k, None, true))
    } else {
        None
    };

    let matches_only = |ca: u64| -> bool {
        match (&only_set, &blk_sym) {
            (Some(set), Some(bs)) => {
                let m16 = arr_mask16_host(ca) as usize;
                let idx = bs.lidx[m16];
                idx != u32::MAX && set.contains(&bs.masks[idx as usize])
            }
            _ => true,
        }
    };

    let mut seen: HashMap<u64, u32> = HashMap::new();

    // 0. Forward-projected predecessor seeds (connects rung -> zipper -> zipper cleanly!)
    for &(ca, prio) in extra_seeds {
        if matches_only(ca) {
            let e = seen.entry(ca).or_insert(0);
            *e = (*e).max(prio);
        }
    }

    // 1. Real-board exact seeds (highest priority)
    if let Some(map) = seeds.by_bucket.get(&(unit.g_sum, unit.dup_mask)) {
        for (&ca, &cnt) in map {
            if matches_only(ca) {
                let prio = 1_000_000u32.saturating_add(cnt);
                let e = seen.entry(ca).or_insert(0);
                *e = (*e).max(prio);
            }
        }
    }

    // 2. Deterministic prefix projection from all seed buckets onto this unit's exponent set
    if unit.dup_mask == 0 && seen.len() < unit.arr_cap {
        let mut target_mask = 0u32;
        for &e in &unit.tile_exps {
            target_mask |= 1u32 << e;
        }
        let mut bucket_keys: Vec<(u32, u32)> = seeds
            .by_bucket
            .keys()
            .copied()
            .filter(|&(gs, dup)| dup == 0 && gs > unit.g_sum)
            .collect();
        bucket_keys.sort_unstable();
        for key in bucket_keys {
            let map = &seeds.by_bucket[&key];
            let mut items: Vec<(u64, u32)> = map.iter().map(|(&ca, &cnt)| (ca, cnt)).collect();
            items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            for (ca, cnt) in items.into_iter().take(64) {
                let mut proj = 0u64;
                let mut cnt_ok = 0usize;
                for i in 0..16 {
                    let e = ((ca >> (4 * i)) & 0xF) as u32;
                    if e >= unit.g_exp as u32 && ((target_mask >> e) & 1) != 0 {
                        proj |= (e as u64) << (4 * i);
                        cnt_ok += 1;
                    }
                }
                if cnt_ok == unit.k {
                    let p_ca = canon_arr(proj);
                    if matches_only(p_ca) {
                        let prio = 500_000u32.saturating_add(cnt.min(1000));
                        let e = seen.entry(p_ca).or_insert(0);
                        *e = (*e).max(prio);
                    }
                }
            }
        }
    }

    // 3. Explicit --only masks (place tile_exps onto mask cells)
    if let Some(ref only_masks) = unit.only {
        for &m16 in only_masks {
            let cells: Vec<usize> = (0..16).filter(|&i| ((m16 >> i) & 1) != 0).collect();
            if cells.len() == unit.k {
                let mut a = 0u64;
                for (&cell, &exp) in cells.iter().zip(&unit.tile_exps) {
                    a |= (exp as u64) << (4 * cell);
                }
                let ca = canon_arr(a);
                seen.entry(ca).or_insert(900_000);
            }
        }
    }

    // 4. Canonical topology seeds (gate Canal/Waveguide orders to K >= 7 so K=3..6 aren't polluted)
    for (ord_idx, ord) in CANON_ORDERS.iter().enumerate() {
        let is_canal = matches!(ord_idx, 7 | 8 | 10 | 11 | 12 | 13 | 14);
        if is_canal && unit.k < 7 {
            continue;
        }
        let mut a = 0u64;
        for j in 0..unit.k {
            a |= (unit.tile_exps[j] as u64) << (4 * ord[j]);
        }
        let ca = canon_arr(a);
        if matches_only(ca) {
            let prio = if unit.k == 9 && ord_idx == 12 {
                925_000u32
            } else if unit.k == 9 && ord_idx == 7 {
                924_000u32
            } else if unit.k == 9 && ord_idx == 13 {
                922_000u32
            } else if unit.k == 9 && ord_idx == 14 {
                920_000u32
            } else if unit.k == 9 && ord_idx == 8 {
                910_000u32
            } else if unit.k == 9 && ord_idx == 9 {
                905_000u32
            } else if unit.k == 9 && ord_idx == 5 {
                900_000u32
            } else if matches!(ord_idx, 15 | 16 | 17 | 18) {
                760_000u32 - ((ord_idx - 15) as u32) * 1000
            } else {
                700_000u32 - (ord_idx as u32) * 1000
            };
            let e = seen.entry(ca).or_insert(0);
            *e = (*e).max(prio);
        }
    }

    // 5. Bounded D-excursion BFS (keeps top frontier per depth so depth>=2 excursions actually run!)
    let mut frontier: Vec<u64> = {
        let mut v: Vec<(u32, u64)> = seen.iter().map(|(&a, &p)| (p, a)).collect();
        v.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
        v.into_iter().take(unit.arr_cap.min(2048).max(32)).map(|x| x.1).collect()
    };

    let soft_seen_cap = unit.arr_cap.saturating_mul(4).max(256);
    for depth in 0..unit.excursion_depth {
        if seen.len() >= soft_seen_cap || frontier.is_empty() {
            break;
        }
        let base_prio = 400_000u32.saturating_sub(depth * 50_000);
        let found: Vec<u64> = frontier
            .par_iter()
            .flat_map_iter(|&a0| {
                let mut local = HashSet::new();
                let free: Vec<usize> = (0..16).filter(|&i| ((a0 >> (4 * i)) & 0xF) == 0).collect();
                let nf = free.len();
                let n_samples = if nf <= 6 { 3usize.pow(nf as u32) } else { 729usize };
                for code in 0..n_samples {
                    let mut b = a0;
                    if nf <= 6 {
                        let mut q = code;
                        for &cell in &free {
                            b |= ((q % 3) as u64) << (4 * cell);
                            q /= 3;
                        }
                    } else {
                        let mut h = mix64(a0 ^ ((code as u64).wrapping_add(1) * 0x9E37_79B9_7F4A_7C15));
                        for (j, &cell) in free.iter().enumerate() {
                            let val = (h % 3) as u64;
                            h = mix64(h ^ (j as u64));
                            b |= val << (4 * cell);
                        }
                    }
                    for d in 0..4 {
                        let (b2, win) = mv_real_host(b, d, rl, rr);
                        if win || b2 == b {
                            continue;
                        }
                        let (a2, gs2, dm2, k2) = giant_stats_host(b2, unit.g_exp);
                        if gs2 == unit.g_sum && dm2 == unit.dup_mask && k2 == unit.k {
                            let ca2 = canon_arr(a2);
                            if ca2 != a0 {
                                local.insert(ca2);
                            }
                        }
                    }
                }
                local.into_iter()
            })
            .collect();

        let mut next_frontier_scored: Vec<(u32, u64)> = Vec::new();
        for ca in found {
            if !matches_only(ca) {
                continue;
            }
            if !seen.contains_key(&ca) {
                let prio = base_prio + (corner_score(ca).max(0) as u32).min(40_000);
                seen.insert(ca, prio);
                next_frontier_scored.push((prio, ca));
            }
        }
        next_frontier_scored.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
        next_frontier_scored.dedup_by_key(|x| x.1);
        frontier = next_frontier_scored
            .into_iter()
            .take(unit.arr_cap.min(4096).max(32))
            .map(|x| x.1)
            .collect();
    }

    let mut out: Vec<(u64, u32)> = seen.into_iter().collect();
    out.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    out.truncate(unit.arr_cap);
    out
}

/// Forward-project canonical arrangements from a predecessor unit into its `next_idx` zipper/rung
/// so 100% of natural cascade merges land inside the successor's arrangement set.
fn project_arrs_to_next(
    prev_unit: &SolveUnit,
    prev_arrs: &[(u64, u32)],
    next_unit: &SolveUnit,
    rl: &[u32],
    rr: &[u32],
) -> Vec<(u64, u32)> {
    let mut out: HashMap<u64, u32> = HashMap::new();
    let max_src = prev_arrs.len().min(2048);
    if prev_unit.dup_mask == 0 && next_unit.dup_mask != 0 {
        // Base unit -> first zipper (created a duplicate of g_exp in an empty cell adjacent to existing g_exp, or any empty cell)
        let dup_e = next_unit.dup_mask.trailing_zeros() as u64;
        for &(a0, p0) in &prev_arrs[..max_src] {
            let mut g_pos = None;
            for i in 0..16usize {
                if ((a0 >> (4 * i)) & 0xF) == dup_e {
                    g_pos = Some(i);
                    break;
                }
            }
            for cell in 0..16usize {
                if ((a0 >> (4 * cell)) & 0xF) != 0 {
                    continue;
                }
                let is_adj = if let Some(gp) = g_pos {
                    let dr = (gp / 4).abs_diff(cell / 4);
                    let dc = (gp % 4).abs_diff(cell % 4);
                    dr + dc == 1
                } else {
                    false
                };
                if !is_adj && prev_arrs.len() > 32 {
                    continue;
                }
                let ca2 = canon_arr(a0 | (dup_e << (4 * cell)));
                let prio = if is_adj {
                    if p0 >= 860_000 {
                        p0.saturating_sub(2_000)
                    } else {
                        850_000u32.saturating_add((p0 / 1000).min(40_000))
                    }
                } else {
                    600_000u32
                };
                let e = out.entry(ca2).or_insert(0);
                *e = (*e).max(prio);
            }
        }
    } else if prev_unit.dup_mask != 0 && next_unit.dup_mask != 0 {
        // Zipper(e) -> Zipper(e+1):
        // (a) unblocked slides in all 4 dirs, AND
        // (b) in-place adjacent/clear-canal dup merges (when small tiles pin non-merging rows/cols).
        let dup_e = prev_unit.dup_mask.trailing_zeros() as u64;
        let next_e = dup_e + 1;
        for &(a0, p0) in &prev_arrs[..max_src] {
            let hop_p = if p0 >= 860_000 {
                p0.saturating_sub(2_000)
            } else {
                850_000u32.saturating_add((p0 / 1000).min(40_000))
            };
            for d in 0..4 {
                let (b2, win) = mv_real_host(a0, d, rl, rr);
                if win || b2 == a0 {
                    continue;
                }
                let (a2, gs2, dm2, k2) = giant_stats_host(b2, next_unit.g_exp);
                if gs2 == next_unit.g_sum && dm2 == next_unit.dup_mask && k2 == next_unit.k {
                    let ca2 = canon_arr(a2);
                    let e = out.entry(ca2).or_insert(0);
                    *e = (*e).max(hop_p);
                }
            }
            // In-place adjacent/clear-canal pair merge (simulates small-tile blockers pinning other giant tiles)
            let mut pos = [16usize; 2];
            let mut np = 0usize;
            for i in 0..16usize {
                if ((a0 >> (4 * i)) & 0xF) == dup_e && np < 2 {
                    pos[np] = i;
                    np += 1;
                }
            }
            if np == 2 {
                let (r0, c0) = (pos[0] / 4, pos[0] % 4);
                let (r1, c1) = (pos[1] / 4, pos[1] % 4);
                let same_line_clear = if r0 == r1 {
                    let (lo, hi) = if c0 < c1 { (c0, c1) } else { (c1, c0) };
                    ((lo + 1)..hi).all(|c| ((a0 >> (4 * (r0 * 4 + c))) & 0xF) == 0)
                } else if c0 == c1 {
                    let (lo, hi) = if r0 < r1 { (r0, r1) } else { (r1, r0) };
                    ((lo + 1)..hi).all(|r| ((a0 >> (4 * (r * 4 + c0))) & 0xF) == 0)
                } else {
                    false
                };
                if same_line_clear {
                    let cleared = a0 & !(0xFu64 << (4 * pos[0])) & !(0xFu64 << (4 * pos[1]));
                    for &dst in &pos {
                        let a2 = cleared | (next_e << (4 * dst));
                        let ca2 = canon_arr(a2);
                        let prio = if p0 >= 860_000 {
                            p0.saturating_sub(2_000)
                        } else {
                            840_000u32.saturating_add((p0 / 1000).min(40_000))
                        };
                        let e = out.entry(ca2).or_insert(0);
                        *e = (*e).max(prio);
                    }
                }
            }
        }
    }
    let mut v: Vec<(u64, u32)> = out.into_iter().collect();
    v.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    v
}

// ---------------------------------------------------------------------------
// Footprint-Major Layout & D4 Hash Table
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct UnitLayout {
    nf: usize,
    total_arrs: usize,
    fp_mask: Vec<u32>,
    fp_fm: Vec<u64>,
    fp_stride: Vec<u32>,
    fp_hcap: Vec<usize>,
    fp_alphas: Vec<Vec<u64>>, // [f][l_local] -> alpha_fp
    // Chunk table for pass_a_all_fp
    chunk_fp: Vec<u16>,
    chunk_off: Vec<u32>,
    chunk_is16: Vec<u8>,
    fp_chunk_range: Vec<(u32, u32)>,
    // D4 Rotation Hash Table
    ht_keys: Vec<u64>,
    ht_vals: Vec<u64>,
    ht_mask: u64,
    // Per-h layout offsets & active arr tables
    fp_off_h: Vec<Vec<u64>>,       // [h][f] -> byte offset in 1ch buffer (RG_INVALID_OFF if inactive)
    layer_bytes_h: Vec<usize>,     // [h] -> total bytes for 1 channel
    active_arrs_h: Vec<usize>,     // [h] -> count of active arrs at h
    active_fp_h: Vec<Vec<u16>>,    // [h][arr_idx] -> f
    active_local_h: Vec<Vec<u16>>, // [h][arr_idx] -> l_local
    active_alpha_h: Vec<Vec<u64>>, // [h][arr_idx] -> alpha_fp
    active_fp_base_h: Vec<Vec<u32>>, // [h][f] -> starting arr_idx for footprint f at h
}

impl UnitLayout {
    fn build(unit: &SolveUnit, blk: &Blk, blk_sym: &Blk, arrs_prio: &[(u64, u32)]) -> Result<Self> {
        let mut by_fp: HashMap<u32, Vec<(u64, u32)>> = HashMap::new();
        for &(ca, prio) in arrs_prio {
            let m16_0 = arr_mask16_host(ca) as usize;
            let l_anon = blk_sym.lidx[m16_0];
            ensure!(l_anon != u32::MAX, "arrangement 0x{ca:016x} missing from blk_sym");
            let s_fp = blk_sym.symof[m16_0] as usize;
            let alpha_fp = if s_fp == 0 { ca } else { fsym(ca, s_fp) };
            let m16_canon = blk_sym.masks[l_anon as usize];
            by_fp.entry(m16_canon).or_default().push((alpha_fp, prio));
        }

        // Order footprints: >=16 arrs first (16B aligned), <16 arrs second (4B aligned),
        // within each group sorted descending by max priority so higher-priority footprints stay active up to full h_cap.
        let mut fp_entries: Vec<(u32, Vec<u64>, u32)> = by_fp
            .into_iter()
            .map(|(m16_c, mut vec)| {
                vec.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                let max_p = vec[0].1;
                let alphas = vec.into_iter().map(|x| x.0).collect();
                (m16_c, alphas, max_p)
            })
            .collect();

        fp_entries.sort_by(|a, b| {
            // Note: na >= 13 rounds up to stride 16 (uint4 16B vectorized); must sort BEFORE stride 4..12!
            let tier = |n: usize| -> u8 { if n >= 13 { 2 } else if n >= 4 { 1 } else { 0 } };
            tier(b.1.len())
                .cmp(&tier(a.1.len()))
                .then(b.2.cmp(&a.2))
                .then(a.0.cmp(&b.0))
        });

        let nf = fp_entries.len();
        ensure!(nf > 0, "empty footprint list for {}", unit.tag);
        let mut fp_mask = Vec::with_capacity(nf);
        let mut fp_fm = Vec::with_capacity(nf);
        let mut fp_stride = Vec::with_capacity(nf);
        let mut fp_alphas = Vec::with_capacity(nf);
        let mut fp_max_prio = Vec::with_capacity(nf);

        let mut total_arrs = 0usize;
        for (m16_c, alphas, max_p) in fp_entries {
            let l_anon = blk_sym.lidx[m16_c as usize] as usize;
            let na = alphas.len();
            let stride = if na >= 16 {
                (na + 15) & !15
            } else if na >= 4 {
                (na + 3) & !3
            } else {
                na
            };
            fp_mask.push(m16_c);
            fp_fm.push(blk_sym.fm[l_anon]);
            fp_stride.push(stride as u32);
            fp_alphas.push(alphas);
            fp_max_prio.push(max_p);
            total_arrs += na;
        }

        // Compute adaptive per-footprint h_cap if 3 * len(h) * sum(stride) > MAX_MANAGED_3CH_BYTES
        // Prioritize footprints by max_prio descending!
        let mut fp_order_by_prio: Vec<usize> = (0..nf).collect();
        fp_order_by_prio.sort_by(|&a, &b| fp_max_prio[b].cmp(&fp_max_prio[a]).then(a.cmp(&b)));

        let mut fp_hcap = vec![unit.h_cap; nf];
        for h in 1..=unit.h_cap {
            let len_h = blk.len(h);
            if len_h == 0 {
                continue;
            }
            let max_strides = MAX_MANAGED_3CH_BYTES / (3 * len_h);
            let mut acc_stride = 0usize;
            for &f in &fp_order_by_prio {
                if fp_hcap[f] < h {
                    continue;
                }
                let sf = fp_stride[f] as usize;
                if acc_stride + sf <= max_strides || acc_stride == 0 {
                    acc_stride += sf;
                } else {
                    fp_hcap[f] = fp_hcap[f].min(h - 1);
                }
            }
        }

        // Build per-h byte offsets & active arr lists (0..=h_cap)
        let mut fp_off_h = vec![vec![RG_INVALID_OFF; nf]; unit.h_cap + 1];
        let mut layer_bytes_h = vec![0usize; unit.h_cap + 1];
        let mut active_arrs_h = vec![0usize; unit.h_cap + 1];
        let mut active_fp_h = vec![Vec::new(); unit.h_cap + 1];
        let mut active_local_h = vec![Vec::new(); unit.h_cap + 1];
        let mut active_alpha_h = vec![Vec::new(); unit.h_cap + 1];
        let mut active_fp_base_h = vec![vec![u32::MAX; nf]; unit.h_cap + 1];

        for h in 0..=unit.h_cap {
            let len_h = blk.len(h);
            let mut byte_off = 0u64;
            let mut arr_cnt = 0u32;
            for f in 0..nf {
                if h > fp_hcap[f] {
                    continue;
                }
                let sf = fp_stride[f] as u64;
                if sf >= 16 {
                    byte_off = (byte_off + 15) & !15;
                } else if sf >= 4 {
                    byte_off = (byte_off + 3) & !3;
                }
                fp_off_h[h][f] = byte_off;
                byte_off += (len_h as u64) * sf;
                active_fp_base_h[h][f] = arr_cnt;
                for l_local in 0..fp_alphas[f].len() {
                    active_fp_h[h].push(f as u16);
                    active_local_h[h].push(l_local as u16);
                    active_alpha_h[h].push(fp_alphas[f][l_local]);
                    arr_cnt += 1;
                }
            }
            layer_bytes_h[h] = byte_off as usize;
            active_arrs_h[h] = arr_cnt as usize;
        }

        // Chunk table for pass_a_all_fp
        let mut chunk_fp = Vec::new();
        let mut chunk_off = Vec::new();
        let mut chunk_is16 = Vec::new();
        let mut fp_chunk_range = Vec::with_capacity(nf);
        for f in 0..nf {
            let c_start = chunk_fp.len() as u32;
            let s_f = fp_stride[f];
            if s_f >= 16 {
                for off in (0..s_f).step_by(16) {
                    chunk_fp.push(f as u16);
                    chunk_off.push(off);
                    chunk_is16.push(1);
                }
            } else if s_f >= 4 {
                for off in (0..s_f).step_by(4) {
                    chunk_fp.push(f as u16);
                    chunk_off.push(off);
                    chunk_is16.push(0);
                }
            } else {
                chunk_fp.push(f as u16);
                chunk_off.push(0);
                chunk_is16.push(2);
            }
            fp_chunk_range.push((c_start, chunk_fp.len() as u32));
        }

        // Open-addressed D4 rotation hash table
        let cap = (16 * total_arrs).next_power_of_two().max(64);
        let hmask = (cap - 1) as u64;
        let mut ht_keys = vec![0u64; cap];
        let mut ht_vals = vec![0u64; cap];
        for f in 0..nf {
            for (l_local, &alpha_fp) in fp_alphas[f].iter().enumerate() {
                for s in 0..8usize {
                    let t = fsym(alpha_fp, s);
                    let s_inv = (0..8usize)
                        .find(|&q| fsym(t, q) == alpha_fp)
                        .context("D4 inverse missing")?;
                    let mut slot = (mix64(t) & hmask) as usize;
                    loop {
                        if ht_keys[slot] == t {
                            break;
                        }
                        if ht_keys[slot] == 0 {
                            ht_keys[slot] = t;
                            ht_vals[slot] = (f as u64)
                                | ((l_local as u64) << 16)
                                | ((s_inv as u64) << 48);
                            break;
                        }
                        slot = (slot + 1) & (cap - 1);
                    }
                }
            }
        }

        Ok(Self {
            nf,
            total_arrs,
            fp_mask,
            fp_fm,
            fp_stride,
            fp_hcap,
            fp_alphas,
            chunk_fp,
            chunk_off,
            chunk_is16,
            fp_chunk_range,
            ht_keys,
            ht_vals,
            ht_mask: hmask,
            fp_off_h,
            layer_bytes_h,
            active_arrs_h,
            active_fp_h,
            active_local_h,
            active_alpha_h,
            active_fp_base_h,
        })
    }

    #[inline]
    fn ht_find_host(&self, a: u64) -> Option<(usize, usize, usize)> {
        let mut slot = (mix64(a) & self.ht_mask) as usize;
        loop {
            let k = self.ht_keys[slot];
            if k == a {
                let v = self.ht_vals[slot];
                let f = (v & 0xFFFF) as usize;
                let l = ((v >> 16) & 0xFFFF_FFFF) as usize;
                let s_inv = ((v >> 48) & 0xFF) as usize;
                return Some((f, l, s_inv));
            }
            if k == 0 {
                return None;
            }
            slot = (slot + 1) & (self.ht_mask as usize);
        }
    }
}

// ---------------------------------------------------------------------------
// GPU Metadata Cache for Blk(g, k) & AnonTables
// ---------------------------------------------------------------------------

struct GpuBlkData {
    blk: Blk,
    blk_sym: Blk,
    m: i32,
    hmax1: i32,
    d_hs: DevPtr,
    d_idx: DevPtr,
    d_t: DevPtr,
    d_pre: DevPtr,
    d_pre_off: DevPtr,
    d_w: DevPtr,
    d_ldata: DevPtr,
    d_loff: DevPtr,
    d_lbase: DevPtr,
    d_fm: DevPtr,
    d_lidx: DevPtr,
    d_symof: DevPtr,
}

impl GpuBlkData {
    fn new(cu: &Cuda, g: usize, k: usize) -> Result<Self> {
        let blk = Blk::new(4, g, k, None, false);
        let blk_sym = Blk::new(4, g, k, None, true);
        let m = blk.m;
        let hmax1 = blk.hmax + 1;

        let mut hs_all = Vec::with_capacity(m * 65536);
        let mut idx_all = Vec::with_capacity(m * 65536);
        let mut t_all = Vec::with_capacity(m * hmax1);
        let mut pre_all: Vec<u64> = Vec::new();
        let mut pre_off: Vec<u64> = Vec::with_capacity(m);
        let mut w_arr: Vec<i32> = Vec::with_capacity(m);
        let mut list_data: Vec<u16> = Vec::new();
        let mut list_off: Vec<u64> = Vec::new();
        let mut list_base: Vec<i32> = Vec::with_capacity(m);

        for j in 0..m {
            hs_all.extend_from_slice(&blk.hs[j]);
            idx_all.extend_from_slice(&blk.idx[j]);
            t_all.extend_from_slice(&blk.t[j]);
            pre_off.push(pre_all.len() as u64);
            pre_all.extend_from_slice(&blk.pre[j]);
            w_arr.push(blk.w[j] as i32);
            list_base.push(list_off.len() as i32);
            for ls in &blk.lists[j] {
                list_off.push(list_data.len() as u64);
                list_data.extend_from_slice(ls);
            }
        }

        let d_hs = cu.alloc(hs_all.len() * 2)?;
        cu.upload(d_hs, &hs_all)?;
        let d_idx = cu.alloc(idx_all.len() * 4)?;
        cu.upload(d_idx, &idx_all)?;
        let d_t = cu.alloc(t_all.len() * 8)?;
        cu.upload(d_t, &t_all)?;
        let d_pre = cu.alloc(pre_all.len() * 8)?;
        cu.upload(d_pre, &pre_all)?;
        let d_pre_off = cu.alloc(pre_off.len() * 8)?;
        cu.upload(d_pre_off, &pre_off)?;
        let d_w = cu.alloc(w_arr.len() * 4)?;
        cu.upload(d_w, &w_arr)?;
        let d_ldata = cu.alloc(list_data.len() * 2)?;
        cu.upload(d_ldata, &list_data)?;
        let d_loff = cu.alloc(list_off.len() * 8)?;
        cu.upload(d_loff, &list_off)?;
        let d_lbase = cu.alloc(list_base.len() * 4)?;
        cu.upload(d_lbase, &list_base)?;

        let d_fm = cu.alloc(blk_sym.fm.len() * 8)?;
        cu.upload(d_fm, &blk_sym.fm)?;
        let d_lidx = cu.alloc(blk_sym.lidx.len() * 4)?;
        cu.upload(d_lidx, &blk_sym.lidx)?;
        let d_symof = cu.alloc(blk_sym.symof.len())?;
        cu.upload(d_symof, &blk_sym.symof)?;

        Ok(Self {
            blk,
            blk_sym,
            m: m as i32,
            hmax1: hmax1 as i32,
            d_hs,
            d_idx,
            d_t,
            d_pre,
            d_pre_off,
            d_w,
            d_ldata,
            d_loff,
            d_lbase,
            d_fm,
            d_lidx,
            d_symof,
        })
    }
}

struct AnonSlotGpu<'a> {
    active: i32,
    g: i32,
    k: i32,
    h_anon: i32,
    nl: i32,
    m: i32,
    hmax1: i32,
    u1: DevPtr,
    u2: DevPtr,
    blk: Option<&'a GpuBlkData>,
}

struct AnonBundle {
    tables: HashMap<(usize, usize), AnonTable>, // (g, k) -> AnonTable
}

impl AnonBundle {
    fn open(anon_dir: Option<&Path>) -> Result<Self> {
        let mut tables = HashMap::new();
        let Some(root) = anon_dir else {
            return Ok(Self { tables });
        };
        for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() && path.join("meta.txt").is_file() {
                let tbl = AnonTable::open(&path)?;
                tables.insert((tbl.g(), tbl.k()), tbl);
            }
        }
        Ok(Self { tables })
    }
}

struct AnonGpuLoader {
    loaded_h: Option<usize>,
    d_u1: DevPtr,
    cap_u1: usize,
    u1_managed: bool,
    h_u1: Option<usize>,
    d_u2: DevPtr,
    cap_u2: usize,
    u2_managed: bool,
    h_u2: Option<usize>,
}

impl AnonGpuLoader {
    fn new() -> Self {
        Self {
            loaded_h: None,
            d_u1: 0,
            cap_u1: 0,
            u1_managed: false,
            h_u1: None,
            d_u2: 0,
            cap_u2: 0,
            u2_managed: false,
            h_u2: None,
        }
    }

    fn free_all(&mut self, cu: &Cuda) {
        if self.d_u1 != 0 {
            cu.free(self.d_u1);
            self.d_u1 = 0;
            self.cap_u1 = 0;
        }
        if self.d_u2 != 0 {
            cu.free(self.d_u2);
            self.d_u2 = 0;
            self.cap_u2 = 0;
        }
        self.loaded_h = None;
        self.h_u1 = None;
        self.h_u2 = None;
    }

    fn load_layer(
        &mut self,
        cu: &Cuda,
        tbl: &AnonTable,
        h_anon: usize,
        allow_vram: bool,
    ) -> Result<(DevPtr, DevPtr)> {
        if self.loaded_h == Some(h_anon) {
            let p1 = if self.h_u1 == Some(h_anon + 1) { self.d_u1 } else { 0 };
            let p2 = if self.h_u2 == Some(h_anon + 2) { self.d_u2 } else { 0 };
            return Ok((p1, p2));
        }
        // When stepping h down by 1 (h+1 -> h), previous u1 (h+2) becomes new u2 (h+2)!
        if self.h_u1 == Some(h_anon + 2) {
            std::mem::swap(&mut self.d_u1, &mut self.d_u2);
            std::mem::swap(&mut self.cap_u1, &mut self.cap_u2);
            std::mem::swap(&mut self.u1_managed, &mut self.u2_managed);
            std::mem::swap(&mut self.h_u1, &mut self.h_u2);
        }
        let read_u = |hh: usize, buf: &mut DevPtr, cap: &mut usize, is_mgd: &mut bool, cur_h: &mut Option<usize>| -> Result<DevPtr> {
            if *cur_h == Some(hh) && *buf != 0 {
                return Ok(*buf);
            }
            if hh > tbl.hmax() || !tbl.has_layer(hh) {
                *cur_h = None;
                return Ok(0);
            }
            let path = tbl.dir().join(format!("U{hh}.bin"));
            let data = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            if data.is_empty() {
                *cur_h = None;
                return Ok(0);
            }
            let need_mgd = !allow_vram;
            if *buf == 0 || *cap < data.len() || *is_mgd != need_mgd {
                if *buf != 0 {
                    cu.free(*buf);
                }
                *buf = if need_mgd {
                    cu.alloc_managed(data.len())?
                } else {
                    cu.alloc(data.len())?
                };
                *cap = data.len();
                *is_mgd = need_mgd;
            }
            cu.upload(*buf, &data)?;
            *cur_h = Some(hh);
            Ok(*buf)
        };
        let p1 = read_u(h_anon + 1, &mut self.d_u1, &mut self.cap_u1, &mut self.u1_managed, &mut self.h_u1)?;
        let p2 = read_u(h_anon + 2, &mut self.d_u2, &mut self.cap_u2, &mut self.u2_managed, &mut self.h_u2)?;
        self.loaded_h = Some(h_anon);
        Ok((p1, p2))
    }
}

// ---------------------------------------------------------------------------
// GPU Unit Layout Buffers
// ---------------------------------------------------------------------------

struct GpuUnitBuffers {
    d_fp_fm: DevPtr,
    d_fp_stride: DevPtr,
    d_fp_off_h_all: Vec<DevPtr>, // [h] -> DevPtr of u64[nf]
    d_ht_keys: DevPtr,
    d_ht_vals: DevPtr,
    d_chunk_fp: DevPtr,
    d_chunk_off: DevPtr,
    d_chunk_is16: DevPtr,
    d_active_fp_h: Vec<DevPtr>,
    d_active_local_h: Vec<DevPtr>,
    d_active_alpha_h: Vec<DevPtr>,
}

impl GpuUnitBuffers {
    fn upload(cu: &Cuda, layout: &UnitLayout, h_cap: usize) -> Result<Self> {
        let d_fp_fm = cu.alloc(layout.fp_fm.len() * 8)?;
        cu.upload(d_fp_fm, &layout.fp_fm)?;
        let d_fp_stride = cu.alloc(layout.fp_stride.len() * 4)?;
        cu.upload(d_fp_stride, &layout.fp_stride)?;
        let d_ht_keys = cu.alloc(layout.ht_keys.len() * 8)?;
        cu.upload(d_ht_keys, &layout.ht_keys)?;
        let d_ht_vals = cu.alloc(layout.ht_vals.len() * 8)?;
        cu.upload(d_ht_vals, &layout.ht_vals)?;
        let d_chunk_fp = cu.alloc(layout.chunk_fp.len() * 2)?;
        cu.upload(d_chunk_fp, &layout.chunk_fp)?;
        let d_chunk_off = cu.alloc(layout.chunk_off.len() * 4)?;
        cu.upload(d_chunk_off, &layout.chunk_off)?;
        let d_chunk_is16 = cu.alloc(layout.chunk_is16.len())?;
        cu.upload(d_chunk_is16, &layout.chunk_is16)?;

        let mut d_fp_off_h_all = Vec::with_capacity(h_cap + 1);
        let mut d_active_fp_h = Vec::with_capacity(h_cap + 1);
        let mut d_active_local_h = Vec::with_capacity(h_cap + 1);
        let mut d_active_alpha_h = Vec::with_capacity(h_cap + 1);
        for h in 0..=h_cap {
            let p_off = cu.alloc(layout.fp_off_h[h].len() * 8)?;
            cu.upload(p_off, &layout.fp_off_h[h])?;
            d_fp_off_h_all.push(p_off);

            let na = layout.active_arrs_h[h];
            if na > 0 {
                let p_fp = cu.alloc(na * 2)?;
                cu.upload(p_fp, &layout.active_fp_h[h])?;
                let p_loc = cu.alloc(na * 2)?;
                cu.upload(p_loc, &layout.active_local_h[h])?;
                let p_al = cu.alloc(na * 8)?;
                cu.upload(p_al, &layout.active_alpha_h[h])?;
                d_active_fp_h.push(p_fp);
                d_active_local_h.push(p_loc);
                d_active_alpha_h.push(p_al);
            } else {
                d_active_fp_h.push(0);
                d_active_local_h.push(0);
                d_active_alpha_h.push(0);
            }
        }
        Ok(Self {
            d_fp_fm,
            d_fp_stride,
            d_fp_off_h_all,
            d_ht_keys,
            d_ht_vals,
            d_chunk_fp,
            d_chunk_off,
            d_chunk_is16,
            d_active_fp_h,
            d_active_local_h,
            d_active_alpha_h,
        })
    }

    fn free(self, cu: &Cuda) {
        cu.free(self.d_fp_fm);
        cu.free(self.d_fp_stride);
        cu.free(self.d_ht_keys);
        cu.free(self.d_ht_vals);
        cu.free(self.d_chunk_fp);
        cu.free(self.d_chunk_off);
        cu.free(self.d_chunk_is16);
        for p in self.d_fp_off_h_all {
            if p != 0 {
                cu.free(p);
            }
        }
        for p in self.d_active_fp_h {
            if p != 0 {
                cu.free(p);
            }
        }
        for p in self.d_active_local_h {
            if p != 0 {
                cu.free(p);
            }
        }
        for p in self.d_active_alpha_h {
            if p != 0 {
                cu.free(p);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Saved AV_{next} Layer Storage (in RAM if small, else disk2 per-h files)
// ---------------------------------------------------------------------------

enum AvStore {
    Ram(Vec<Option<[Vec<u8>; 3]>>),
    Disk { dir: PathBuf, tag: String, h_max: usize },
}

impl AvStore {
    fn new(tag: &str, h_max: usize, total_bytes_3ch: usize, out_dir: &Path) -> Result<Self> {
        if total_bytes_3ch <= 12_000_000_000 {
            Ok(AvStore::Ram((0..=h_max).map(|_| None).collect()))
        } else {
            let dir = out_dir.join(format!("tmp_av_{tag}"));
            fs::create_dir_all(&dir)?;
            Ok(AvStore::Disk {
                dir,
                tag: tag.to_string(),
                h_max,
            })
        }
    }

    fn save_layer(&mut self, h: usize, chs: [Vec<u8>; 3]) -> Result<()> {
        match self {
            AvStore::Ram(v) => {
                if h < v.len() {
                    v[h] = Some(chs);
                }
            }
            AvStore::Disk { dir, tag, h_max } => {
                if h <= *h_max {
                    let path = dir.join(format!("{tag}_h{h}.av"));
                    let mut f = BufWriter::with_capacity(4 * 1024 * 1024, File::create(&path)?);
                    for c in &chs {
                        f.write_all(&(c.len() as u64).to_le_bytes())?;
                        f.write_all(c)?;
                    }
                    f.flush()?;
                }
            }
        }
        Ok(())
    }

    fn load_layer(&self, h: usize) -> Result<Option<[Vec<u8>; 3]>> {
        match self {
            AvStore::Ram(v) => Ok(v.get(h).and_then(|x| x.clone())),
            AvStore::Disk { dir, tag, h_max } => {
                if h > *h_max {
                    return Ok(None);
                }
                let path = dir.join(format!("{tag}_h{h}.av"));
                if !path.is_file() {
                    return Ok(None);
                }
                let mut f = BufReader::with_capacity(4 * 1024 * 1024, File::open(&path)?);
                let mut out: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
                for ch in 0..3 {
                    let mut lb = [0u8; 8];
                    f.read_exact(&mut lb)?;
                    let len = u64::from_le_bytes(lb) as usize;
                    out[ch].resize(len, 0);
                    f.read_exact(&mut out[ch])?;
                }
                Ok(Some(out))
            }
        }
    }

    fn cleanup(self) {
        if let AvStore::Disk { dir, .. } = self {
            let _ = fs::remove_dir_all(&dir);
        }
    }
}

struct NextAvContext {
    layout: UnitLayout,
    gpu: GpuUnitBuffers,
    av_store: AvStore,
    // Reusable single-layer GPU buffers for next_av[h_next]
    d_av: [DevPtr; 3],
    cap_av: usize,
    av_managed: bool,
    loaded_h: Option<usize>,
}

impl NextAvContext {
    fn load_h_next(&mut self, cu: &Cuda, h_next: usize) -> Result<bool> {
        if self.loaded_h == Some(h_next) {
            return Ok(self.d_av[0] != 0);
        }
        let Some(chs) = self.av_store.load_layer(h_next)? else {
            self.loaded_h = Some(h_next);
            return Ok(false);
        };
        let len = chs[0].len();
        if len == 0 {
            self.loaded_h = Some(h_next);
            return Ok(false);
        }
        let need_mgd = 3 * len > 1_000_000_000;
        if self.d_av[0] == 0 || self.cap_av < len || self.av_managed != need_mgd {
            for p in &mut self.d_av {
                if *p != 0 {
                    cu.free(*p);
                    *p = 0;
                }
            }
            for c in 0..3 {
                self.d_av[c] = if need_mgd {
                    cu.alloc_managed(len)?
                } else {
                    cu.alloc(len)?
                };
            }
            self.cap_av = len;
            self.av_managed = need_mgd;
        }
        for c in 0..3 {
            cu.upload(self.d_av[c], &chs[c])?;
        }
        self.loaded_h = Some(h_next);
        Ok(true)
    }

    fn free(mut self, cu: &Cuda) {
        for p in &mut self.d_av {
            if *p != 0 {
                cu.free(*p);
                *p = 0;
            }
        }
        self.gpu.free(cu);
        self.av_store.cleanup();
    }
}

// ---------------------------------------------------------------------------
// Gap-RLE Blunder Codec
// ---------------------------------------------------------------------------

fn decode_gap_rle(rle: &[u8], total_states: u64) -> Vec<u64> {
    let mut out = Vec::with_capacity(rle.len());
    let mut pos = 0u64;
    for &b in rle {
        if b == 0xFF {
            pos += 63;
        } else {
            let skip = (b >> 2) as u64;
            let d = (b & 3) as u64;
            pos += skip;
            if pos < total_states {
                out.push((pos << 2) | d);
            }
            pos += 1;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Host Layer Storage (RAM or Rolling Disk2 for Tier 2/3)
// ---------------------------------------------------------------------------

enum HostLayerBuf {
    Ram([Vec<u8>; 3]),
    Disk { dir: PathBuf, tag: String, h: usize, lens: [usize; 3] },
}

impl HostLayerBuf {
    fn save_from_chunks(
        use_disk: bool,
        dir: &Path,
        tag: &str,
        h: usize,
        ch_bufs: [Vec<u8>; 3],
    ) -> Result<Self> {
        if !use_disk {
            Ok(HostLayerBuf::Ram(ch_bufs))
        } else {
            fs::create_dir_all(dir)?;
            let lens = [ch_bufs[0].len(), ch_bufs[1].len(), ch_bufs[2].len()];
            for ch in 0..3 {
                let path = dir.join(format!("{tag}_h{h}_ch{ch}.v"));
                let mut f = BufWriter::with_capacity(4 * 1024 * 1024, File::create(&path)?);
                f.write_all(&ch_bufs[ch])?;
                f.flush()?;
            }
            Ok(HostLayerBuf::Disk {
                dir: dir.to_path_buf(),
                tag: tag.to_string(),
                h,
                lens,
            })
        }
    }

    fn slice_ref(&self, ch: usize, off: usize, len: usize) -> Option<&[u8]> {
        match self {
            HostLayerBuf::Ram(chs) => Some(&chs[ch][off..off + len]),
            HostLayerBuf::Disk { .. } => None,
        }
    }

    fn read_fp_slice(&self, ch: usize, off: usize, len: usize) -> Result<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        match self {
            HostLayerBuf::Ram(chs) => Ok(chs[ch][off..off + len].to_vec()),
            HostLayerBuf::Disk { dir, tag, h, lens } => {
                ensure!(off + len <= lens[ch], "disk layer read OOB");
                use std::os::unix::fs::FileExt;
                let path = dir.join(format!("{tag}_h{h}_ch{ch}.v"));
                let file = File::open(&path)?;
                let mut buf = vec![0u8; len];
                file.read_exact_at(&mut buf, off as u64)?;
                Ok(buf)
            }
        }
    }

    fn delete(self) {
        if let HostLayerBuf::Disk { dir, tag, h, .. } = self {
            for ch in 0..3 {
                let _ = fs::remove_file(dir.join(format!("{tag}_h{h}_ch{ch}.v")));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Core GPU Solver for One SolveUnit (Pass 1 or Pass 2)
// ---------------------------------------------------------------------------

struct Kernels<'a> {
    pass_a_all: &'a Kernel,
    pass_a_one: &'a Kernel,
    pass_v: &'a Kernel,
    pass_v_fast: &'a Kernel,
    eval_rec: &'a Kernel,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RgAnonSlotC {
    u1: u64,
    u2: u64,
    fm: u64,
    lidx: u64,
    symof: u64,
    hs: u64,
    idx: u64,
    t: u64,
    pre: u64,
    pre_off: u64,
    w: u64,
    active: i32,
    g: i32,
    k: i32,
    h: i32,
    nl: i32,
    m: i32,
    hmax1: i32,
    _pad: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RgAnonCtxC {
    slots: [RgAnonSlotC; 2],
    dir_perm_u64: u64,
}

#[inline]
fn transpose64(x: u64) -> u64 {
    let a1 = x & 0xF0F00F0FF0F00F0Fu64;
    let a2 = x & 0x0000F0F00000F0F0u64;
    let a3 = x & 0x0F0F00000F0F0000u64;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00FF0000FF00FFu64;
    let b2 = a & 0x00FF00FF00000000u64;
    let b3 = a & 0x00000000FF00FF00u64;
    b1 | (b2 >> 24) | (b3 << 24)
}

fn compute_dir_perm_u64(rl: &[u32], rr: &[u32]) -> Result<u64> {
    let mv_host = |b: u64, d: usize| -> u64 {
        let t = if d >= 2 { transpose64(b) } else { b };
        let tab = if (d & 1) != 0 { rr } else { rl };
        let mut o = 0u64;
        for r in 0..4 {
            o |= ((tab[((t >> (16 * r)) & 0xFFFF) as usize] & 0xFFFF) as u64) << (16 * r);
        }
        if d >= 2 { transpose64(o) } else { o }
    };
    let test_b = 0x1023_0040_0500_0006u64;
    let mut out = 0u64;
    for s in 0..8usize {
        let tb = fsym(test_b, s);
        for d in 0..4usize {
            let after_s = fsym(mv_host(test_b, d), s);
            let mut found = None;
            for cd in 0..4usize {
                if mv_host(tb, cd) == after_s {
                    found = Some(cd);
                    break;
                }
            }
            let cd = found.with_context(|| format!("dir_perm failed s={s} d={d}"))?;
            out |= (cd as u64) << (8 * s + 2 * d);
        }
    }
    Ok(out)
}

fn encode_gap_rle_packed_parallel(
    packed: &[u8],
    n_states: usize,
    rle_run: &mut u64,
) -> Vec<u8> {
    if n_states == 0 {
        return Vec::new();
    }
    const CHUNK_STATES: usize = 2_097_152; // multiple of 32
    let n_chunks = (n_states + CHUNK_STATES - 1) / CHUNK_STATES;
    struct ChunkOut {
        all_zeros: bool,
        lead_zeros: u64,
        first_d: u8,
        mid_rle: Vec<u8>,
        trail_zeros: u64,
    }
    let parts: Vec<ChunkOut> = (0..n_chunks)
        .into_par_iter()
        .map(|ci| {
            let s0 = ci * CHUNK_STATES;
            let s1 = (s0 + CHUNK_STATES).min(n_states);
            let len = s1 - s0;
            let byte_base = s0 / 4;
            let mut seen_nz = false;
            let mut lead_zeros = 0u64;
            let mut first_d = 0u8;
            let mut mid_rle = Vec::new();
            let mut run = 0u64;

            let n_words = len / 32;
            let ptr = packed.as_ptr();
            for wi in 0..n_words {
                let mut w = unsafe { std::ptr::read_unaligned(ptr.add(byte_base + wi * 8) as *const u64) }.to_le();
                if w == 0 {
                    run += 32;
                    if seen_nz {
                        while run >= 63 {
                            mid_rle.push(0xFF);
                            run -= 63;
                        }
                    }
                    continue;
                }
                let mut bit = 0u32;
                while w != 0 {
                    let tz = w.trailing_zeros() & !1u32;
                    run += ((tz - bit) / 2) as u64;
                    let d = ((w >> tz) & 3) as u8;
                    if !seen_nz {
                        lead_zeros = run;
                        first_d = d;
                        seen_nz = true;
                        run = 0;
                    } else {
                        while run >= 63 {
                            mid_rle.push(0xFF);
                            run -= 63;
                        }
                        mid_rle.push(((run as u8) << 2) | d);
                        run = 0;
                    }
                    w &= !(3u64 << tz);
                    bit = tz + 2;
                }
                run += ((64 - bit) / 2) as u64;
                if seen_nz {
                    while run >= 63 {
                        mid_rle.push(0xFF);
                        run -= 63;
                    }
                }
            }

            let rem_start = n_words * 32;
            for r in rem_start..len {
                let idx = byte_base + (r >> 2);
                let d = (packed[idx] >> ((r & 3) * 2)) & 3;
                if d == 0 {
                    run += 1;
                    if seen_nz && run == 63 {
                        mid_rle.push(0xFF);
                        run = 0;
                    }
                } else if !seen_nz {
                    lead_zeros = run;
                    first_d = d;
                    seen_nz = true;
                    run = 0;
                } else {
                    while run >= 63 {
                        mid_rle.push(0xFF);
                        run -= 63;
                    }
                    mid_rle.push(((run as u8) << 2) | d);
                    run = 0;
                }
            }

            if !seen_nz {
                ChunkOut {
                    all_zeros: true,
                    lead_zeros: len as u64,
                    first_d: 0,
                    mid_rle,
                    trail_zeros: 0,
                }
            } else {
                ChunkOut {
                    all_zeros: false,
                    lead_zeros,
                    first_d,
                    mid_rle,
                    trail_zeros: run,
                }
            }
        })
        .collect();

    let est_bytes: usize = parts.iter().map(|c| c.mid_rle.len() + 8).sum();
    let mut out = Vec::with_capacity(est_bytes);
    for p in parts {
        if p.all_zeros {
            *rle_run += p.lead_zeros;
            while *rle_run >= 63 {
                out.push(0xFF);
                *rle_run -= 63;
            }
        } else {
            *rle_run += p.lead_zeros;
            while *rle_run >= 63 {
                out.push(0xFF);
                *rle_run -= 63;
            }
            out.push(((*rle_run as u8) << 2) | (p.first_d & 3));
            out.extend_from_slice(&p.mid_rle);
            *rle_run = p.trail_zeros;
            while *rle_run >= 63 {
                out.push(0xFF);
                *rle_run -= 63;
            }
        }
    }
    out
}

enum SolveGoal<'a> {
    Pass1 {
        blunder_dir: &'a Path,
        v8out_test: Option<&'a Path>,
        out_dir: &'a Path,
    },
    Pass2Export {
        r_dir: &'a Path,
        out_bin_path: &'a Path,
        out_dir: &'a Path,
        record_count_out: &'a mut u64,
    },
}

fn select_anon_slots<'a>(
    unit: &SolveUnit,
    h: usize,
    anon: &'a AnonBundle,
    blk_cache: &'a HashMap<(usize, usize), GpuBlkData>,
    anon_loaders: &mut [AnonGpuLoader; 2],
    cu: &Cuda,
    allow_vram_large: bool,
) -> Result<[AnonSlotGpu<'a>; 2]> {
    let mut specs: Vec<((usize, usize), usize)> = Vec::new();
    if unit.v_mode_match_anon() && unit.dup_mask == 0 {
        if unit.g_exp == 7 && unit.id == 255 && unit.kind == 0 {
            if anon.tables.contains_key(&(7, 8)) {
                specs.push(((7, 8), h));
            }
            // Slot 1 (free9-256 at h+64) is ~1.3 GB/layer; only attach on small h_cap parity tests,
            // since Slot 0 (free8-128, ~100 MB/layer) already covers 100% of rung_255 K=8 exits!
            if unit.h_cap <= 32 && anon.tables.contains_key(&(8, 7)) {
                specs.push(((8, 7), h + 64));
            }
        } else if unit.g_exp == 7 && unit.id == 254 && unit.kind == 0 {
            if anon.tables.contains_key(&(8, 7)) {
                specs.push(((8, 7), h));
            }
        } else if anon.tables.contains_key(&(unit.g_exp, unit.k)) {
            specs.push(((unit.g_exp, unit.k), h));
        }
    }

    let empty = |loader_slot: Option<&'a GpuBlkData>| AnonSlotGpu {
        active: 0,
        g: 0,
        k: 0,
        h_anon: 0,
        nl: 0,
        m: 0,
        hmax1: 0,
        u1: 0,
        u2: 0,
        blk: loader_slot,
    };

    let mut out = [empty(None), empty(None)];
    for (idx, ((ga, ka), ha)) in specs.into_iter().take(2).enumerate() {
        let tbl = &anon.tables[&(ga, ka)];
        let gblk = &blk_cache[&(ga, ka)];
        let allow_vram = allow_vram_large || (ga, ka) != (8, 7);
        let (u1, u2) = anon_loaders[idx].load_layer(cu, tbl, ha, allow_vram)?;
        out[idx] = AnonSlotGpu {
            active: 1,
            g: ga as i32,
            k: ka as i32,
            h_anon: ha as i32,
            nl: tbl.nl() as i32,
            m: gblk.m,
            hmax1: gblk.hmax1,
            u1,
            u2,
            blk: Some(gblk),
        };
    }
    Ok(out)
}

impl SolveUnit {
    fn v_mode_match_anon(&self) -> bool {
        // Test-rung with target_exp != 15 (e.g., target_exp=7 Blk parity) shouldn't mix AnonTable of G=7 when --anon-dir none
        true
    }
}

fn solve_unit(
    cu: &Cuda,
    stream: &Stream,
    pinned_stage: *mut u8,
    ks: &Kernels,
    unit: &SolveUnit,
    layout: &UnitLayout,
    gpu_bufs: &GpuUnitBuffers,
    blk_cache: &HashMap<(usize, usize), GpuBlkData>,
    anon: &AnonBundle,
    d_rl: DevPtr,
    d_rr: DevPtr,
    dir_perm_u64: u64,
    v_mode: VMode,
    mut next_ctx: Option<&mut NextAvContext>,
    mut goal: SolveGoal,
) -> Result<Option<AvStore>> {
    let t0 = Instant::now();
    let gblk = &blk_cache[&(unit.g_exp, unit.k)];
    let blk = &gblk.blk;
    let max_layer_bytes = layout.layer_bytes_h.iter().copied().max().unwrap_or(0).max(16);
    let tier1 = 9 * max_layer_bytes <= MAX_VRAM_ALL_BYTES;
    let tier2 = !tier1 && (3 * max_layer_bytes <= MAX_VRAM_A_BYTES);
    let use_disk_v = !tier1 && (6 * max_layer_bytes > 10_000_000_000);
    let tier_name = if tier1 { "Tier1-VRAM" } else if tier2 { "Tier2-VRAM-A" } else { "Tier3-Managed-A" };

    // Determine memory allocations
    let mut d_a = [0u64; 3];
    let mut d_v1 = [0u64; 3];
    let mut d_v2 = [0u64; 3];
    let mut d_v_stage = [0u64; 3];
    let mut d_v1_stage = [0u64; 3];
    let mut d_v2_stage = [0u64; 3];
    let mut stage_cap_1 = 0usize;
    let mut stage_cap_2 = 0usize;
    let mut stage_1_mgd = false;
    let mut stage_2_mgd = false;

    for c in 0..3 {
        d_a[c] = if tier1 || tier2 {
            cu.alloc(max_layer_bytes)?
        } else {
            cu.alloc_managed(max_layer_bytes)?
        };
    }
    if tier1 {
        for c in 0..3 {
            d_v1[c] = cu.alloc(max_layer_bytes)?;
            d_v2[c] = cu.alloc(max_layer_bytes)?;
        }
    } else {
        for c in 0..3 {
            d_v_stage[c] = cu.alloc(PASS_V_CHUNK_STATES)?;
        }
    }
    let d_delta = if matches!(goal, SolveGoal::Pass1 { .. }) && unit.emit_records {
        cu.alloc((PASS_V_CHUNK_STATES + 3) / 4)?
    } else {
        0
    };
    let d_anon_ctx = cu.alloc(std::mem::size_of::<RgAnonCtxC>())?;

    let mut host_v1: Option<HostLayerBuf> = None;
    let mut host_v2: Option<HostLayerBuf> = None;
    let tmp_v_dir = match &goal {
        SolveGoal::Pass1 { out_dir, .. } => out_dir.join(format!("tmp_v_{}", unit.tag)),
        SolveGoal::Pass2Export { out_dir, .. } => out_dir.join(format!("tmp_v2_{}", unit.tag)),
    };

    let mut av_store = if let Some(h_save_max) = unit.save_av_h_max {
        let tot_av_3ch: usize = (0..=h_save_max).map(|h| 3 * layout.layer_bytes_h[h]).sum();
        let out_dir_p = match &goal {
            SolveGoal::Pass1 { out_dir, .. } => *out_dir,
            SolveGoal::Pass2Export { out_dir, .. } => *out_dir,
        };
        Some(AvStore::new(&unit.tag, h_save_max, tot_av_3ch, out_dir_p)?)
    } else {
        None
    };

    let mut anon_loaders = [AnonGpuLoader::new(), AnonGpuLoader::new()];

    let mut export_writer = match &mut goal {
        SolveGoal::Pass2Export { out_bin_path, .. } if unit.emit_records => {
            Some(BufWriter::with_capacity(8 * 1024 * 1024, File::create(out_bin_path)?))
        }
        _ => None,
    };
    let mut d_qcb: DevPtr = 0;
    let mut d_qout: DevPtr = 0;
    let rec_batch_cap = 1_000_000usize;
    if matches!(goal, SolveGoal::Pass2Export { .. }) && unit.emit_records {
        d_qcb = cu.alloc(rec_batch_cap * 8)?;
        d_qout = cu.alloc(rec_batch_cap * 4)?;
    }

    if let SolveGoal::Pass1 { v8out_test: Some(v8dir), .. } = &goal {
        fs::create_dir_all(v8dir)?;
        let only_str = match &unit.only {
            Some(v) => v.iter().map(|m| format!("{m:04x}")).collect::<Vec<_>>().join(","),
            None => "all".to_string(),
        };
        fs::write(
            v8dir.join("meta.txt"),
            format!(
                "rows=4\ng={}\nk={}\nnl={}\nonly={only_str}\nusesym=1\nhmax={}\nh_start={}\ncompand=quad_u8\n",
                unit.g_exp, unit.k, layout.total_arrs, blk.hmax, unit.h_cap
            ),
        )?;
    }

    let mut blunder_file: Option<File> = None;
    let mut blunder_offsets: Vec<(u64, u64)> = vec![(0, 0); unit.h_cap + 1]; // (offset, len)
    if let SolveGoal::Pass1 { blunder_dir, .. } = &goal {
        if unit.emit_records {
            fs::create_dir_all(blunder_dir)?;
            blunder_file = Some(File::create(blunder_dir.join(format!("{}.rle", unit.tag)))?);
        }
    }

    let total_dp_states: u64 = (1..=unit.h_cap)
        .map(|h| (blk.len(h) as u64) * (layout.active_arrs_h[h] as u64))
        .sum();
    let mut done_states = 0u64;
    let mut last_log_sec = 0u64;
    let mut t_pa = 0.0f64;
    let mut t_anon = 0.0f64;
    let mut t_pv = 0.0f64;
    let mut t_scat = 0.0f64;
    let mut t_rle = 0.0f64;

    println!(
        "  [{}] {} (G={}, K={}, h_cap={}, arrs={}, DP={:.2}B, {})",
        if matches!(goal, SolveGoal::Pass1 { .. }) { "Pass1" } else { "Pass2" },
        unit.tag,
        unit.g_exp,
        unit.k,
        unit.h_cap,
        layout.total_arrs,
        total_dp_states as f64 / 1e9,
        tier_name
    );

    let h_min = if unit.save_av_h_max.is_some() {
        0
    } else if let SolveGoal::Pass2Export { r_dir, .. } = &goal {
        let mut h_r_min = usize::MAX;
        for hh in 1..=unit.h_cap {
            if r_dir.join(format!("{}_h{hh}.u64", unit.tag)).is_file() {
                h_r_min = hh;
                break;
            }
        }
        h_r_min
    } else {
        1
    };
    if h_min <= unit.h_cap {
        for h in (h_min..=unit.h_cap).rev() {
        let len_h = blk.len(h);
        if len_h == 0 || layout.active_arrs_h[h] == 0 {
            if tier1 {
                std::mem::swap(&mut d_v1, &mut d_v2);
            } else {
                if let Some(old_v2) = host_v2.take() {
                    old_v2.delete();
                }
                host_v2 = host_v1.take();
            }
            continue;
        }

        let has_v1 = (h + 1 <= unit.h_cap && blk.len(h + 1) > 0 && layout.active_arrs_h[h + 1] > 0) as i32;
        let has_v2 = (h + 2 <= unit.h_cap && blk.len(h + 2) > 0 && layout.active_arrs_h[h + 2] > 0) as i32;
        let len_h1 = if has_v1 != 0 { blk.len(h + 1) as u64 } else { 0 };
        let len_h2 = if has_v2 != 0 { blk.len(h + 2) as u64 } else { 0 };

        // ---- PASS A ----
        let tp0 = Instant::now();
        if tier1 {
            let chunk_start = 0u32;
            let chunk_count = layout.chunk_fp.len() as u32;
            let v1_base_sub = 0u64;
            let v2_base_sub = 0u64;
            let total_threads = (len_h as u64) * (chunk_count as u64);
            let grid_a = ((total_threads + 127) / 128) as u32;
            let h_i = h as i32;
            let len_u = len_h as u64;
            let n_i = blk.n as i32;
            let d_off_h1 = if has_v1 != 0 { gpu_bufs.d_fp_off_h_all[h + 1] } else { gpu_bufs.d_fp_off_h_all[h] };
            let d_off_h2 = if has_v2 != 0 { gpu_bufs.d_fp_off_h_all[h + 2] } else { gpu_bufs.d_fp_off_h_all[h] };
            let mut pa = args!(
                h_i, len_u, len_h1, len_h2,
                n_i, gblk.m, gblk.hmax1, has_v1, has_v2,
                chunk_start, chunk_count, v1_base_sub, v2_base_sub,
                gpu_bufs.d_chunk_fp, gpu_bufs.d_chunk_off, gpu_bufs.d_chunk_is16,
                gpu_bufs.d_fp_stride, gpu_bufs.d_fp_off_h_all[h], d_off_h1, d_off_h2,
                d_v1[0], d_v1[1], d_v1[2],
                d_v2[0], d_v2[1], d_v2[2],
                d_a[0], d_a[1], d_a[2],
                gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                gblk.d_ldata, gblk.d_loff, gblk.d_lbase
            );
            cu.launch(ks.pass_a_all, grid_a, 128, 0, &mut pa)?;
            cu.sync()?;
        } else {
            // Tier 2 / Tier 3: super-batched pass_a_all_fp when footprints fit in STAGE_CAP_BYTES,
            // falling back to pass_a_one_fp for huge single footprints (K=3/K=4).
            let mut f_lo = 0usize;
            while f_lo < layout.nf {
                if layout.fp_off_h[h][f_lo] == RG_INVALID_OFF {
                    f_lo += 1;
                    continue;
                }
                let s_f0 = layout.fp_stride[f_lo] as usize;
                let b1_0 = if has_v1 != 0 && layout.fp_off_h[h + 1][f_lo] != RG_INVALID_OFF {
                    blk.len(h + 1) * s_f0
                } else {
                    0
                };
                let b2_0 = if has_v2 != 0 && layout.fp_off_h[h + 2][f_lo] != RG_INVALID_OFF {
                    blk.len(h + 2) * s_f0
                } else {
                    0
                };

                if tier2 && !use_disk_v && b1_0 <= STAGE_CAP_BYTES && b2_0 <= STAGE_CAP_BYTES {
                    // Grow contiguous super-batch [f_lo .. f_hi) fitting STAGE_CAP_BYTES in both v1 and v2
                    let mut v1_start = if b1_0 > 0 { layout.fp_off_h[h + 1][f_lo] as usize } else { usize::MAX };
                    let mut v1_end = if b1_0 > 0 { v1_start + b1_0 } else { 0 };
                    let mut v2_start = if b2_0 > 0 { layout.fp_off_h[h + 2][f_lo] as usize } else { usize::MAX };
                    let mut v2_end = if b2_0 > 0 { v2_start + b2_0 } else { 0 };
                    let mut f_hi = f_lo + 1;
                    while f_hi < layout.nf {
                        let s_f = layout.fp_stride[f_hi] as usize;
                        let mut nv1_s = v1_start;
                        let mut nv1_e = v1_end;
                        if has_v1 != 0 && layout.fp_off_h[h + 1][f_hi] != RG_INVALID_OFF {
                            let o = layout.fp_off_h[h + 1][f_hi] as usize;
                            let e = o + blk.len(h + 1) * s_f;
                            nv1_s = nv1_s.min(o);
                            nv1_e = nv1_e.max(e);
                        }
                        let mut nv2_s = v2_start;
                        let mut nv2_e = v2_end;
                        if has_v2 != 0 && layout.fp_off_h[h + 2][f_hi] != RG_INVALID_OFF {
                            let o = layout.fp_off_h[h + 2][f_hi] as usize;
                            let e = o + blk.len(h + 2) * s_f;
                            nv2_s = nv2_s.min(o);
                            nv2_e = nv2_e.max(e);
                        }
                        let span1 = if nv1_s <= nv1_e { nv1_e - nv1_s } else { 0 };
                        let span2 = if nv2_s <= nv2_e { nv2_e - nv2_s } else { 0 };
                        if span1 > STAGE_CAP_BYTES || span2 > STAGE_CAP_BYTES {
                            break;
                        }
                        v1_start = nv1_s;
                        v1_end = nv1_e;
                        v2_start = nv2_s;
                        v2_end = nv2_e;
                        f_hi += 1;
                    }

                    let span1 = if v1_start <= v1_end { v1_end - v1_start } else { 0 };
                    let span2 = if v2_start <= v2_end { v2_end - v2_start } else { 0 };
                    if d_v1_stage[1] == 0 || stage_cap_1 < STAGE_CAP_BYTES || stage_1_mgd {
                        for c in 0..3 {
                            if d_v1_stage[c] != 0 { cu.free(d_v1_stage[c]); }
                            d_v1_stage[c] = cu.alloc(STAGE_CAP_BYTES)?;
                        }
                        stage_cap_1 = STAGE_CAP_BYTES;
                        stage_1_mgd = false;
                    }
                    if d_v2_stage[1] == 0 || stage_cap_2 < STAGE_CAP_BYTES || stage_2_mgd {
                        for c in 0..3 {
                            if d_v2_stage[c] != 0 { cu.free(d_v2_stage[c]); }
                            d_v2_stage[c] = cu.alloc(STAGE_CAP_BYTES)?;
                        }
                        stage_cap_2 = STAGE_CAP_BYTES;
                        stage_2_mgd = false;
                    }
                    let b_has_v1 = (span1 > 0) as i32;
                    let b_has_v2 = (span2 > 0) as i32;
                    if span1 > 0 {
                        let hv1 = host_v1.as_ref().unwrap();
                        for ch in 0..3 {
                            let sl = hv1.slice_ref(ch, v1_start, span1).unwrap();
                            unsafe {
                                let dst = pinned_stage.add(ch * STAGE_CAP_BYTES);
                                std::ptr::copy_nonoverlapping(sl.as_ptr(), dst, span1);
                                let psl = std::slice::from_raw_parts(dst, span1);
                                cu.upload_async(d_v1_stage[ch], psl, stream)?;
                            }
                        }
                    }
                    if span2 > 0 {
                        let hv2 = host_v2.as_ref().unwrap();
                        for ch in 0..3 {
                            let sl = hv2.slice_ref(ch, v2_start, span2).unwrap();
                            unsafe {
                                let dst = pinned_stage.add((3 + ch) * STAGE_CAP_BYTES);
                                std::ptr::copy_nonoverlapping(sl.as_ptr(), dst, span2);
                                let psl = std::slice::from_raw_parts(dst, span2);
                                cu.upload_async(d_v2_stage[ch], psl, stream)?;
                            }
                        }
                    }
                    stream.sync()?;
                    let chunk_start = layout.fp_chunk_range[f_lo].0;
                    let chunk_count = layout.fp_chunk_range[f_hi - 1].1 - chunk_start;
                    let v1_base_sub = if span1 > 0 { v1_start as u64 } else { 0 };
                    let v2_base_sub = if span2 > 0 { v2_start as u64 } else { 0 };
                    let total_threads = (len_h as u64) * (chunk_count as u64);
                    let grid_a = ((total_threads + 127) / 128) as u32;
                    let h_i = h as i32;
                    let len_u = len_h as u64;
                    let n_i = blk.n as i32;
                    let d_off_h1 = if has_v1 != 0 { gpu_bufs.d_fp_off_h_all[h + 1] } else { gpu_bufs.d_fp_off_h_all[h] };
                    let d_off_h2 = if has_v2 != 0 { gpu_bufs.d_fp_off_h_all[h + 2] } else { gpu_bufs.d_fp_off_h_all[h] };
                    let mut pa = args!(
                        h_i, len_u, len_h1, len_h2,
                        n_i, gblk.m, gblk.hmax1, b_has_v1, b_has_v2,
                        chunk_start, chunk_count, v1_base_sub, v2_base_sub,
                        gpu_bufs.d_chunk_fp, gpu_bufs.d_chunk_off, gpu_bufs.d_chunk_is16,
                        gpu_bufs.d_fp_stride, gpu_bufs.d_fp_off_h_all[h], d_off_h1, d_off_h2,
                        d_v1_stage[0], d_v1_stage[1], d_v1_stage[2],
                        d_v2_stage[0], d_v2_stage[1], d_v2_stage[2],
                        d_a[0], d_a[1], d_a[2],
                        gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                        gblk.d_ldata, gblk.d_loff, gblk.d_lbase
                    );
                    cu.launch(ks.pass_a_all, grid_a, 128, 0, &mut pa)?;
                    cu.sync()?;
                    f_lo = f_hi;
                    continue;
                }

                // Single huge footprint fallback (1 channel at a time, pure VRAM when room allows)
                let f = f_lo;
                f_lo += 1;
                let off_h = layout.fp_off_h[h][f];
                let s_f = layout.fp_stride[f];
                let chunks_f = if s_f >= 16 { s_f / 16 } else if s_f >= 4 { s_f / 4 } else { 1 };
                let f_has_v1 = (has_v1 != 0 && layout.fp_off_h[h + 1][f] != RG_INVALID_OFF) as i32;
                let f_has_v2 = (has_v2 != 0 && layout.fp_off_h[h + 2][f] != RG_INVALID_OFF) as i32;
                let b1 = if f_has_v1 != 0 { blk.len(h + 1) * (s_f as usize) } else { 0 };
                let b2 = if f_has_v2 != 0 { blk.len(h + 2) * (s_f as usize) } else { 0 };

                let vram_avail_for_stage = 6_600_000_000usize.saturating_sub(3 * max_layer_bytes + 400_000_000);
                let need_mgd_1 = (b1 + b2) > vram_avail_for_stage;
                let need_mgd_2 = need_mgd_1;
                if stage_cap_1 < b1 || stage_1_mgd != need_mgd_1 {
                    for p in &mut d_v1_stage {
                        if *p != 0 { cu.free(*p); *p = 0; }
                    }
                    let alloc_sz = b1.max(64);
                    d_v1_stage[0] = if need_mgd_1 { cu.alloc_managed(alloc_sz)? } else { cu.alloc(alloc_sz)? };
                    stage_cap_1 = alloc_sz;
                    stage_1_mgd = need_mgd_1;
                }
                if stage_cap_2 < b2 || stage_2_mgd != need_mgd_2 {
                    for p in &mut d_v2_stage {
                        if *p != 0 { cu.free(*p); *p = 0; }
                    }
                    let alloc_sz = b2.max(64);
                    d_v2_stage[0] = if need_mgd_2 { cu.alloc_managed(alloc_sz)? } else { cu.alloc(alloc_sz)? };
                    stage_cap_2 = alloc_sz;
                    stage_2_mgd = need_mgd_2;
                }
                let zero_ptr = 0u64;
                for ch in 0..3 {
                    if f_has_v1 != 0 {
                        let off1 = layout.fp_off_h[h + 1][f] as usize;
                        let hv1 = host_v1.as_ref().unwrap();
                        if let Some(sl) = hv1.slice_ref(ch, off1, b1) {
                            cu.upload(d_v1_stage[0], sl)?;
                        } else {
                            let v = hv1.read_fp_slice(ch, off1, b1)?;
                            cu.upload(d_v1_stage[0], &v)?;
                        }
                    }
                    if f_has_v2 != 0 {
                        let off2 = layout.fp_off_h[h + 2][f] as usize;
                        let hv2 = host_v2.as_ref().unwrap();
                        if let Some(sl) = hv2.slice_ref(ch, off2, b2) {
                            cu.upload(d_v2_stage[0], sl)?;
                        } else {
                            let v = hv2.read_fp_slice(ch, off2, b2)?;
                            cu.upload(d_v2_stage[0], &v)?;
                        }
                    }
                    let h_i = h as i32;
                    let p_lo = 0u64;
                    let p_hi = len_h as u64;
                    let n_i = blk.n as i32;
                    let num_ch = 1u32;
                    let a0 = d_a[ch] + off_h;
                    let grid_a = (((len_h as u64) * (chunks_f as u64) + 127) / 128) as u32;
                    let mut pa = args!(
                        h_i, p_lo, p_hi,
                        n_i, gblk.m, gblk.hmax1, f_has_v1, f_has_v2,
                        s_f, num_ch,
                        d_v1_stage[0], zero_ptr, zero_ptr,
                        d_v2_stage[0], zero_ptr, zero_ptr,
                        a0, zero_ptr, zero_ptr,
                        gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                        gblk.d_ldata, gblk.d_loff, gblk.d_lbase
                    );
                    cu.launch(ks.pass_a_one, grid_a, 128, 0, &mut pa)?;
                    cu.sync()?;
                }
            }
            cu.sync()?;
        }
        t_pa += tp0.elapsed().as_secs_f64();

        // Save AV_{next} if needed for predecessor unit (includes h == 0!)
        if let Some(ref mut store) = av_store {
            if let Some(h_save_max) = unit.save_av_h_max {
                if h <= h_save_max {
                    cu.sync()?;
                    let lb = layout.layer_bytes_h[h];
                    let mut chs: [Vec<u8>; 3] = [vec![0u8; lb], vec![0u8; lb], vec![0u8; lb]];
                    for c in 0..3 {
                        cu.download(d_a[c], &mut chs[c])?;
                    }
                    store.save_layer(h, chs)?;
                }
            }
        }

        if h == 0 {
            continue;
        }

        // Prepare Next-Rung / Zipper transition for h
        let mut has_next_i = 0i32;
        let mut h_next_i = -1i32;
        let mut next_m_i = 0i32;
        let mut next_hmax1_i = 0i32;
        let (mut nav0, mut nav1, mut nav2) = (0u64, 0u64, 0u64);
        let (mut nht_k, mut nht_v, mut nht_mask) = (0u64, 0u64, 0u64);
        let (mut nfm, mut nstride, mut noff_hnext) = (0u64, 0u64, 0u64);
        let (mut nhs, mut nidx, mut nt, mut npre, mut npoff, mut nw) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);

        if let Some(ref mut nctx) = next_ctx {
            if h >= unit.h_shift {
                let h_next = h - unit.h_shift;
                if h_next <= nctx.layout.fp_off_h.len().saturating_sub(1) && nctx.load_h_next(cu, h_next)? {
                    has_next_i = 1;
                    h_next_i = h_next as i32;
                    nav0 = nctx.d_av[0];
                    nav1 = nctx.d_av[1];
                    nav2 = nctx.d_av[2];
                    nht_k = nctx.gpu.d_ht_keys;
                    nht_v = nctx.gpu.d_ht_vals;
                    nht_mask = nctx.layout.ht_mask;
                    nfm = nctx.gpu.d_fp_fm;
                    nstride = nctx.gpu.d_fp_stride;
                    noff_hnext = nctx.gpu.d_fp_off_h_all[h_next];
                }
            }
        }
        if has_next_i != 0 {
            let nctx = next_ctx.as_ref().unwrap();
            let nk = (0..16).filter(|&i| ((nctx.layout.fp_mask[0] >> i) & 1) != 0).count();
            let ngblk = &blk_cache[&(unit.g_exp, nk)];
            next_m_i = ngblk.m;
            next_hmax1_i = ngblk.hmax1;
            nhs = ngblk.d_hs;
            nidx = ngblk.d_idx;
            nt = ngblk.d_t;
            npre = ngblk.d_pre;
            npoff = ngblk.d_pre_off;
            nw = ngblk.d_w;
        }

        // Prepare AnonTable PML slots (keep 8GB VRAM safe by measuring actual resident working set)
        let tan0 = Instant::now();
        let base_vram = if tier1 {
            9 * max_layer_bytes
        } else {
            3 * max_layer_bytes + 6 * STAGE_CAP_BYTES
        };
        let allow_vram_anon = base_vram + 2_900_000_000 <= 5_900_000_000;
        let anon_slots = select_anon_slots(unit, h, anon, blk_cache, &mut anon_loaders, cu, allow_vram_anon)?;
        let a0_blk = anon_slots[0].blk.unwrap_or(gblk);
        let a1_blk = anon_slots[1].blk.unwrap_or(gblk);
        let mk_slot = |s: &AnonSlotGpu<'_>, ab: &GpuBlkData| RgAnonSlotC {
            u1: s.u1,
            u2: s.u2,
            fm: ab.d_fm,
            lidx: ab.d_lidx,
            symof: ab.d_symof,
            hs: ab.d_hs,
            idx: ab.d_idx,
            t: ab.d_t,
            pre: ab.d_pre,
            pre_off: ab.d_pre_off,
            w: ab.d_w,
            active: s.active,
            g: s.g,
            k: s.k,
            h: s.h_anon,
            nl: s.nl,
            m: s.m,
            hmax1: s.hmax1,
            _pad: 0,
        };
        let anon_ctx_c = RgAnonCtxC {
            slots: [mk_slot(&anon_slots[0], a0_blk), mk_slot(&anon_slots[1], a1_blk)],
            dir_perm_u64,
        };
        let anon_bytes = unsafe {
            std::slice::from_raw_parts(
                (&anon_ctx_c as *const RgAnonCtxC) as *const u8,
                std::mem::size_of::<RgAnonCtxC>(),
            )
        };
        cu.upload(d_anon_ctx, anon_bytes)?;
        t_anon += tan0.elapsed().as_secs_f64();

        // ---- PASS V / EXPORT ----
        let active_arrs = layout.active_arrs_h[h];
        let h_i = h as i32;
        let g_i = unit.g_exp as i32;
        let vm_i = v_mode.kernel_override();

        // In Pass2Export we still compute v0 (needed for h-1, h-2!) PLUS eval_records_at_h on R[h]!
        if unit.emit_records {
        if let SolveGoal::Pass2Export { r_dir, .. } = &goal {
            let r_path = r_dir.join(format!("{}_h{h}.u64", unit.tag));
            if r_path.is_file() {
                let raw = fs::read(&r_path)?;
                let cbs: Vec<u64> = raw
                    .chunks_exact(8)
                    .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
                    .collect();
                if !cbs.is_empty() {
                    let w = export_writer.as_mut().unwrap();
                    for batch in cbs.chunks(rec_batch_cap) {
                        let n_q = batch.len() as u32;
                        cu.upload(d_qcb, batch)?;
                        let grid_r = (n_q + 127) / 128;
                        let mut pr = args!(
                            h_i, n_q,
                            g_i, unit.g_sum, unit.dup_mask,
                            gblk.m, gblk.hmax1,
                            d_qcb, d_qout,
                            gpu_bufs.d_fp_fm, gpu_bufs.d_fp_stride, gpu_bufs.d_fp_off_h_all[h],
                            gpu_bufs.d_ht_keys, gpu_bufs.d_ht_vals, layout.ht_mask,
                            d_a[0], d_a[1], d_a[2],
                            gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                            has_next_i, unit.next_g_sum, unit.next_dup_mask, h_next_i, next_m_i, next_hmax1_i,
                            nav0, nav1, nav2,
                            nht_k, nht_v, nht_mask,
                            nfm, nstride, noff_hnext,
                            nhs, nidx, nt, npre, npoff, nw,
                            d_anon_ctx,
                            d_rl, d_rr, vm_i
                        );
                        cu.launch(ks.eval_rec, grid_r, 128, 0, &mut pr)?;
                        cu.sync()?;
                        let mut packed = vec![0u32; batch.len()];
                        cu.download(d_qout, &mut packed)?;
                        for (&cb, &pk) in batch.iter().zip(&packed) {
                            let cmask4 = ((pk >> 24) & 0xFF) as u8;
                            if cmask4 == 0 {
                                continue;
                            }
                            let q_u8 = (pk & 0xFF) as u8;
                            let v_lo_u8 = ((pk >> 8) & 0xFF) as u8;
                            let v_hi_u8 = ((pk >> 16) & 0xFF) as u8;
                            ensure!(
                                v_lo_u8 <= q_u8 && q_u8 <= v_hi_u8 && (1..=15).contains(&cmask4),
                                "invariant violation cb=0x{cb:016x}: lo={v_lo_u8}, q={q_u8}, hi={v_hi_u8}, cm={cmask4}"
                            );
                            w.write_all(&cb.to_le_bytes())?;
                            w.write_all(&[q_u8, v_lo_u8, v_hi_u8, cmask4])?;
                            if let SolveGoal::Pass2Export { record_count_out, .. } = &mut goal {
                                **record_count_out += 1;
                            }
                        }
                    }
                }
                let _ = fs::remove_file(&r_path);
            }
        }
        }

        // Compute V0[h] (needed for h-1, h-2, or h=1 when saving AV(0)!)
        let write_delta_i = if blunder_file.is_some() { 1i32 } else { 0i32 };
        let need_v0 = h > 1 || unit.save_av_h_max.is_some() || matches!(goal, SolveGoal::Pass1 { v8out_test: Some(_), .. });

        if need_v0 || write_delta_i != 0 {
            let chunk_p_max = (PASS_V_CHUNK_STATES / active_arrs.max(1)).max(1);
            let mut host_v0_chs: [Vec<u8>; 3] = if !tier1 && need_v0 {
                let lb = layout.layer_bytes_h[h];
                [vec![0u8; lb], vec![0u8; lb], vec![0u8; lb]]
            } else {
                [Vec::new(), Vec::new(), Vec::new()]
            };

            let rle_start_off = if let Some(ref f) = blunder_file {
                use std::io::Seek;
                f.try_clone()?.stream_position()?
            } else {
                0
            };

            let mut p_lo = 0usize;
            let mut delta_host_buf = if write_delta_i != 0 {
                vec![0u8; (PASS_V_CHUNK_STATES + 3) / 4]
            } else {
                Vec::new()
            };
            let mut v0_stage_host = if !tier1 && need_v0 {
                vec![0u8; PASS_V_CHUNK_STATES]
            } else {
                Vec::new()
            };

            // For chunked blunder RLE across p_lo..len_h
            let mut rle_writer = blunder_file.as_ref().map(|f| BufWriter::with_capacity(4 * 1024 * 1024, f.try_clone().unwrap()));
            let mut rle_run = 0u64;

            while p_lo < len_h {
                let p_hi = (p_lo + chunk_p_max).min(len_h);
                let np = p_hi - p_lo;
                let n_states = np * active_arrs;
                let grid_v = (((n_states as u64) + 127) / 128) as u32;
                let v0_psliced = if tier1 { 0i32 } else { 1i32 };
                let (v0p0, v0p1, v0p2) = if tier1 {
                    (d_v2[0], d_v2[1], d_v2[2])
                } else {
                    (d_v_stage[0], d_v_stage[1], d_v_stage[2])
                };
                let p_lo_u = p_lo as u64;
                let p_hi_u = p_hi as u64;
                let aa_u = active_arrs as u32;

                let tpv0 = Instant::now();
                if write_delta_i != 0 {
                    let mut pv = args!(
                        h_i, p_lo_u, p_hi_u,
                        g_i, unit.g_sum, unit.dup_mask,
                        gblk.m, gblk.hmax1, aa_u,
                        gpu_bufs.d_active_fp_h[h], gpu_bufs.d_active_local_h[h], gpu_bufs.d_active_alpha_h[h],
                        gpu_bufs.d_fp_fm, gpu_bufs.d_fp_stride, gpu_bufs.d_fp_off_h_all[h],
                        gpu_bufs.d_ht_keys, gpu_bufs.d_ht_vals, layout.ht_mask,
                        d_a[0], d_a[1], d_a[2],
                        v0p0, v0p1, v0p2,
                        v0_psliced, write_delta_i, d_delta,
                        gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                        gblk.d_ldata, gblk.d_loff, gblk.d_lbase,
                        has_next_i, unit.next_g_sum, unit.next_dup_mask, h_next_i, next_m_i, next_hmax1_i,
                        nav0, nav1, nav2,
                        nht_k, nht_v, nht_mask,
                        nfm, nstride, noff_hnext,
                        nhs, nidx, nt, npre, npoff, nw,
                        d_anon_ctx,
                        d_rl, d_rr, vm_i
                    );
                    cu.launch(ks.pass_v, grid_v, 128, 0, &mut pv)?;
                } else {
                    let mut pv = args!(
                        h_i, p_lo_u, p_hi_u,
                        g_i, unit.g_sum, unit.dup_mask,
                        gblk.m, gblk.hmax1, aa_u,
                        gpu_bufs.d_active_fp_h[h], gpu_bufs.d_active_local_h[h], gpu_bufs.d_active_alpha_h[h],
                        gpu_bufs.d_fp_fm, gpu_bufs.d_fp_stride, gpu_bufs.d_fp_off_h_all[h],
                        gpu_bufs.d_ht_keys, gpu_bufs.d_ht_vals, layout.ht_mask,
                        d_a[0], d_a[1], d_a[2],
                        v0p0, v0p1, v0p2,
                        v0_psliced,
                        gblk.d_hs, gblk.d_idx, gblk.d_t, gblk.d_pre, gblk.d_pre_off, gblk.d_w,
                        gblk.d_ldata, gblk.d_loff, gblk.d_lbase,
                        has_next_i, unit.next_g_sum, unit.next_dup_mask, h_next_i, next_m_i, next_hmax1_i,
                        nav0, nav1, nav2,
                        nht_k, nht_v, nht_mask,
                        nfm, nstride, noff_hnext,
                        nhs, nidx, nt, npre, npoff, nw,
                        d_anon_ctx,
                        d_rl, d_rr, vm_i
                    );
                    cu.launch(ks.pass_v_fast, grid_v, 128, 0, &mut pv)?;
                }
                cu.sync()?;
                t_pv += tpv0.elapsed().as_secs_f64();

                if !tier1 && need_v0 {
                    let tsc0 = Instant::now();
                    #[derive(Clone, Copy)]
                    struct SendMutPtr(*mut u8);
                    unsafe impl Send for SendMutPtr {}
                    unsafe impl Sync for SendMutPtr {}

                    let mut arr_offsets = Vec::with_capacity(active_arrs);
                    for arr_idx in 0..active_arrs {
                        let f = layout.active_fp_h[h][arr_idx] as usize;
                        let l_loc = layout.active_local_h[h][arr_idx] as usize;
                        arr_offsets.push((
                            layout.fp_off_h[h][f] as usize + l_loc,
                            layout.fp_stride[f] as usize,
                        ));
                    }
                    for ch in 0..3 {
                        cu.download(d_v_stage[ch], &mut v0_stage_host[..n_states])?;
                        let src = &v0_stage_host[..n_states];
                        let dst_ptr = SendMutPtr(host_v0_chs[ch].as_mut_ptr());
                        src.par_chunks_exact(active_arrs)
                            .enumerate()
                            .for_each(|(pr, row)| {
                                let p = p_lo + pr;
                                let dp = dst_ptr;
                                for (arr_idx, &val) in row.iter().enumerate() {
                                    let (base_off, stride_f) = arr_offsets[arr_idx];
                                    unsafe {
                                        *dp.0.add(base_off + p * stride_f) = val;
                                    }
                                }
                            });
                    }
                    t_scat += tsc0.elapsed().as_secs_f64();
                }

                if write_delta_i != 0 {
                    let tr0 = Instant::now();
                    let packed_bytes = (n_states + 3) / 4;
                    cu.download(d_delta, &mut delta_host_buf[..packed_bytes])?;
                    if let Some(ref mut rw) = rle_writer {
                        let rle_chunk = encode_gap_rle_packed_parallel(
                            &delta_host_buf[..packed_bytes],
                            n_states,
                            &mut rle_run,
                        );
                        rw.write_all(&rle_chunk)?;
                    }
                    t_rle += tr0.elapsed().as_secs_f64();
                }

                p_lo = p_hi;
            }

            if let Some(mut rw) = rle_writer {
                rw.flush()?;
                use std::io::Seek;
                let end_off = rw.stream_position()?;
                blunder_offsets[h] = (rle_start_off, end_off - rle_start_off);
            }

            // Optional test-rung U{h}.bin dump
            if let SolveGoal::Pass1 { v8out_test: Some(v8dir), .. } = &goal {
                let lb = layout.layer_bytes_h[h];
                let ch_idx = match v_mode {
                    VMode::Plus => 0,
                    VMode::Minus => 1,
                    VMode::Both | VMode::Pml => 2,
                };
                if tier1 {
                    let mut buf = vec![0u8; lb];
                    cu.download(d_v2[ch_idx], &mut buf)?;
                    fs::write(v8dir.join(format!("U{h}.bin")), &buf)?;
                } else {
                    fs::write(v8dir.join(format!("U{h}.bin")), &host_v0_chs[ch_idx])?;
                }
            }

            // Rotate V buffers
            if tier1 {
                std::mem::swap(&mut d_v1, &mut d_v2);
            } else {
                if let Some(old_v2) = host_v2.take() {
                    old_v2.delete();
                }
                host_v2 = host_v1.take();
                if h > 1 || unit.save_av_h_max.is_some() {
                    host_v1 = Some(HostLayerBuf::save_from_chunks(
                        use_disk_v,
                        &tmp_v_dir,
                        &unit.tag,
                        h,
                        host_v0_chs,
                    )?);
                }
            }
        }

        done_states += (len_h as u64) * (active_arrs as u64);
        let sec = t0.elapsed().as_secs();
        if sec >= last_log_sec + 15 {
            last_log_sec = sec;
            println!(
                "    h={h:3}, {:5.1}% ({:.2e} st/s, {}s) [pa={:.1} pv={:.1} scat={:.1} rle={:.1}]",
                100.0 * done_states as f64 / total_dp_states.max(1) as f64,
                done_states as f64 / t0.elapsed().as_secs_f64().max(1e-6),
                sec,
                t_pa,
                t_pv,
                t_scat,
                t_rle
            );
        }
    }
    }

    // Cleanup temporary buffers
    if let Some(v) = host_v1.take() { v.delete(); }
    if let Some(v) = host_v2.take() { v.delete(); }
    if tmp_v_dir.is_dir() {
        let _ = fs::remove_dir_all(&tmp_v_dir);
    }
    for p in d_a { if p != 0 { cu.free(p); } }
    for p in d_v1 { if p != 0 { cu.free(p); } }
    for p in d_v2 { if p != 0 { cu.free(p); } }
    for p in d_v_stage { if p != 0 { cu.free(p); } }
    for p in d_v1_stage { if p != 0 { cu.free(p); } }
    for p in d_v2_stage { if p != 0 { cu.free(p); } }
    if d_delta != 0 { cu.free(d_delta); }
    cu.free(d_anon_ctx);
    if d_qcb != 0 { cu.free(d_qcb); }
    if d_qout != 0 { cu.free(d_qout); }
    anon_loaders[0].free_all(cu);
    anon_loaders[1].free_all(cu);
    if let Some(mut w) = export_writer {
        w.flush()?;
    }

    if let SolveGoal::Pass1 { blunder_dir, .. } = &goal {
        if unit.emit_records {
            let mut idx_bytes = Vec::with_capacity((unit.h_cap + 1) * 16);
            for &(off, len) in &blunder_offsets {
                idx_bytes.extend_from_slice(&off.to_le_bytes());
                idx_bytes.extend_from_slice(&len.to_le_bytes());
            }
            fs::write(blunder_dir.join(format!("{}.idx", unit.tag)), &idx_bytes)?;
        }
    }

    let el = t0.elapsed().as_secs_f64();
    println!(
        "    done {} in {:.2}s ({:.2e} st/s) [pa={:.2}s anon={:.2}s pv={:.2}s scat={:.2}s rle={:.2}s]",
        unit.tag,
        el,
        total_dp_states as f64 / el.max(1e-6),
        t_pa,
        t_anon,
        t_pv,
        t_scat,
        t_rle
    );

    Ok(av_store)
}

// ---------------------------------------------------------------------------
// Forward Reachability Pass (m=224 -> 255 + Zippers)
// ---------------------------------------------------------------------------

fn run_forward_reachability(
    units_rev: &[SolveUnit], // backward order (255..224)
    layouts: &[UnitLayout],
    unit_arrs_prio: &[Vec<(u64, u32)>],
    blk_cache: &HashMap<(usize, usize), GpuBlkData>,
    seeds: &SeedPool,
    slide_host: &HashMap<u32, (Vec<u32>, Vec<u32>)>,
    blunder_dir: &Path,
    r_dir: &Path,
) -> Result<()> {
    fs::create_dir_all(r_dir)?;
    let n_units = units_rev.len();
    // Forward order is reverse of units_rev!
    let mut r_buckets: Vec<Vec<Vec<u64>>> = (0..n_units)
        .map(|ui| vec![Vec::new(); units_rev[ui].h_cap + 1])
        .collect();

    // Seed initial m=224 low-h states & prefix-projected seeds, plus all matching seed_boards per unit
    for ui in 0..n_units {
        let u = &units_rev[ui];
        if !u.emit_records {
            continue;
        }
        let layout = &layouts[ui];
        let blk = &blk_cache[&(u.g_exp, u.k)].blk;
        // Exact seed boards matching this unit
        if let Some(bs) = seeds.boards_by_bucket.get(&(u.g_sum, u.dup_mask)) {
            for &cb in bs {
                let (a, _, _, _) = giant_stats_host(cb, u.g_exp);
                if layout.ht_find_host(a).is_some() {
                    let h: usize = (0..16)
                        .map(|i| {
                            let e = ((cb >> (4 * i)) & 0xF) as usize;
                            if e < u.g_exp { hv(e) } else { 0 }
                        })
                        .sum();
                    if h >= 1 && h <= u.h_cap {
                        r_buckets[ui][h].push(cb);
                    }
                }
            }
        }
        // Entry low-h states for lowest rung / carry / k9, PLUS light low-h entry seeds on every kind=0 rung
        // so every rung's solved arrangements are reachable even when entering from outside the previous rung's fibre!
        let is_entry = (u.kind == 0 && ui + 1 == n_units) || u.kind >= 2 || n_units <= 2;
        if is_entry || u.kind == 0 {
            let h_seed_max = if is_entry {
                if u.k <= 4 { 7 } else if u.k <= 6 { 5 } else { 4 }
            } else {
                3
            }
            .min(u.h_cap);
            let p_cap = if is_entry {
                20_000usize
            } else {
                (200_000usize / layout.total_arrs.max(1)).clamp(32, 2000)
            };
            for h in 1..=h_seed_max {
                let len_h = blk.len(h);
                let take_p = len_h.min(p_cap);
                for p in 0..take_p {
                    let c = blk.unrank(h, p);
                    for f in 0..layout.nf {
                        if h > layout.fp_hcap[f] {
                            continue;
                        }
                        let fm = layout.fp_fm[f];
                        for &alpha in &layout.fp_alphas[f] {
                            let b = unsafe { _pdep_u64(c, fm) } | alpha;
                            r_buckets[ui][h].push(canon_board(b));
                        }
                    }
                }
            }
            if u.kind == 3 {
                // Dense low-h seeding (h=1..=10) for top 16 priority waveguide topologies (Canal, Double-Snake, Snake)
                let top16: HashSet<u64> = unit_arrs_prio[ui]
                    .iter()
                    .take(16)
                    .map(|&(a, _)| a)
                    .collect();
                let h_top_max = 10usize.min(u.h_cap);
                for h in 1..=h_top_max {
                    let len_h = blk.len(h);
                    let take_p = len_h.min(6_000usize);
                    for p in 0..take_p {
                        let c = blk.unrank(h, p);
                        for f in 0..layout.nf {
                            if h > layout.fp_hcap[f] {
                                continue;
                            }
                            let fm = layout.fp_fm[f];
                            for &alpha in &layout.fp_alphas[f] {
                                if top16.contains(&canon_arr(alpha)) {
                                    let b = unsafe { _pdep_u64(c, fm) } | alpha;
                                    r_buckets[ui][h].push(canon_board(b));
                                }
                            }
                        }
                    }
                }
            }
            if u.kind == 0 && u.id == 224 {
                for &cb in &seeds.projected_m224 {
                    let (a, _, _, _) = giant_stats_host(cb, u.g_exp);
                    if layout.ht_find_host(a).is_some() {
                        let h: usize = (0..16)
                            .map(|i| {
                                let e = ((cb >> (4 * i)) & 0xF) as usize;
                                if e < u.g_exp { hv(e) } else { 0 }
                            })
                            .sum();
                        if h >= 1 && h <= u.h_cap {
                            r_buckets[ui][h].push(cb);
                        }
                    }
                }
            }
        }
    }

    // Walk forward order (ui = n_units - 1 down to 0)
    for ui in (0..n_units).rev() {
        let u = &units_rev[ui];
        if !u.emit_records {
            continue;
        }
        let layout = &layouts[ui];
        let blk = &blk_cache[&(u.g_exp, u.k)].blk;
        let (rl, rr) = &slide_host[&u.target_exp];
        let idx_path = blunder_dir.join(format!("{}.idx", u.tag));
        let rle_path = blunder_dir.join(format!("{}.rle", u.tag));
        let idx_raw = fs::read(&idx_path)?;
        let rle_file = File::open(&rle_path)?;
        let max_r_per_h = match u.kind {
            0 => {
                if u.id >= 254 {
                    3_500_000usize
                } else if u.id >= 252 {
                    2_500_000usize
                } else if u.id >= 248 {
                    1_500_000usize
                } else if u.id >= 240 {
                    500_000usize
                } else {
                    250_000usize
                }
            }
            1 => {
                if (u.id >> 8) >= 248 {
                    1_000_000usize
                } else {
                    250_000usize
                }
            }
            3 => 3_000_000usize,
            _ => 2_000_000usize,
        };
        let top_core: HashSet<u64> = if u.kind == 3 {
            unit_arrs_prio[ui].iter().take(512).map(|&(a, _)| a).collect()
        } else if u.kind == 0 && u.id >= 248 {
            unit_arrs_prio[ui].iter().take(24).map(|&(a, _)| a).collect()
        } else if u.kind == 1 && (u.id >> 8) >= 248 {
            unit_arrs_prio[ui].iter().take(32).map(|&(a, _)| a).collect()
        } else {
            HashSet::new()
        };
        let top_mid: HashSet<u64> = if (u.kind == 0 && u.id >= 248) || (u.kind == 1 && (u.id >> 8) >= 248) {
            unit_arrs_prio[ui].iter().skip(24).take(72).map(|&(a, _)| a).collect()
        } else {
            HashSet::new()
        };

        let mut unit_kept = 0usize;
        for h in 1..=u.h_cap {
            let mut cur = std::mem::take(&mut r_buckets[ui][h]);
            if cur.is_empty() {
                continue;
            }
            cur.par_sort_unstable();
            cur.dedup();
            if cur.len() > max_r_per_h {
                // Always retain seed boards + top-core priority arrangements (ZERO holes!) FIRST,
                // then top-mid arrangements, then uniform Bresenham sample across remaining exotic arrangements!
                let mut seed_keep: Vec<u64> = Vec::new();
                if let Some(bs) = seeds.boards_by_bucket.get(&(u.g_sum, u.dup_mask)) {
                    for &sb in bs {
                        if cur.binary_search(&sb).is_ok() {
                            seed_keep.push(sb);
                        }
                    }
                }
                let mut trimmed: Vec<u64> = if !top_core.is_empty() {
                    let mut prio_keep: Vec<u64> = cur
                        .par_iter()
                        .copied()
                        .filter(|&cb| {
                            let (a, _, _, _) = giant_stats_host(cb, u.g_exp);
                            top_core.contains(&canon_arr(a))
                        })
                        .collect();
                    if prio_keep.len() >= max_r_per_h {
                        let n_p = prio_keep.len();
                        (0..max_r_per_h)
                            .map(|i| prio_keep[(i as u128 * n_p as u128 / max_r_per_h as u128) as usize])
                            .collect()
                    } else {
                        if !top_mid.is_empty() {
                            let mid_keep: Vec<u64> = cur
                                .par_iter()
                                .copied()
                                .filter(|&cb| {
                                    let (a, _, _, _) = giant_stats_host(cb, u.g_exp);
                                    top_mid.contains(&canon_arr(a))
                                })
                                .collect();
                            let rem_mid = max_r_per_h - prio_keep.len();
                            if mid_keep.len() <= rem_mid {
                                prio_keep.extend(mid_keep);
                            } else {
                                let n_m = mid_keep.len();
                                prio_keep.extend((0..rem_mid).map(|i| mid_keep[(i as u128 * n_m as u128 / rem_mid as u128) as usize]));
                            }
                        }
                        if prio_keep.len() < max_r_per_h {
                            let rem = max_r_per_h - prio_keep.len();
                            let n_cur = cur.len();
                            prio_keep.extend((0..rem).map(|i| cur[(i as u128 * n_cur as u128 / rem as u128) as usize]));
                        }
                        prio_keep
                    }
                } else {
                    let n_cur = cur.len();
                    (0..max_r_per_h)
                        .map(|i| cur[(i as u128 * n_cur as u128 / max_r_per_h as u128) as usize])
                        .collect()
                };
                trimmed.extend(seed_keep);
                trimmed.par_sort_unstable();
                trimmed.dedup();
                cur = trimmed;
            }
            unit_kept += cur.len();

            // Write R_u[h] for Pass 2
            let r_out_path = r_dir.join(format!("{}_h{h}.u64", u.tag));
            {
                let mut w = BufWriter::with_capacity(2 * 1024 * 1024, File::create(&r_out_path)?);
                let bytes = unsafe { std::slice::from_raw_parts(cur.as_ptr() as *const u8, cur.len() * 8) };
                w.write_all(bytes)?;
                w.flush()?;
            }

            // Decode blunders for layer h
            let off_i = h * 16;
            let r_off = u64::from_le_bytes(idx_raw[off_i..off_i + 8].try_into().unwrap());
            let r_len = u64::from_le_bytes(idx_raw[off_i + 8..off_i + 16].try_into().unwrap());
            let blunders: Vec<u64> = if r_len > 0 {
                use std::os::unix::fs::FileExt;
                let mut rle_buf = vec![0u8; r_len as usize];
                rle_file.read_exact_at(&mut rle_buf, r_off)?;
                let total_states = (blk.len(h) as u64) * (layout.active_arrs_h[h] as u64);
                decode_gap_rle(&rle_buf, total_states)
            } else {
                Vec::new()
            };

            let active_arrs = layout.active_arrs_h[h] as u64;
            let next_info = u.next_idx.map(|ni| (&units_rev[ni], &layouts[ni], ni));

            // Expand cur in parallel
            let expansions: Vec<(bool, usize, u64)> = cur
                .par_iter()
                .flat_map_iter(|&cb| {
                    let mut out = Vec::new();
                    let d0 = base_policy_d0(cb);
                    if d0 == 0xFF {
                        return out;
                    }
                    let (a, _, _, _) = giant_stats_host(cb, u.g_exp);
                    let Some((f, l_local, s_inv)) = layout.ht_find_host(a) else {
                        return out;
                    };
                    if h > layout.fp_hcap[f] {
                        return out;
                    }
                    let arr_base = layout.active_fp_base_h[h][f];
                    if arr_base == u32::MAX {
                        return out;
                    }
                    let b_fp = if s_inv == 0 { cb } else { fsym(cb, s_inv) };
                    let c = unsafe { _pext_u64(b_fp, layout.fp_fm[f]) };
                    let p = blk.rank(h, c) as u64;
                    let state_idx = p * active_arrs + (arr_base as u64) + (l_local as u64);
                    let key_lo = state_idx << 2;
                    let pos = blunders.partition_point(|&x| x < key_lo);
                    let d = if pos < blunders.len() && (blunders[pos] >> 2) == state_idx {
                        ((d0 as u64 + (blunders[pos] & 3)) & 3) as usize
                    } else {
                        d0 as usize
                    };

                    let (b2, win) = mv_real_host(cb, d, rl, rr);
                    if win || b2 == cb {
                        return out;
                    }
                    let (a2, gs2, dm2, _) = giant_stats_host(b2, u.g_exp);
                    if gs2 == u.g_sum && dm2 == u.dup_mask {
                        if let Some((f2, _, _)) = layout.ht_find_host(a2) {
                            if h <= layout.fp_hcap[f2] {
                                for j in 0..16 {
                                    if ((b2 >> (4 * j)) & 0xF) == 0 {
                                        if h + 1 <= u.h_cap {
                                            out.push((false, h + 1, canon_board(b2 | (1u64 << (4 * j)))));
                                        }
                                        if h + 2 <= u.h_cap {
                                            out.push((false, h + 2, canon_board(b2 | (2u64 << (4 * j)))));
                                        }
                                    }
                                }
                            }
                        }
                    } else if let Some((nu, nlay, ni)) = next_info {
                        if gs2 == u.next_g_sum && dm2 == u.next_dup_mask && h >= u.h_shift {
                            let hn = h - u.h_shift;
                            if let Some((f2, _, _)) = nlay.ht_find_host(a2) {
                                if hn <= nlay.fp_hcap[f2] {
                                    for j in 0..16 {
                                        if ((b2 >> (4 * j)) & 0xF) == 0 {
                                            if hn + 1 <= nu.h_cap {
                                                out.push((true, (ni << 16) | (hn + 1), canon_board(b2 | (1u64 << (4 * j)))));
                                            }
                                            if hn + 2 <= nu.h_cap {
                                                out.push((true, (ni << 16) | (hn + 2), canon_board(b2 | (2u64 << (4 * j)))));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    out
                })
                .collect();

            for (is_next, target_h, child_cb) in expansions {
                if is_next {
                    let ni = target_h >> 16;
                    let hn = target_h & 0xFFFF;
                    r_buckets[ni][hn].push(child_cb);
                } else {
                    r_buckets[ui][target_h].push(child_cb);
                }
            }
        }
        drop(rle_file);
        let _ = fs::remove_file(&idx_path);
        let _ = fs::remove_file(&rle_path);
        println!("  [Reach] {} -> {} forward-reachable states", u.tag, unit_kept);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Main Driver
// ---------------------------------------------------------------------------

fn run() -> Result<()> {
    let Some(cfg) = parse_cli()? else {
        return Ok(());
    };
    fs::create_dir_all(&cfg.out_dir)
        .with_context(|| format!("creating --out-dir {}", cfg.out_dir.display()))?;

    let t_start = Instant::now();
    let units = build_schedule(&cfg)?;
    ensure!(!units.is_empty(), "empty solve schedule");
    let g_exp_main = units[0].g_exp;
    let target_exp_main = units[0].target_exp;

    let seeds = load_seed_pools(&cfg.seed_boards, g_exp_main)?;
    let mut slide_host: HashMap<u32, (Vec<u32>, Vec<u32>)> = HashMap::new();
    for u in &units {
        slide_host
            .entry(u.target_exp)
            .or_insert_with(|| build_real_slide_tables(u.target_exp));
    }
    let (rl_main, rr_main) = &slide_host[&target_exp_main];
    let dir_perm_u64 = compute_dir_perm_u64(rl_main, rr_main)?;

    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/fibre_rg.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"))
        .replace("#include \"sro_common.cuh\"", include_str!("../../kernels/sro_common.cuh"));
    let compiled = cu.compile(
        &src,
        &["pass_a_all_fp", "pass_a_one_fp", "pass_v_chunked", "pass_v_fast", "eval_records_at_h"],
        &["-diag-suppress=177"],
    )?;
    let ks = Kernels {
        pass_a_all: &compiled[0],
        pass_a_one: &compiled[1],
        pass_v: &compiled[2],
        pass_v_fast: &compiled[3],
        eval_rec: &compiled[4],
    };
    eprintln!(
        "  NVRTC regs/spill: pass_a_all={:?}, pass_a_one={:?}, pass_v={:?}, pass_v_fast={:?}, eval_rec={:?}",
        cu.regs(ks.pass_a_all),
        cu.regs(ks.pass_a_one),
        cu.regs(ks.pass_v),
        cu.regs(ks.pass_v_fast),
        cu.regs(ks.eval_rec)
    );

    let mut slide_dev: HashMap<u32, (DevPtr, DevPtr)> = HashMap::new();
    for (&te, (rl_t, rr_t)) in &slide_host {
        let d_rl_t = cu.alloc(rl_t.len() * 4)?;
        cu.upload(d_rl_t, rl_t)?;
        let d_rr_t = cu.alloc(rr_t.len() * 4)?;
        cu.upload(d_rr_t, rr_t)?;
        slide_dev.insert(te, (d_rl_t, d_rr_t));
    }

    let stream = cu.create_stream()?;
    let pinned_stage = cu.alloc_pinned(6 * STAGE_CAP_BYTES)?;

    let anon = AnonBundle::open(cfg.anon_dir.as_deref())?;

    // Build GPU Blk caches for all required (g, k) pairs + AnonTables
    let mut blk_cache: HashMap<(usize, usize), GpuBlkData> = HashMap::new();
    for u in &units {
        if !blk_cache.contains_key(&(u.g_exp, u.k)) {
            blk_cache.insert((u.g_exp, u.k), GpuBlkData::new(&cu, u.g_exp, u.k)?);
        }
    }
    for &(ga, ka) in anon.tables.keys() {
        if !blk_cache.contains_key(&(ga, ka)) {
            blk_cache.insert((ga, ka), GpuBlkData::new(&cu, ga, ka)?);
        }
    }

    // Build arrangements in forward order (base units -> zippers) so zippers inherit exact cascade transitions!
    let mut unit_arrs_prio: Vec<Vec<(u64, u32)>> = vec![Vec::new(); units.len()];
    let mut extra_seeds_by_unit: Vec<Vec<(u64, u32)>> = vec![Vec::new(); units.len()];
    for ui in (0..units.len()).rev() {
        let u = &units[ui];
        let (rl_u, rr_u) = &slide_host[&u.target_exp];
        let arrs_prio = generate_arrangements(u, &seeds, &extra_seeds_by_unit[ui], rl_u, rr_u);
        if let Some(ni) = u.next_idx {
            if units[ni].dup_mask != 0 {
                let proj = project_arrs_to_next(u, &arrs_prio, &units[ni], rl_u, rr_u);
                extra_seeds_by_unit[ni].extend(proj);
            }
        }
        unit_arrs_prio[ui] = arrs_prio;
    }

    let mut layouts = Vec::with_capacity(units.len());
    let mut all_arr_out_bytes: Vec<u8> = Vec::new();
    for (ui, u) in units.iter().enumerate() {
        let gblk = &blk_cache[&(u.g_exp, u.k)];
        let arrs_prio = &unit_arrs_prio[ui];
        let layout = UnitLayout::build(u, &gblk.blk, &gblk.blk_sym, arrs_prio)?;
        if cfg.arr_out.is_some() && u.emit_records {
            for &(a, _) in arrs_prio {
                all_arr_out_bytes.extend_from_slice(&a.to_le_bytes());
            }
        }
        layouts.push(layout);
    }
    if cfg.dry_run {
        let mut sum_dp = 0u64;
        for (ui, u) in units.iter().enumerate() {
            let blk = &blk_cache[&(u.g_exp, u.k)].blk;
            let lay = &layouts[ui];
            let max_b = lay.layer_bytes_h.iter().copied().max().unwrap_or(0);
            let tier = if 9 * max_b <= MAX_VRAM_ALL_BYTES {
                "T1-VRAM"
            } else if 3 * max_b <= MAX_VRAM_A_BYTES {
                "T2-VRAMA"
            } else {
                "T3-MGD"
            };
            let dp: u64 = (1..=u.h_cap)
                .map(|h| (blk.len(h) as u64) * (lay.active_arrs_h[h] as u64))
                .sum();
            sum_dp += dp;
            println!(
                "  {:<12} K={} h_cap={:3} arrs={:4} max_layer={:7.2}MB DP={:7.2}B {}",
                u.tag,
                u.k,
                u.h_cap,
                lay.total_arrs,
                max_b as f64 / 1e6,
                dp as f64 / 1e9,
                tier
            );
        }
        println!("TOTAL 66-UNIT DP: {:.3}T states", sum_dp as f64 / 1e12);
        return Ok(());
    }
    if let Some(ref arr_out_path) = cfg.arr_out {
        fs::write(arr_out_path, &all_arr_out_bytes)?;
    }

    // Check fast path: test-rung with --dump-all or single small unit
    let blunder_dir = cfg.out_dir.join("tmp_blunders");
    let r_dir = cfg.out_dir.join("tmp_reach");

    // Pass 1: Backward solve (units in order) -> writes blunder RLE + AV_{next}
    let mut av_pool: HashMap<usize, NextAvContext> = HashMap::new();
    for ui in 0..units.len() {
        let u = &units[ui];
        let mut next_ctx = u.next_idx.and_then(|ni| av_pool.remove(&ni));
        let gpu_bufs = GpuUnitBuffers::upload(&cu, &layouts[ui], u.h_cap)?;

        let (d_rl_u, d_rr_u) = slide_dev[&u.target_exp];
        // In Pass1, if test-rung --dump-all and single unit, skip Pass2 by writing records directly?
        // Actually Pass1 + ForwardReach + Pass2 for small test-rung takes < 0.2s, OR --dump-all writes ALL states in R_dir!
        let av_opt = solve_unit(
            &cu,
            &stream,
            pinned_stage,
            &ks,
            u,
            &layouts[ui],
            &gpu_bufs,
            &blk_cache,
            &anon,
            d_rl_u,
            d_rr_u,
            dir_perm_u64,
            cfg.v_mode,
            next_ctx.as_mut(),
            SolveGoal::Pass1 {
                blunder_dir: &blunder_dir,
                v8out_test: cfg.v8out_test.as_deref(),
                out_dir: &cfg.out_dir,
            },
        )?;
        if let Some(nc) = next_ctx {
            nc.free(&cu);
        }
        if let Some(av_store) = av_opt {
            av_pool.insert(
                ui,
                NextAvContext {
                    layout: layouts[ui].clone(),
                    gpu: gpu_bufs,
                    av_store,
                    d_av: [0; 3],
                    cap_av: 0,
                    av_managed: false,
                    loaded_h: None,
                },
            );
        } else {
            gpu_bufs.free(&cu);
        }
    }
    for (_, nc) in av_pool.drain() {
        nc.free(&cu);
    }

    // Forward Reachability Pass (or dump-all in test-rung)
    if cfg.dump_all && cfg.mode == SolveMode::TestRung {
        fs::create_dir_all(&r_dir)?;
        for (ui, u) in units.iter().enumerate() {
            let gblk = &blk_cache[&(u.g_exp, u.k)];
            let layout = &layouts[ui];
            for h in 1..=u.h_cap {
                let len_h = gblk.blk.len(h);
                let mut cbs = Vec::with_capacity(len_h * layout.active_arrs_h[h]);
                for p in 0..len_h {
                    let c = gblk.blk.unrank(h, p);
                    for arr_idx in 0..layout.active_arrs_h[h] {
                        let f = layout.active_fp_h[h][arr_idx] as usize;
                        let alpha = layout.active_alpha_h[h][arr_idx];
                        let b = unsafe { _pdep_u64(c, layout.fp_fm[f]) } | alpha;
                        cbs.push(canon_board(b));
                    }
                }
                cbs.sort_unstable();
                cbs.dedup();
                let bytes = unsafe { std::slice::from_raw_parts(cbs.as_ptr() as *const u8, cbs.len() * 8) };
                fs::write(r_dir.join(format!("{}_h{h}.u64", u.tag)), bytes)?;
            }
        }
        let _ = fs::remove_dir_all(&blunder_dir);
    } else {
        run_forward_reachability(&units, &layouts, &unit_arrs_prio, &blk_cache, &seeds, &slide_host, &blunder_dir, &r_dir)?;
        let _ = fs::remove_dir_all(&blunder_dir);
    }

    // Pass 2: Backward Solve & RungRecord Export
    let mut record_counts = vec![0u64; units.len()];
    let mut av_pool2: HashMap<usize, NextAvContext> = HashMap::new();
    for ui in 0..units.len() {
        let u = &units[ui];
        let mut next_ctx = u.next_idx.and_then(|ni| av_pool2.remove(&ni));
        let gpu_bufs = GpuUnitBuffers::upload(&cu, &layouts[ui], u.h_cap)?;
        let out_bin = cfg.out_dir.join(&u.file_name);
        let mut rec_cnt = 0u64;
        let (d_rl_u, d_rr_u) = slide_dev[&u.target_exp];

        let av_opt = solve_unit(
            &cu,
            &stream,
            pinned_stage,
            &ks,
            u,
            &layouts[ui],
            &gpu_bufs,
            &blk_cache,
            &anon,
            d_rl_u,
            d_rr_u,
            dir_perm_u64,
            cfg.v_mode,
            next_ctx.as_mut(),
            SolveGoal::Pass2Export {
                r_dir: &r_dir,
                out_bin_path: &out_bin,
                out_dir: &cfg.out_dir,
                record_count_out: &mut rec_cnt,
            },
        )?;
        record_counts[ui] = rec_cnt;
        if let Some(nc) = next_ctx {
            nc.free(&cu);
        }
        if let Some(av_store) = av_opt {
            av_pool2.insert(
                ui,
                NextAvContext {
                    layout: layouts[ui].clone(),
                    gpu: gpu_bufs,
                    av_store,
                    d_av: [0; 3],
                    cap_av: 0,
                    av_managed: false,
                    loaded_h: None,
                },
            );
        } else {
            gpu_bufs.free(&cu);
        }
    }
    for (_, nc) in av_pool2.drain() {
        nc.free(&cu);
    }
    let _ = fs::remove_dir_all(&r_dir);

    // Emit manifest.txt atomically
    let mode_str = match cfg.mode {
        SolveMode::Mode32k => "32k",
        SolveMode::Carry => "carry",
        SolveMode::K9 => "k9",
        SolveMode::TestRung => "test-rung",
    };
    let mut man = format!(
        "version=1\nmode={mode_str}\ng_exp={g_exp_main}\ntarget_exp={target_exp_main}\nrecord_bytes={RECORD_BYTES}\n"
    );
    let mut emitted_entries = 0usize;
    for (ui, u) in units.iter().enumerate().rev() {
        if !u.emit_records {
            continue;
        }
        emitted_entries += 1;
        man.push_str(&format!(
            "entry kind={} id={} g_exp={} k_req={} h_cap={} num_arr={} num_records={} file={}\n",
            u.kind,
            u.id,
            u.g_exp,
            u.k,
            u.h_cap,
            layouts[ui].total_arrs,
            record_counts[ui],
            u.file_name
        ));
    }
    let tmp_man = cfg.out_dir.join("manifest.txt.tmp");
    let fin_man = cfg.out_dir.join("manifest.txt");
    fs::write(&tmp_man, man)?;
    fs::rename(&tmp_man, &fin_man)?;

    cu.free_pinned(pinned_stage);
    for (_, (d_rl_t, d_rr_t)) in slide_dev {
        cu.free(d_rl_t);
        cu.free(d_rr_t);
    }

    let total_recs: u64 = record_counts.iter().sum();
    println!(
        "fibre_rg COMPLETE: {} entries, {} records ({:.2} MB) in {:.1}s -> {}",
        emitted_entries,
        total_recs,
        (total_recs as f64 * RECORD_BYTES as f64) / 1e6,
        t_start.elapsed().as_secs_f64(),
        cfg.out_dir.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fibre_rg error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
