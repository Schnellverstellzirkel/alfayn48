//! pack_syndrome: Fast Parallel Cache-Friendly 64-Wide Banded-Ribbon GF(2) Compiler
//! and VHT2 Frontier Table Builder (M2C / M3 / M4).
//!
//! Reads `manifest.txt` + 12-byte `RungRecord` `.bin` files emitted by `fibre_rg` and
//! compiles them into 64-byte-aligned `SROB` (`.sro`) bundles and optional `VHT2` (`.vht2`)
//! frontier value tables with 100% verified exact move recall.

use anyhow::{bail, ensure, Context, Result};
use g2048::blkt::hv;
use g2048::sro::{
    base_policy_d0, canon_board, eval_afterstate_d0_i64, lookup_sro1_canon, mix64,
    move_board_alu, ribbon_coef, ribbon_query_u8, ribbon_start_row, sro_tag5, Sro1Chunk,
    SrobBundle, Vht2Builder,
};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const RECORD_BYTES: usize = 12;

#[derive(Clone, Debug)]
struct CliConfig {
    rungs_dir: PathBuf,
    sro_out: PathBuf,
    vht2_out: Option<PathBuf>,
    vht2_slots: Option<usize>,
    vht2_seed_boards: Vec<PathBuf>,
    kinds_filter: Option<HashSet<u32>>,
    overhead: f64,
    verify: bool,
    vht2_max_load: f64,
    vht2_max_gap: u8,
    vht2_only: bool,
    extra_rungs_dir: Option<PathBuf>,
}

fn print_help() {
    println!(
        "pack_syndrome — Parallel Banded-Ribbon GF(2) SROB & VHT2 Compiler\n\
         \n\
         USAGE:\n\
           pack_syndrome --rungs <DIR> --out <FILE.sro> [OPTIONS]\n\
         \n\
         OPTIONS:\n\
           --rungs, --rungs-dir, --in, --input, --dir <DIR>   Input directory with manifest.txt + *.bin\n\
           --out, --sro, --output, -o <FILE>                  Output SROB bundle path (.sro)\n\
           --vht2-out, --vht2 <FILE>                          Optional output VHT2 frontier table (.vht2)\n\
           --vht2-slots <POW2>                                VHT2 slot count (default: auto up to 2^27)\n\
           --vht2-seed-boards <CSV>                           Optional .u64 files prioritized in VHT2\n\
           --kinds <CSV>                                      Optional comma-separated kind filter (0..3)\n\
           --overhead <F64>                                   Starting Ribbon slack (default: 1.03)\n\
           --no-verify                                        Skip 100% post-pack exact recall check\n\
           -h, --help                                         Print this help and exit"
    );
}

fn parse_cli() -> Result<Option<CliConfig>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for a in &args {
        if a == "--help" || a == "-h" {
            print_help();
            return Ok(None);
        }
    }
    if args.is_empty() {
        bail!("missing required --rungs <DIR> and --out <FILE.sro> (use --help)");
    }

    let mut rungs_dir: Option<PathBuf> = None;
    let mut sro_out: Option<PathBuf> = None;
    let mut vht2_out: Option<PathBuf> = None;
    let mut vht2_slots: Option<usize> = None;
    let mut vht2_seed_boards: Vec<PathBuf> = Vec::new();
    let mut kinds_filter: Option<HashSet<u32>> = None;
    let mut overhead: f64 = 1.03;
    let mut verify = true;
    let mut vht2_max_load: f64 = 0.62;
    let mut vht2_max_gap: u8 = 255;
    let mut vht2_only = false;
    let mut extra_rungs_dir: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_val = |idx: usize| -> Result<&str> {
            args.get(idx + 1)
                .map(|s| s.as_str())
                .with_context(|| format!("missing value for {flag}"))
        };
        match flag {
            "--rungs" | "--rungs-dir" | "--in" | "--input" | "--dir" => {
                rungs_dir = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            "--out" | "--sro" | "--output" | "-o" => {
                sro_out = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            "--vht2-out" | "--vht2" => {
                vht2_out = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            "--vht2-slots" => {
                let s: usize = next_val(i)?.parse().context("invalid --vht2-slots")?;
                ensure!(s >= 1 && s.is_power_of_two(), "--vht2-slots must be a power of 2 >= 1");
                vht2_slots = Some(s);
                i += 2;
            }
            "--vht2-seed-boards" => {
                for tok in next_val(i)?.split(',') {
                    let t = tok.trim();
                    if !t.is_empty() {
                        let p = PathBuf::from(t);
                        ensure!(p.is_file(), "--vht2-seed-boards file not found: {}", p.display());
                        vht2_seed_boards.push(p);
                    }
                }
                i += 2;
            }
            "--kinds" => {
                let mut set = HashSet::new();
                for tok in next_val(i)?.split(',') {
                    let k: u32 = tok.trim().parse().context("invalid kind in --kinds")?;
                    ensure!(k <= 3, "kind {k} out of 0..=3");
                    set.insert(k);
                }
                ensure!(!set.is_empty(), "empty --kinds");
                kinds_filter = Some(set);
                i += 2;
            }
            "--overhead" => {
                overhead = next_val(i)?.parse().context("invalid --overhead")?;
                ensure!(overhead.is_finite() && overhead >= 1.005 && overhead <= 4.0, "invalid --overhead {overhead}");
                i += 2;
            }
            "--no-verify" => {
                verify = false;
                i += 1;
            }
            "--vht2-only" => {
                vht2_only = true;
                i += 1;
            }
            "--vht2-max-load" => {
                vht2_max_load = next_val(i)?.parse().context("invalid --vht2-max-load")?;
                ensure!(vht2_max_load > 0.1 && vht2_max_load <= 0.90, "invalid --vht2-max-load");
                i += 2;
            }
            "--vht2-max-gap" => {
                vht2_max_gap = next_val(i)?.parse().context("invalid --vht2-max-gap")?;
                i += 2;
            }
            "--extra-rungs" => {
                extra_rungs_dir = Some(PathBuf::from(next_val(i)?));
                i += 2;
            }
            other if !other.starts_with('-') => {
                if rungs_dir.is_none() {
                    rungs_dir = Some(PathBuf::from(other));
                } else if sro_out.is_none() {
                    sro_out = Some(PathBuf::from(other));
                } else {
                    bail!("unexpected extra positional parameter: '{other}'");
                }
                i += 1;
            }
            other => {
                bail!("unsupported flag: '{other}'");
            }
        }
    }

    let rungs_dir = rungs_dir.context("missing input directory (--rungs <DIR>)")?;
    ensure!(rungs_dir.is_dir(), "input rungs directory does not exist: {}", rungs_dir.display());
    let sro_out = if vht2_only {
        sro_out.unwrap_or_else(|| PathBuf::from("/dev/null"))
    } else {
        sro_out.context("missing output .sro path (--out <FILE.sro>)")?
    };

    Ok(Some(CliConfig {
        rungs_dir,
        sro_out,
        vht2_out,
        vht2_slots,
        vht2_seed_boards,
        kinds_filter,
        overhead,
        verify,
        vht2_max_load,
        vht2_max_gap,
        vht2_only,
        extra_rungs_dir,
    }))
}

#[derive(Clone, Debug)]
struct ManifestEntry {
    kind: u32,
    id: u32,
    g_exp: u32,
    k_req: u32,
    h_cap: usize,
    num_arr: usize,
    num_records: u64,
    file: String,
}

fn parse_manifest(dir: &Path) -> Result<Vec<ManifestEntry>> {
    let man_path = dir.join("manifest.txt");
    let text = fs::read_to_string(&man_path)
        .with_context(|| format!("reading manifest {}", man_path.display()))?;
    let mut version = None;
    let mut record_bytes = None;
    let mut entries = Vec::new();

    for (ln_no, raw_ln) in text.lines().enumerate() {
        let ln = raw_ln.trim();
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        if let Some(rest) = ln.strip_prefix("entry ") {
            let mut kv: HashMap<&str, &str> = HashMap::new();
            for tok in rest.split_whitespace() {
                if let Some((k, v)) = tok.split_once('=') {
                    kv.insert(k, v);
                }
            }
            let get = |k: &str| -> Result<&str> {
                kv.get(k)
                    .copied()
                    .with_context(|| format!("manifest line {}: missing '{k}'", ln_no + 1))
            };
            let ent = ManifestEntry {
                kind: get("kind")?.parse()?,
                id: get("id")?.parse()?,
                g_exp: get("g_exp")?.parse()?,
                k_req: get("k_req")?.parse()?,
                h_cap: get("h_cap")?.parse()?,
                num_arr: get("num_arr")?.parse()?,
                num_records: get("num_records")?.parse()?,
                file: get("file")?.to_string(),
            };
            ensure!(ent.kind <= 3, "manifest invalid kind={}", ent.kind);
            ensure!(ent.g_exp == 6 || ent.g_exp == 7, "manifest invalid g_exp={}", ent.g_exp);
            ensure!((1..=9).contains(&ent.k_req), "manifest invalid k_req={}", ent.k_req);
            entries.push(ent);
        } else if let Some((k, v)) = ln.split_once('=') {
            match k.trim() {
                "version" => version = Some(v.trim().parse::<u32>()?),
                "record_bytes" => record_bytes = Some(v.trim().parse::<usize>()?),
                _ => {}
            }
        }
    }
    ensure!(version == Some(1), "manifest version must be 1, got {:?}", version);
    ensure!(
        record_bytes == Some(RECORD_BYTES),
        "manifest record_bytes must be {RECORD_BYTES}, got {:?}",
        record_bytes
    );
    ensure!(!entries.is_empty(), "manifest contains 0 entries");
    Ok(entries)
}

#[derive(Clone, Copy)]
struct RungRec {
    cb: u64,
    q_u8: u8,
    v_lo_u8: u8,
    v_hi_u8: u8,
    cmask4: u8,
}

fn read_rung_records(path: &Path, expected_records: u64) -> Result<Vec<RungRec>> {
    let meta = fs::metadata(path).with_context(|| format!("stat {}", path.display()))?;
    let expected_bytes = expected_records
        .checked_mul(RECORD_BYTES as u64)
        .context("record byte size overflow")?;
    ensure!(
        meta.len() == expected_bytes,
        "{}: file size {} != expected {} ({} records)",
        path.display(),
        meta.len(),
        expected_bytes,
        expected_records
    );
    if expected_records == 0 {
        return Ok(Vec::new());
    }
    let mut buf = vec![0u8; expected_bytes as usize];
    let mut f = File::open(path)?;
    f.read_exact(&mut buf)?;

    let recs: Vec<RungRec> = buf
        .par_chunks_exact(RECORD_BYTES)
        .map(|c| RungRec {
            cb: u64::from_le_bytes(c[0..8].try_into().unwrap()),
            q_u8: c[8],
            v_lo_u8: c[9],
            v_hi_u8: c[10],
            cmask4: c[11],
        })
        .collect();
    Ok(recs)
}

fn dedup_records(mut recs: Vec<RungRec>) -> Result<Vec<RungRec>> {
    if recs.is_empty() {
        return Ok(recs);
    }
    recs.par_sort_unstable_by_key(|r| r.cb);
    let mut out: Vec<RungRec> = Vec::with_capacity(recs.len());
    for r in recs {
        ensure!(
            (1..=15).contains(&r.cmask4) && r.v_lo_u8 <= r.q_u8 && r.q_u8 <= r.v_hi_u8,
            "corrupt RungRecord cb=0x{:016x} q={} lo={} hi={} cm={}",
            r.cb,
            r.q_u8,
            r.v_lo_u8,
            r.v_hi_u8,
            r.cmask4
        );
        if let Some(last) = out.last_mut() {
            if last.cb == r.cb {
                let inter = last.cmask4 & r.cmask4;
                if inter != 0 {
                    last.cmask4 = inter;
                } else if r.q_u8 > last.q_u8 {
                    last.cmask4 = r.cmask4;
                }
                if r.q_u8 > last.q_u8 {
                    last.q_u8 = r.q_u8;
                }
                last.v_lo_u8 = last.v_lo_u8.max(r.v_lo_u8);
                last.v_hi_u8 = last.v_hi_u8.min(r.v_hi_u8).max(last.q_u8);
                continue;
            }
        }
        out.push(r);
    }
    Ok(out)
}

#[inline]
fn pick_best_opt_dir(cb: u64, cmask4: u8) -> u8 {
    if cmask4.count_ones() == 1 {
        return cmask4.trailing_zeros() as u8;
    }
    let mut best_d = cmask4.trailing_zeros() as u8;
    let mut best_v = i64::MIN;
    for d in 0..4u8 {
        if ((cmask4 >> d) & 1) == 0 {
            continue;
        }
        let (nb, sc) = move_board_alu(cb, d);
        if nb == cb {
            continue;
        }
        let v = eval_afterstate_d0_i64(nb, sc);
        if v > best_v {
            best_v = v;
            best_d = d;
        }
    }
    best_d
}

/// Cache-friendly bucket-sorted 64-wide Banded-Ribbon GF(2) solver.
/// Parallelizes equation generation, bucketing, and bit-packing; keeps Gaussian elimination L2-resident!
fn solve_ribbon_fast(
    entries: &[(u64, u8)],
    l_blocks: u64,
    seed: u64,
    bits: usize,
) -> Result<Option<Vec<u64>>> {
    ensure!((1..=8).contains(&bits), "Ribbon bits out of range");
    if l_blocks == 0 {
        ensure!(entries.is_empty(), "l_blocks=0 with non-empty entries");
        return Ok(Some(Vec::new()));
    }
    let m_rows = usize::try_from(l_blocks.checked_mul(64).context("m_rows overflow")?)?;
    let val_mask = ((1u16 << bits) - 1) as u8;

    #[derive(Clone, Copy)]
    struct EqRow {
        start: u32,
        rhs: u8,
        coef: u64,
    }

    let n = entries.len();
    let n_buckets: usize = if m_rows >= 262_144 {
        512
    } else if m_rows >= 32_768 {
        64
    } else {
        1
    };

    let mut pivot_c = vec![0u64; m_rows]; // 0 == unoccupied (since bit 0 is always 1 when occupied!)
    let mut pivot_rhs = vec![0u8; m_rows];

    if n_buckets == 1 {
        for &(cb, val) in entries {
            let mut col = ribbon_start_row(cb, seed, l_blocks) as usize;
            let mut mask = ribbon_coef(cb, seed);
            let mut rhs = val & val_mask;
            loop {
                let pc = pivot_c[col];
                if pc == 0 {
                    pivot_c[col] = mask;
                    pivot_rhs[col] = rhs;
                    break;
                }
                mask ^= pc;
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
    } else {
        // Compute (start, coef, rhs) in parallel and partition into sequential start_row buckets
        let chunk_sz = (n / rayon::current_num_threads().max(1) / 4).max(16_384);
        let local_buckets: Vec<Vec<Vec<EqRow>>> = entries
            .par_chunks(chunk_sz)
            .map(|ch| {
                let mut bkts: Vec<Vec<EqRow>> = (0..n_buckets).map(|_| Vec::new()).collect();
                for &(cb, val) in ch {
                    let s = ribbon_start_row(cb, seed, l_blocks) as usize;
                    let bi = ((s as u128 * n_buckets as u128) / m_rows as u128) as usize;
                    let bi = bi.min(n_buckets - 1);
                    bkts[bi].push(EqRow {
                        start: s as u32,
                        rhs: val & val_mask,
                        coef: ribbon_coef(cb, seed),
                    });
                }
                bkts
            })
            .collect();

        // Sequential L2-cache-hot Gaussian elimination bucket by bucket
        for bi in 0..n_buckets {
            for chunk_bkts in &local_buckets {
                for row in &chunk_bkts[bi] {
                    let mut col = row.start as usize;
                    let mut mask = row.coef;
                    let mut rhs = row.rhs;
                    loop {
                        let pc = unsafe { *pivot_c.get_unchecked(col) };
                        if pc == 0 {
                            unsafe {
                                *pivot_c.get_unchecked_mut(col) = mask;
                                *pivot_rhs.get_unchecked_mut(col) = rhs;
                            }
                            break;
                        }
                        mask ^= pc;
                        rhs ^= unsafe { *pivot_rhs.get_unchecked(col) };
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
            }
        }
    }

    // Back-substitution (linear reverse pass; cache-sequential!)
    let mut sol = vec![0u8; m_rows];
    for col in (0..m_rows).rev() {
        let pc = unsafe { *pivot_c.get_unchecked(col) };
        if pc == 0 {
            continue;
        }
        let mut acc = unsafe { *pivot_rhs.get_unchecked(col) };
        let mut rest = pc >> 1;
        let mut off = 1usize;
        while rest != 0 {
            let tz = rest.trailing_zeros() as usize;
            off += tz;
            acc ^= unsafe { *sol.get_unchecked(col + off) };
            rest >>= tz + 1;
            off += 1;
        }
        unsafe {
            *sol.get_unchecked_mut(col) = acc;
        }
    }

    // Parallel bit-plane packing into interleaved words[blk * bits + bit]
    let n_blks = l_blocks as usize;
    let mut words = vec![0u64; n_blks * bits];
    words
        .par_chunks_exact_mut(bits)
        .enumerate()
        .for_each(|(blk, dst)| {
            let base = blk * 64;
            let s_blk = &sol[base..base + 64];
            for bit in 0..bits {
                let mut w = 0u64;
                for j in 0..64 {
                    if ((s_blk[j] >> bit) & 1) != 0 {
                        w |= 1u64 << j;
                    }
                }
                dst[bit] = w;
            }
        });

    Ok(Some(words))
}

fn compile_sro1_fast(
    rung_id: u32,
    recs: &[RungRec],
    base_overhead: f64,
    verify: bool,
) -> Result<(Sro1Chunk, usize, usize)> {
    // Classify blunders vs non-blunders in parallel
    let classified: Vec<(bool, u64, u8)> = recs
        .par_iter()
        .filter_map(|r| {
            let d0 = base_policy_d0(r.cb);
            if d0 == 0xFF {
                return None;
            }
            if ((r.cmask4 >> d0) & 1) != 0 {
                Some((false, r.cb, 0u8))
            } else {
                let best_cd = pick_best_opt_dir(r.cb, r.cmask4);
                let delta = best_cd.wrapping_sub(d0) & 3;
                Some((true, r.cb, delta))
            }
        })
        .collect();

    let mut blunders: Vec<(u64, u8)> = Vec::new();
    let mut non_blunders: Vec<u64> = Vec::new();
    for (is_b, cb, delta) in classified {
        if is_b {
            blunders.push((cb, delta));
        } else {
            non_blunders.push(cb);
        }
    }

    let n_blunders = blunders.len();
    let choose_blocks = |n_eq: usize| -> u64 {
        if n_eq == 0 {
            return 1; // keep >= 1 block for non-empty chunk structure
        }
        let ov = if n_eq >= 50_000 {
            base_overhead
        } else if n_eq >= 1_000 {
            base_overhead.max(1.08)
        } else {
            base_overhead.max(1.25)
        };
        let rows = ((n_eq as f64) * ov).ceil() as u64;
        ((rows + 63) / 64).max(1)
    };

    // Level 1: F1 5-bit tag filter on blunders
    let mut l1_blocks = choose_blocks(n_blunders);
    let mut seed_l1 = 0x1234_5678_9ABC_DEF0u64 ^ (rung_id as u64);
    let mut f1_words: Option<Vec<u64>> = None;

    for attempt in 0..128u64 {
        let s1 = mix64(seed_l1.wrapping_add(attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let f1_items: Vec<(u64, u8)> = blunders
            .par_iter()
            .map(|&(cb, _)| (cb, sro_tag5(cb, s1)))
            .collect();
        if let Some(w) = solve_ribbon_fast(&f1_items, l1_blocks, s1, 5)? {
            seed_l1 = s1;
            f1_words = Some(w);
            break;
        }
        if attempt % 4 == 3 {
            l1_blocks += (l1_blocks / 50).max(1);
        }
    }
    let f1_words = f1_words.with_context(|| format!("failed to solve F1 Ribbon for id={rung_id}"))?;

    // Parallel false-positive scan over non_blunders
    let fps: Vec<(u64, u8)> = non_blunders
        .par_iter()
        .filter_map(|&cb| {
            if ribbon_query_u8(cb, seed_l1, l1_blocks, &f1_words, 5) == sro_tag5(cb, seed_l1) {
                Some((cb, 0u8))
            } else {
                None
            }
        })
        .collect();
    let n_fp = fps.len();

    let mut r2_items = Vec::with_capacity(n_blunders + n_fp);
    r2_items.extend_from_slice(&blunders);
    r2_items.extend_from_slice(&fps);

    // Level 2: R2 2-bit cyclic delta on blunders U F1-false-positives
    let mut l2_blocks = choose_blocks(r2_items.len()).max(l1_blocks);
    let mut seed_l2 = 0xFEDC_BA98_7654_3210u64 ^ (rung_id as u64);
    let mut r2_words: Option<Vec<u64>> = None;

    for attempt in 0..128u64 {
        let s2 = mix64(seed_l2.wrapping_add(attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        if let Some(w) = solve_ribbon_fast(&r2_items, l2_blocks, s2, 2)? {
            seed_l2 = s2;
            r2_words = Some(w);
            break;
        }
        if attempt % 4 == 3 {
            l2_blocks += (l2_blocks / 50).max(1);
        }
    }
    let r2_words = r2_words.with_context(|| format!("failed to solve R2 Ribbon for id={rung_id}"))?;

    let chunk = Sro1Chunk::new(
        rung_id,
        l1_blocks,
        l2_blocks,
        seed_l1,
        seed_l2,
        f1_words,
        r2_words,
    )?;

    if verify && !recs.is_empty() {
        let n_bad: usize = recs
            .par_iter()
            .filter(|r| {
                let d0 = base_policy_d0(r.cb);
                if d0 == 0xFF {
                    return false;
                }
                let got = lookup_sro1_canon(r.cb, &chunk);
                got >= 4 || ((r.cmask4 >> got) & 1) == 0
            })
            .count();
        ensure!(
            n_bad == 0,
            "SRO1 verification FAILED for id={rung_id}: {n_bad}/{} mismatches!",
            recs.len()
        );
    }

    Ok((chunk, n_blunders, n_fp))
}

#[inline]
fn small_h_of(cb: u64, g_exp: u32) -> u16 {
    let mut h = 0usize;
    for i in 0..16 {
        let e = ((cb >> (4 * i)) & 0xF) as u32;
        if e < g_exp {
            h += hv(e as usize);
        }
    }
    h as u16
}

#[derive(Clone, Copy)]
struct Vht2Cand {
    cb: u64,
    q_u8: u8,
    cmask4: u8,
    tier: u8,
    h: u16,
}

fn load_seed_cb_set(paths: &[PathBuf]) -> Result<HashSet<u64>> {
    let mut set = HashSet::new();
    for p in paths {
        let raw = fs::read(p).with_context(|| format!("reading vht2 seed boards {}", p.display()))?;
        for ch in raw.chunks_exact(8) {
            let b = u64::from_le_bytes(ch.try_into().unwrap());
            if b != 0 {
                set.insert(canon_board(b));
            }
        }
    }
    Ok(set)
}

fn build_and_write_vht2(
    path: &Path,
    mut cands: Vec<Vht2Cand>,
    slots_override: Option<usize>,
    max_load: f64,
) -> Result<()> {
    ensure!(!cands.is_empty(), "0 candidates available for VHT2 output");
    // Deduplicate by cb keeping lowest tier (highest priority), then highest q_u8
    cands.par_sort_unstable_by(|a, b| a.cb.cmp(&b.cb).then(a.tier.cmp(&b.tier)).then(b.q_u8.cmp(&a.q_u8)));
    let mut uniq: Vec<Vht2Cand> = Vec::with_capacity(cands.len());
    for c in cands {
        if let Some(last) = uniq.last() {
            if last.cb == c.cb {
                continue;
            }
        }
        uniq.push(c);
    }

    let num_slots = if let Some(s) = slots_override {
        s
    } else {
        let needed = ((uniq.len() as f64) / max_load).ceil() as usize;
        needed.next_power_of_two().clamp(1024, 1usize << 27)
    };
    let cap_target = ((num_slots as f64) * max_load).floor() as usize;

    // Sort by (tier asc, h asc, mix64(cb) asc) so high-priority frontiers insert first and overflow is uniform!
    uniq.par_sort_unstable_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then(a.h.cmp(&b.h))
            .then(mix64(a.cb).cmp(&mix64(b.cb)))
    });

    let mut builder = Vht2Builder::new(num_slots as u64)?;
    let mut inserted = 0usize;
    let mut dropped_probe = 0usize;
    let mut tier_counts = [0usize; 5];

    for c in &uniq {
        if inserted >= cap_target {
            break;
        }
        if builder.insert_canon_lenient(c.cb, c.q_u8, c.cmask4)? {
            inserted += 1;
            let ti = (c.tier as usize).min(4);
            tier_counts[ti] += 1;
        } else {
            dropped_probe += 1;
        }
    }

    let tbl = builder.build();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    tbl.write_to_file(path)?;
    println!(
        "Wrote VHT2: {} ({:.2} MB, {} slots, {} entries, load={:.1}%, probe_drop={}, tiers={:?})",
        path.display(),
        (32 + 4 * num_slots) as f64 / 1e6,
        num_slots,
        inserted,
        100.0 * inserted as f64 / num_slots as f64,
        dropped_probe,
        tier_counts
    );
    Ok(())
}

fn run_vht2_only(cfg: &CliConfig, entries: &[ManifestEntry], seed_cbs: &HashSet<u64>) -> Result<()> {
    let t0 = Instant::now();
    let vht2_path = cfg.vht2_out.as_ref().context("--vht2-only requires --vht2-out <PATH>")?;
    let num_slots = cfg.vht2_slots.unwrap_or(1usize << 30);
    let cap_target = ((num_slots as f64) * cfg.vht2_max_load).floor() as usize;
    let mut builder = Vht2Builder::new(num_slots as u64)?;
    let mut inserted = 0usize;
    let mut dropped = 0usize;

    let stream_insert = |dir: &Path,
                         ent: &ManifestEntry,
                         only_seeds_or_hcap: Option<usize>,
                         builder: &mut Vht2Builder,
                         inserted: &mut usize,
                         dropped: &mut usize|
     -> Result<()> {
        if *inserted >= cap_target {
            return Ok(());
        }
        let tu = Instant::now();
        let bin_path = dir.join(&ent.file);
        let mut f = File::open(&bin_path).with_context(|| format!("open {}", bin_path.display()))?;
        let is_nonfinal = (ent.kind == 0 && ent.id < 255) || (ent.kind == 1 && (ent.id >> 8) < 255);
        let mut chunk_buf = vec![0u8; 4 * 1024 * 1024 * RECORD_BYTES]; // 48 MB read buffer
        let mut file_ins = 0usize;
        let mut file_drop = 0usize;
        loop {
            if *inserted >= cap_target {
                break;
            }
            let mut got = 0usize;
            while got < chunk_buf.len() {
                let n = f.read(&mut chunk_buf[got..])?;
                if n == 0 {
                    break;
                }
                got += n;
            }
            if got == 0 {
                break;
            }
            ensure!(got % RECORD_BYTES == 0, "truncated record in {}", ent.file);
            for c in chunk_buf[..got].chunks_exact(RECORD_BYTES) {
                if *inserted >= cap_target {
                    break;
                }
                let cb = u64::from_le_bytes(c[0..8].try_into().unwrap());
                let raw_q = c[8];
                let v_lo = c[9];
                let v_hi = c[10];
                let cmask4 = c[11];
                if cmask4 == 0 || cmask4 > 15 {
                    continue;
                }
                if let Some(h_lim) = only_seeds_or_hcap {
                    if !seed_cbs.contains(&cb) && usize::from(small_h_of(cb, ent.g_exp)) > h_lim {
                        continue;
                    }
                } else if v_hi.saturating_sub(v_lo) > cfg.vht2_max_gap && !seed_cbs.contains(&cb) {
                    // Reject uncertified PML boundary stubs (e.g. lo=0, hi=255 -> fake q=120/157)!
                    continue;
                }
                let q = if is_nonfinal { raw_q.min(254) } else { raw_q };
                if builder.insert_canon_lenient(cb, q, cmask4)? {
                    *inserted += 1;
                    file_ins += 1;
                } else {
                    *dropped += 1;
                    file_drop += 1;
                }
            }
        }
        println!(
            "  vht2 stream {:<16} (kind={} id={:<6} filt={:?}): +{:>10} ins, {:>9} drop | tot={:>10} ({:.1}%) in {:.2}s",
            ent.file,
            ent.kind,
            ent.id,
            only_seeds_or_hcap,
            file_ins,
            file_drop,
            *inserted,
            100.0 * (*inserted as f64) / (num_slots as f64),
            tu.elapsed().as_secs_f64()
        );
        Ok(())
    };

    // Priority 0: Key E2E / boundary fixtures (m=224,240 h<=6 + seeds) from extra_rungs_dir or rungs_dir
    if let Some(ref extra_dir) = cfg.extra_rungs_dir {
        let extra_entries = parse_manifest(extra_dir)?;
        for ent in &extra_entries {
            if ent.kind == 0 && matches!(ent.id, 224 | 240) {
                stream_insert(extra_dir, ent, Some(6), &mut builder, &mut inserted, &mut dropped)?;
            }
        }
    } else {
        for ent in entries {
            if ent.kind == 0 && matches!(ent.id, 224 | 240 | 248 | 249 | 250 | 251) {
                stream_insert(&cfg.rungs_dir, ent, Some(6), &mut builder, &mut inserted, &mut dropped)?;
            }
        }
    }

    // Priority 1..8: Exact full endgame tablebase from 32,768 backwards (m=255 down to m=248)!
    let mut ordered: Vec<&ManifestEntry> = Vec::new();
    // 1. rung_255 (32,640)
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 255));
    // 2. rung_254 (32,512)
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 254));
    // 3. rung_253 (32,384) — prioritized ahead of trivial forced-merge zip_255_8..14!
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 253));
    // 4. zip_255_14..7 (32,768 cascade, highest exponent first!)
    let mut z255: Vec<&ManifestEntry> = entries
        .iter()
        .filter(|e| e.kind == 1 && (e.id >> 8) == 255)
        .collect();
    z255.sort_by_key(|e| std::cmp::Reverse(e.id));
    ordered.extend(z255);
    // 5. zip_253_* + rung_252 (32,256)
    ordered.extend(entries.iter().filter(|e| e.kind == 1 && (e.id >> 8) == 253));
    // 5. rung_252 (32,256)
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 252));
    // 6. rung_251 (32,128) + zip_251_* + rung_250 (32,000)
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 251));
    ordered.extend(entries.iter().filter(|e| e.kind == 1 && (e.id >> 8) == 251));
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 250));
    // 7. rung_249 (31,872) + zip_249_* + rung_248 (31,744)
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 249));
    ordered.extend(entries.iter().filter(|e| e.kind == 1 && (e.id >> 8) == 249));
    ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == 248));
    // 8. Optional lower rungs (m=247 down to m=224, i.e., 31,616 down to 28,672!)
    for m in (224u32..=247u32).rev() {
        ordered.extend(entries.iter().filter(|e| e.kind == 0 && e.id == m));
        let mut zm: Vec<&ManifestEntry> = entries
            .iter()
            .filter(|e| e.kind == 1 && (e.id >> 8) == m)
            .collect();
        zm.sort_by_key(|e| std::cmp::Reverse(e.id));
        ordered.extend(zm);
    }

    for ent in ordered {
        stream_insert(&cfg.rungs_dir, ent, None, &mut builder, &mut inserted, &mut dropped)?;
    }

    let tbl = builder.build();
    if let Some(parent) = vht2_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    tbl.write_to_file(vht2_path)?;
    println!(
        "Wrote STREAMING VHT2: {} ({:.2} GiB, {} slots, {} entries, load={:.1}%, drop={}) in {:.2}s",
        vht2_path.display(),
        (32u64 + 4u64 * (num_slots as u64)) as f64 / (1024.0 * 1024.0 * 1024.0),
        num_slots,
        inserted,
        100.0 * inserted as f64 / num_slots as f64,
        dropped,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn run() -> Result<()> {
    let Some(cfg) = parse_cli()? else {
        return Ok(());
    };
    let t0 = Instant::now();
    let entries = parse_manifest(&cfg.rungs_dir)?;
    let seed_cbs = load_seed_cb_set(&cfg.vht2_seed_boards)?;
    if !seed_cbs.is_empty() {
        println!("Loaded {} unique VHT2 priority seed boards", seed_cbs.len());
    }
    if cfg.vht2_only {
        return run_vht2_only(&cfg, &entries, &seed_cbs);
    }

    let mut srob_items: Vec<(u32, u32, u32, u32, Sro1Chunk)> = Vec::new();
    let mut vht2_cands: Vec<Vht2Cand> = Vec::new();
    let mut total_states = 0u64;

    for ent in &entries {
        if let Some(ref kf) = cfg.kinds_filter {
            if !kf.contains(&ent.kind) {
                continue;
            }
        }
        let tu = Instant::now();
        let bin_path = cfg.rungs_dir.join(&ent.file);
        let raw_recs = read_rung_records(&bin_path, ent.num_records)?;
        let recs = dedup_records(raw_recs)?;
        let n_rec = recs.len();

        let (chunk, n_bl, n_fp) = compile_sro1_fast(ent.id, &recs, cfg.overhead, cfg.verify)?;
        let chunk_bytes = chunk.padded_len()? as u64;
        total_states += n_rec as u64;
        let bps = if n_rec > 0 {
            (chunk_bytes as f64 * 8.0) / n_rec as f64
        } else {
            0.0
        };
        println!(
            "  packed kind={} id={:<6} g={} k={} | {:>10} st | bl={:.2}% fp={:.2}% | l1={:<7} l2={:<7} | {:7.2} MB ({:.3} b/st) in {:.2}s",
            ent.kind,
            ent.id,
            ent.g_exp,
            ent.k_req,
            n_rec,
            100.0 * n_bl as f64 / n_rec.max(1) as f64,
            100.0 * n_fp as f64 / n_rec.max(1) as f64,
            chunk.l1_blocks,
            chunk.l2_blocks,
            chunk_bytes as f64 / 1e6,
            bps,
            tu.elapsed().as_secs_f64()
        );
        srob_items.push((ent.kind, ent.id, ent.g_exp, ent.k_req, chunk));

        // Collect VHT2 frontier candidates if requested (bounded RAM + uniform hash thinning across all h!)
        if cfg.vht2_out.is_some() && ent.kind == 0 {
            let is_nonfinal_rung = ent.id < 255;
            let is_key_boundary = matches!(ent.id, 224 | 240 | 248 | 252 | 254 | 255);
            let is_late_endgame = ent.id >= 252;
            let is_mid_endgame = (ent.id >= 248 && ent.id < 252) || ent.id == 224;

            let max_tier2_per_rung: usize = if is_late_endgame {
                15_000_000
            } else if is_mid_endgame {
                5_000_000
            } else {
                0
            };
            let max_tier3_per_rung: usize = 1_200_000;
            // Compute hash keep threshold (u64) for uniform thinning when recs.len() exceeds cap
            let keep_thresh = |cap: usize, n_total: usize| -> u64 {
                if cap == 0 || n_total == 0 {
                    0
                } else if n_total <= cap {
                    u64::MAX
                } else {
                    (((cap as u128) * (u64::MAX as u128)) / (n_total as u128)) as u64
                }
            };
            let t2_thresh = keep_thresh(max_tier2_per_rung, recs.len());
            let t3_thresh = keep_thresh(max_tier3_per_rung, recs.len());
            let mut tier2_count = 0usize;
            let mut tier3_count = 0usize;

            for r in &recs {
                let h = small_h_of(r.cb, ent.g_exp);
                // Enforce strict no-false-terminal-1.0 invariant for m < 255 (giant_sum < 32640)
                let q = if is_nonfinal_rung { r.q_u8.min(254) } else { r.q_u8 };
                let tier = if seed_cbs.contains(&r.cb) {
                    0u8
                } else if (is_key_boundary && h <= 12) || (ent.id == 224 && h <= 16) || h <= 6 {
                    1u8
                } else if is_late_endgame {
                    2u8
                } else if is_mid_endgame && h <= 48 {
                    2u8
                } else {
                    3u8
                };
                if tier == 2 {
                    if tier2_count >= max_tier2_per_rung || mix64(r.cb ^ 0xA5A5_5A5A) > t2_thresh {
                        continue;
                    }
                    tier2_count += 1;
                } else if tier == 3 {
                    if tier3_count >= max_tier3_per_rung || mix64(r.cb ^ 0x5A5A_A5A5) > t3_thresh {
                        continue;
                    }
                    tier3_count += 1;
                }
                vht2_cands.push(Vht2Cand {
                    cb: r.cb,
                    q_u8: q,
                    cmask4: r.cmask4,
                    tier,
                    h,
                });
            }
        }
    }

    ensure!(!srob_items.is_empty(), "no matching entries packed into SROB");
    let bundle = SrobBundle::from_items(srob_items)?;
    if let Some(parent) = cfg.sro_out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    bundle.write_to_file(&cfg.sro_out)?;
    let n_entries_written = bundle.entries.len();
    drop(bundle);
    let final_size = fs::metadata(&cfg.sro_out)?.len();
    let total_bps = if total_states > 0 {
        (final_size as f64 * 8.0) / total_states as f64
    } else {
        0.0
    };
    println!(
        "Wrote SROB: {} ({} entries, {} states, {:.2} MB, {:.3} bits/state) in {:.2}s",
        cfg.sro_out.display(),
        n_entries_written,
        total_states,
        final_size as f64 / 1e6,
        total_bps,
        t0.elapsed().as_secs_f64()
    );

    if let Some(ref vht2_path) = cfg.vht2_out {
        build_and_write_vht2(vht2_path, vht2_cands, cfg.vht2_slots, cfg.vht2_max_load)?;
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pack_syndrome error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
