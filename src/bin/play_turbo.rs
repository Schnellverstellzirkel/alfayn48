//! play_turbo: 100% GPU-Resident Zero-Ping-Pong Adaptive Expectimax Player
//! with 128-Thread Block-Cooperative Deep Search, Full 65K/131K Continuation,
//! Dual-Brain (--prob32k + --post-weights), Native VHT2 Exact Endgame, and Canonical VRS1 Output.

use anyhow::{Context, Result};
use g2048::{args, cuda::Cuda, gdr1::{Gdr1RankerFlat, Gdr1Table}};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;
use std::time::Instant;

const MAGIC_VRS1: u32 = 0x3153_5256; // "VRS1" LE
const P4_NUMER: u32 = 1;
const P4_DENOM: u32 = 10;

const CRC32_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = if (c & 1) != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            j += 1;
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

#[derive(Clone, Copy)]
struct WyrandRng {
    state: u64,
}
impl WyrandRng {
    #[inline]
    fn new(seed: u64) -> Self { Self { state: seed } }
    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0xA076_1D64_78BD_642F);
        let t = (self.state as u128) * ((self.state ^ 0xE703_7ED1_A0B4_28DB) as u128);
        ((t >> 64) as u64) ^ (t as u64)
    }
    #[inline]
    fn spawn(&mut self, b: &mut [u8; 16]) -> Option<(u8, u8)> {
        let mut emp = [0u8; 16];
        let mut ne = 0usize;
        for i in 0..16 {
            if b[i] == 0 { emp[ne] = i as u8; ne += 1; }
        }
        if ne == 0 { return None; }
        let r = self.next_u64();
        let idx = (((r >> 32) * (ne as u64)) >> 32) as usize;
        let cell = emp[idx];
        let is4 = if (r & 0xFFFF) < 6554 { 1u8 } else { 0u8 };
        b[cell as usize] = if is4 != 0 { 2 } else { 1 };
        Some((cell, is4))
    }
}

fn move_board16(b: &[u8; 16], dir: u8) -> ([u8; 16], u64, bool) {
    let mut out = [0u8; 16];
    let mut score = 0u64;
    for r in 0..4 {
        let mut line = [0u8; 4];
        for j in 0..4 {
            let idx = match dir {
                0 => r * 4 + j,
                1 => r * 4 + (3 - j),
                2 => j * 4 + r,
                _ => (3 - j) * 4 + r,
            };
            line[j] = b[idx];
        }
        let mut res = [0u8; 4];
        let mut n = 0usize;
        let mut pending = 0u8;
        for &v in &line {
            if v == 0 { continue; }
            if pending != 0 && pending == v {
                let nv = v + 1;
                res[n] = nv;
                n += 1;
                score += 1u64 << nv;
                pending = 0;
            } else {
                if pending != 0 { res[n] = pending; n += 1; }
                pending = v;
            }
        }
        if pending != 0 { res[n] = pending; }
        for j in 0..4 {
            let idx = match dir {
                0 => r * 4 + j,
                1 => r * 4 + (3 - j),
                2 => j * 4 + r,
                _ => (3 - j) * 4 + r,
            };
            out[idx] = res[j];
        }
    }
    let changed = out != *b;
    (out, score, changed)
}

#[inline]
fn board16_to_u64(b: &[u8; 16]) -> u64 {
    let mut x = 0u64;
    for i in 0..16 {
        x |= ((b[i] & 0xF) as u64) << (4 * i);
    }
    x
}

struct CompletedGame {
    seed: u64,
    init_b0: u64,
    final_score: u64,
    max_tile: u32,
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

    let mut offsets = Vec::with_capacity(games.len());
    let mut cur_off = 32u64;
    for g in games {
        offsets.push(cur_off);
        cur_off += 36 + (g.plies.len() as u64) * 2;
    }
    let index_offset = cur_off;

    w.write_all(&MAGIC_VRS1.to_le_bytes())?;
    w.write_all(&1u32.to_le_bytes())?;
    w.write_all(&(games.len() as u64).to_le_bytes())?;
    w.write_all(&P4_NUMER.to_le_bytes())?;
    w.write_all(&P4_DENOM.to_le_bytes())?;
    w.write_all(&index_offset.to_le_bytes())?;

    let mut rec_buf = Vec::new();
    for g in games {
        rec_buf.clear();
        rec_buf.reserve(g.plies.len() * 2);
        for &p in &g.plies { rec_buf.extend_from_slice(&p.to_le_bytes()); }
        let crc = crc32_ieee(&rec_buf);
        w.write_all(&g.seed.to_le_bytes())?;
        w.write_all(&g.init_b0.to_le_bytes())?;
        w.write_all(&g.final_score.to_le_bytes())?;
        w.write_all(&g.max_tile.to_le_bytes())?;
        w.write_all(&(g.plies.len() as u32).to_le_bytes())?;
        w.write_all(&crc.to_le_bytes())?;
        w.write_all(&rec_buf)?;
    }
    for &off in &offsets { w.write_all(&off.to_le_bytes())?; }
    w.flush()?;
    drop(w);
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PlayState {
    b: u64,
    rng: u64,
    hi_mask: u32,
    score: u32,
    moves: u32,
    done: u32,
    max_e: u32,
    dumped32k: u32,
}

#[inline]
fn f32_to_f16_bits(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    let mant = bits & 0x007F_FFFF;
    if exp <= 0 { return sign; }
    if exp >= 31 { return sign | 0x7BFF; }
    sign | ((exp as u16) << 10) | ((mant >> 13) as u16)
}

fn load_weights_to_gpu(cu: &Cuda, path: &str, expected_f32: usize, fp32: bool) -> Result<(u64, f32)> {
    let bytes = std::fs::read(path).with_context(|| format!("read {path}"))?;
    anyhow::ensure!(
        bytes.len() == expected_f32 * 4,
        "Weight size mismatch for {path}: got {} bytes, expected {}",
        bytes.len(), expected_f32 * 4
    );
    let f32s: &[f32] = unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const f32, expected_f32) };
    let mut max_abs = 0.0f32;
    for &v in f32s {
        let a = v.abs();
        if a.is_finite() && a > max_abs { max_abs = a; }
    }
    let scale: f32 = if fp32 {
        1.0
    } else if max_abs > 30000.0 {
        (max_abs / 30000.0).ceil()
    } else if max_abs > 0.0 && max_abs < 2.0 {
        // High precision for probability weights in [0, 1]
        1.0 / 16384.0
    } else {
        1.0
    };
    if fp32 {
        let d = cu.alloc(bytes.len())?;
        cu.upload(d, f32s)?;
        Ok((d, 1.0))
    } else {
        let inv = 1.0f32 / scale;
        let mut h16 = Vec::with_capacity(expected_f32);
        for &v in f32s { h16.push(f32_to_f16_bits(v * inv)); }
        let d = cu.alloc(h16.len() * 2)?;
        cu.upload(d, &h16)?;
        Ok((d, scale))
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut wpath = String::new();
    let mut post_wpath = String::new();
    let mut hashbits: u32 = 0;
    let mut stages: usize = 6;
    let mut post_stages: usize = 1;
    let mut ngames: usize = 512;
    let mut seed0: u64 = 2048;
    let mut d2_empty: i32 = 4;
    let mut d3_empty: i32 = 2;
    let mut d4_empty: i32 = 0;
    let mut d2_sum: u32 = 24576;
    let mut d3_sum: u32 = 30720;
    let mut d4_sum: u32 = 999999;
    let mut p_cut: f32 = 0.02;
    let mut fast_steps: i32 = 256;
    let mut fp32 = false;
    let mut prob32k = false;
    let mut wink_val: Option<f32> = None;
    let mut net = String::from("8x6");
    let mut post_net = String::from("8x6");
    let mut sumsplit = String::new();
    let mut tight: Option<u32> = None;
    let mut post32k_stage = false;
    let mut vht2_path = String::new();
    let mut gdr1_paths: Vec<String> = Vec::new();
    let mut vht2_minsum: u32 = 31744;
    let mut vht2_scale: f32 = 1.0;
    let mut vrs_out = String::new();
    let mut dump_32k = String::new();
    let mut dump_exp: u32 = 15;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--weights" | "-w" => { i += 1; wpath = args[i].clone(); }
            "--post-weights" => { i += 1; post_wpath = args[i].clone(); }
            "--post-stages" => { i += 1; post_stages = args[i].parse()?; }
            "--hashbits" => { i += 1; hashbits = args[i].parse()?; }
            "--stages" => { i += 1; stages = args[i].parse()?; }
            "--games" | "-n" => { i += 1; ngames = args[i].parse()?; }
            "--seed" => { i += 1; seed0 = args[i].parse()?; }
            "--d2-empty" => { i += 1; d2_empty = args[i].parse()?; }
            "--d3-empty" => { i += 1; d3_empty = args[i].parse()?; }
            "--d4-empty" => { i += 1; d4_empty = args[i].parse()?; }
            "--d2-sum" => { i += 1; d2_sum = args[i].parse()?; }
            "--d3-sum" => { i += 1; d3_sum = args[i].parse()?; }
            "--d4-sum" => { i += 1; d4_sum = args[i].parse()?; }
            "--pcut" => { i += 1; p_cut = args[i].parse()?; }
            "--fast-steps" => { i += 1; fast_steps = args[i].parse()?; }
            "--fp32" => { fp32 = true; }
            "--prob32k" => { prob32k = true; }
            "--wink" => { i += 1; let w: f32 = args[i].parse()?; wink_val = Some(w); if (vht2_scale - 1.0).abs() < 1e-6 { vht2_scale = w + 65408.0; } }
            "--net" => { i += 1; net = args[i].clone(); }
            "--post-net" => { i += 1; post_net = args[i].clone(); }
            "--sumsplit" => { i += 1; sumsplit = args[i].clone(); }
            "--tight" => { i += 1; tight = Some(args[i].parse()?); }
            "--post32k-stage" => { post32k_stage = true; }
            "--vht2" => { i += 1; vht2_path = args[i].clone(); }
            "--gdr1" => { i += 1; gdr1_paths.push(args[i].clone()); }
            "--vht2-minsum" => { i += 1; vht2_minsum = args[i].parse()?; }
            "--vht2-scale" => { i += 1; vht2_scale = args[i].parse()?; }
            "--vrs-out" | "-o" => { i += 1; vrs_out = args[i].clone(); }
            "--dump-32k" => { i += 1; dump_32k = args[i].clone(); }
            "--dump-exp" => { i += 1; dump_exp = args[i].parse()?; }
            other => {
                if wpath.is_empty() && !other.starts_with('-') {
                    wpath = other.to_string();
                } else {
                    anyhow::bail!("Unknown arg: {other}");
                }
            }
        }
        i += 1;
    }
    if wpath.is_empty() {
        anyhow::bail!("Usage: play_turbo --weights FILE [--post-weights FILE] [--prob32k] [--hashbits 0] [--stages 6] [--games 512] [--vht2 FILE] [--vrs-out FILE]");
    }

    let t_total = Instant::now();
    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/play_turbo.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"))
        .replace("#include \"gdr1_device.cuh\"", include_str!("../../kernels/gdr1_device.cuh"));

    let pats: &[&str] = if net == "16x6" {
        &[
            "012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a",
            "012347", "012356", "012458", "45679a", "012569", "012489", "01569a", "12569a",
        ]
    } else {
        &["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"]
    };
    let np = pats.len();
    let post_np: usize = if post_net == "16x6" { 16 } else { 8 };
    let t6 = if hashbits > 0 && hashbits < 24 { 1usize << hashbits } else { 1usize << 24 };

    let (dw_pre, fp16_scale) = load_weights_to_gpu(&cu, &wpath, stages * np * t6, fp32)?;
    let (dw_post, post_fp16_scale) = if !post_wpath.is_empty() {
        load_weights_to_gpu(&cu, &post_wpath, post_stages * post_np * t6, fp32)?
    } else {
        (0u64, 1.0f32)
    };

    let cells: Vec<String> = pats.iter().flat_map(|pt| pt.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let pdef = format!("-DPATS={{{}}}", cells.join(","));
    let npdef = format!("-DNP={np}");
    let pnpdef = format!("-DPOST_NP={post_np}");
    let stdef = format!("-DSTAGES={stages}");
    let pstdef = format!("-DPOST_STAGES={post_stages}");
    let scdef = format!("-DFP16_SCALE={fp16_scale:.10}f");
    let pscdef = format!("-DPOST_FP16_SCALE={post_fp16_scale:.10}f");
    let hbdef = if hashbits > 0 && hashbits < 24 { Some(format!("-DHASHBITS={hashbits}")) } else { None };
    let ssdef = if !sumsplit.is_empty() { Some(format!("-DSUMSPLIT={sumsplit}")) } else { None };
    let tdef = tight.map(|t| format!("-DTIGHT={t}"));
    let wdef = wink_val.map(|w| format!("-DWINK_VAL={w:.6}f"));

    let mut opts: Vec<&str> = vec![&pdef, &npdef, &pnpdef, &stdef, &pstdef, &scdef, &pscdef];
    if let Some(ref d) = hbdef { opts.push(d); }
    if let Some(ref d) = ssdef { opts.push(d); }
    if let Some(ref d) = tdef { opts.push(d); }
    if let Some(ref d) = wdef { opts.push("-DWINK_MODE"); opts.push(d); }
    if post32k_stage { opts.push("-DPOST32K_STAGE"); }
    if fp32 { opts.push("-DFP32_WEIGHTS"); }
    if prob32k { opts.push("-DPROB32K"); }

    let ks = cu.compile(&src, &["play_fast_and_queue", "play_deep_queue_coop"], &opts)?;
    let (k_fast, k_deep) = (&ks[0], &ks[1]);

    // Optional VHT2 exact endgame table
    let (dvht, vht_mask): (u64, u64) = if !vht2_path.is_empty() {
        let mut f = File::open(&vht2_path).with_context(|| format!("open {vht2_path}"))?;
        let flen = f.metadata()?.len();
        let mut hdr = [0u8; 32];
        f.read_exact(&mut hdr)?;
        anyhow::ensure!(flen >= 32 && &hdr[0..4] == b"VHT2", "Invalid VHT2 file {vht2_path}");
        let n_slots = u64::from_le_bytes(hdr[8..16].try_into().unwrap());
        let data_bytes = (n_slots as usize) * 4;
        anyhow::ensure!(flen as usize >= 32 + data_bytes, "Truncated VHT2 file");
        let t_vht = Instant::now();
        let d = cu.alloc(data_bytes)?;
        let chunk_elems = 64 * 1024 * 1024usize;
        let mut buf = vec![0u32; chunk_elems];
        let mut done_elems = 0usize;
        while done_elems < n_slots as usize {
            let take = (n_slots as usize - done_elems).min(chunk_elems);
            let byte_slice = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, take * 4) };
            f.read_exact(byte_slice)?;
            cu.upload(d + (done_elems as u64) * 4, &buf[..take])?;
            done_elems += take;
        }
        println!("[VHT2] uploaded {:.2} GiB ({} slots) in {:.2}s", data_bytes as f64 / 1073741824.0, n_slots, t_vht.elapsed().as_secs_f64());
        (d, n_slots - 1)
    } else {
        (0u64, 0u64)
    };

    // Optional GDR1 exact endgame tables (up to 4 tables resident in Blackwell VRAM!)
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Gdr1GpuMetaRaw {
        g: u32, smin: u32, smax: u32, nfams: u32, hcap: u32, hmask: u32, total_arrs: u32, all_smin: u32,
        hkeys: u64, hvals: u64, fam_cs: u64, fam_nfree: u64, fam_nl: u64, fam_nl_core: u64, fam_fm_base: u64,
        fam_loff: u64, arr_fm: u64, hs_chunk: u64, idx_chunk: u64, r_m: u64, r_w: u64, r_t_off: u64, r_pre_off: u64,
        r_t_pool: u64, r_pre_pool: u64, data: u64,
    }
    let mut gdr_metas_host: Vec<Gdr1GpuMetaRaw> = Vec::new();
    for gp in &gdr1_paths {
        let t_g = Instant::now();
        let gdr = Gdr1Table::open(gp).with_context(|| format!("open GDR1 {gp}"))?;
        let rk = Gdr1RankerFlat::build(gdr.g, gdr.hcap);
        let nf = gdr.fams.len();
        let fam_cs: Vec<u32> = gdr.fams.iter().map(|f| f.cs as u32).collect();
        let fam_nfree: Vec<u32> = gdr.fams.iter().map(|f| f.n_free as u32).collect();
        let fam_nl: Vec<u32> = gdr.fams.iter().map(|f| f.nl as u32).collect();
        let fam_nl_core: Vec<u32> = gdr.fams.iter().map(|f| f.nl_core as u32).collect();
        let fam_fm_base: Vec<u32> = gdr.fams.iter().map(|f| f.fm_base as u32).collect();
        let mut fam_loff = Vec::with_capacity(nf * (gdr.hcap + 1));
        for f in &gdr.fams { fam_loff.extend_from_slice(&f.layer_off); }
        let d_data = cu.alloc(gdr.data.len().max(4))?;
        cu.upload(d_data, &gdr.data)?;
        let d_hkeys = cu.alloc(gdr.hkeys.len() * 8)?; cu.upload(d_hkeys, &gdr.hkeys)?;
        let d_hvals = cu.alloc(gdr.hvals.len() * 4)?; cu.upload(d_hvals, &gdr.hvals)?;
        let d_fcs = cu.alloc(fam_cs.len() * 4)?; cu.upload(d_fcs, &fam_cs)?;
        let d_fnf = cu.alloc(fam_nfree.len() * 4)?; cu.upload(d_fnf, &fam_nfree)?;
        let d_fnl = cu.alloc(fam_nl.len() * 4)?; cu.upload(d_fnl, &fam_nl)?;
        let d_fnlc = cu.alloc(fam_nl_core.len() * 4)?; cu.upload(d_fnlc, &fam_nl_core)?;
        let d_ffm = cu.alloc(fam_fm_base.len() * 4)?; cu.upload(d_ffm, &fam_fm_base)?;
        let d_floff = cu.alloc(fam_loff.len() * 8)?; cu.upload(d_floff, &fam_loff)?;
        let d_afm = cu.alloc(gdr.arr_fm.len() * 8)?; cu.upload(d_afm, &gdr.arr_fm)?;
        let d_hs = cu.alloc(rk.hs_chunk.len() * 2)?; cu.upload(d_hs, &rk.hs_chunk)?;
        let d_idx = cu.alloc(rk.idx_chunk.len() * 4)?; cu.upload(d_idx, &rk.idx_chunk)?;
        let d_rm = cu.alloc(rk.r_m.len() * 4)?; cu.upload(d_rm, &rk.r_m)?;
        let d_rw = cu.alloc(rk.r_w.len() * 4)?; cu.upload(d_rw, &rk.r_w)?;
        let d_rto = cu.alloc(rk.r_t_off.len() * 4)?; cu.upload(d_rto, &rk.r_t_off)?;
        let d_rpo = cu.alloc(rk.r_pre_off.len() * 4)?; cu.upload(d_rpo, &rk.r_pre_off)?;
        let d_rtp = cu.alloc(rk.r_t_pool.len().max(1) * 8)?; cu.upload(d_rtp, &rk.r_t_pool)?;
        let d_rpp = cu.alloc(rk.r_pre_pool.len().max(1) * 8)?; cu.upload(d_rpp, &rk.r_pre_pool)?;
        gdr_metas_host.push(Gdr1GpuMetaRaw {
            g: gdr.g as u32, smin: gdr.smin as u32, smax: gdr.smax as u32, nfams: nf as u32,
            hcap: gdr.hcap as u32, hmask: gdr.hmask as u32, total_arrs: gdr.arr_fm.len() as u32, all_smin: gdr.all_smin as u32,
            hkeys: d_hkeys, hvals: d_hvals, fam_cs: d_fcs, fam_nfree: d_fnf, fam_nl: d_fnl, fam_nl_core: d_fnlc,
            fam_fm_base: d_ffm, fam_loff: d_floff, arr_fm: d_afm, hs_chunk: d_hs, idx_chunk: d_idx,
            r_m: d_rm, r_w: d_rw, r_t_off: d_rto, r_pre_off: d_rpo, r_t_pool: d_rtp, r_pre_pool: d_rpp, data: d_data,
        });
        println!("[GDR1] uploaded {gp} ({:.2} GiB, {} states, sums {}..={}) in {:.2}s",
                 gdr.data.len() as f64 / 1073741824.0, gdr.data.len(), gdr.smin, gdr.smax, t_g.elapsed().as_secs_f64());
    }
    let n_gdr = gdr_metas_host.len() as i32;
    let d_gdrs: u64 = if n_gdr > 0 {
        let d = cu.alloc(gdr_metas_host.len() * std::mem::size_of::<Gdr1GpuMetaRaw>())?;
        cu.upload(d, &gdr_metas_host)?;
        d
    } else {
        0u64
    };

    let mut init_states = Vec::with_capacity(ngames);
    for gi in 0..ngames {
        let seed = seed0 + gi as u64;
        let mut rng = WyrandRng::new(seed);
        let mut b16 = [0u8; 16];
        rng.spawn(&mut b16);
        rng.spawn(&mut b16);
        let b0 = board16_to_u64(&b16);
        init_states.push(PlayState {
            b: b0,
            rng: rng.state,
            hi_mask: 0,
            score: 0,
            moves: 0,
            done: 0,
            max_e: 2,
            dumped32k: 0,
        });
    }

    let d_states = cu.alloc(ngames * std::mem::size_of::<PlayState>())?;
    cu.upload(d_states, &init_states)?;
    let d_q2 = cu.alloc(ngames * 4)?;
    let d_q3 = cu.alloc(ngames * 4)?;
    let d_q4 = cu.alloc(ngames * 4)?;
    let d_cnt = cu.alloc(6 * 4)?;
    cu.zero(d_cnt, 6 * 4)?;

    let max_moves: u32 = if !vrs_out.is_empty() { 65536 } else { 0 };
    let d_mlog: u64 = if max_moves > 0 { cu.alloc(ngames * (max_moves as usize))? } else { 0u64 };

    let dump32k_cap: u32 = if !dump_32k.is_empty() { ngames as u32 } else { 0 };
    let d_dump32k: u64 = if dump32k_cap > 0 { cu.alloc((dump32k_cap as usize) * 8)? } else { 0u64 };

    let t_play = Instant::now();
    let ng_i32 = ngames as i32;
    let fast_grid = ((ngames + 127) / 128) as u32;
    let mut tot_d2 = 0u64;
    let mut tot_d3 = 0u64;
    let mut tot_d4 = 0u64;
    let mut tot_vht = 0u64;
    let mut h_cnt = [0i32; 6];
    let mut last_hb = Instant::now();
    let mut iters = 0u64;

    loop {
        iters += 1;
        cu.zero(d_cnt, 5 * 4)?; // keep counts[5] (dumped32k_cnt) cumulative!
        cu.launch(
            k_fast, fast_grid, 128, 0,
            &mut args!(
                d_states, dw_pre, dw_post, dvht, vht_mask, vht2_minsum, vht2_scale, d_gdrs, n_gdr,
                ng_i32, fast_steps, d2_empty, d3_empty, d4_empty, d2_sum, d3_sum, d4_sum,
                d_q2, d_q3, d_q4, d_cnt, d_mlog, max_moves, d_dump32k, dump32k_cap, dump_exp
            ),
        )?;
        cu.download(d_cnt, &mut h_cnt)?;
        let (c2, c3, c4, alive, cvht) = (h_cnt[0], h_cnt[1], h_cnt[2], h_cnt[3], h_cnt[4]);
        tot_d2 += c2 as u64;
        tot_d3 += c3 as u64;
        tot_d4 += c4 as u64;
        tot_vht += cvht as u64;
        if last_hb.elapsed().as_secs() >= 15 {
            println!("  [hb {:.0}s] iter={iters} alive={alive}/{ngames} q=({c2},{c3},{c4}) tot=({tot_d2},{tot_d3},{tot_d4}) vht={tot_vht}",
                     t_play.elapsed().as_secs_f64());
            let _ = std::io::stdout().flush();
            last_hb = Instant::now();
        }

        if c2 > 0 {
            let d = 1i32;
            cu.launch(
                k_deep, c2 as u32, 128, 0,
                &mut args!(d_states, d_q2, c2, d, p_cut, dw_pre, dw_post, dvht, vht_mask, vht2_minsum, vht2_scale, d_gdrs, n_gdr, d_mlog, max_moves),
            )?;
        }
        if c3 > 0 {
            let d = 2i32;
            cu.launch(
                k_deep, c3 as u32, 128, 0,
                &mut args!(d_states, d_q3, c3, d, p_cut, dw_pre, dw_post, dvht, vht_mask, vht2_minsum, vht2_scale, d_gdrs, n_gdr, d_mlog, max_moves),
            )?;
        }
        if c4 > 0 {
            let d = 3i32;
            cu.launch(
                k_deep, c4 as u32, 128, 0,
                &mut args!(d_states, d_q4, c4, d, p_cut, dw_pre, dw_post, dvht, vht_mask, vht2_minsum, vht2_scale, d_gdrs, n_gdr, d_mlog, max_moves),
            )?;
        }
        if alive == 0 {
            break;
        }
    }
    cu.sync()?;
    let play_secs = t_play.elapsed().as_secs_f64();

    let mut final_states = vec![PlayState::default(); ngames];
    cu.download(d_states, &mut final_states)?;

    let mut sum_score = 0u64;
    let mut sum_moves = 0u64;
    let mut c_8k = 0usize;
    let mut c_16k = 0usize;
    let mut c_32k = 0usize;
    let mut c_65k = 0usize;
    let mut c_131k = 0usize;
    for st in &final_states {
        sum_score += st.score as u64;
        sum_moves += st.moves as u64;
        if st.max_e >= 13 { c_8k += 1; }
        if st.max_e >= 14 { c_16k += 1; }
        if st.max_e >= 15 { c_32k += 1; }
        if st.max_e >= 16 { c_65k += 1; }
        if st.max_e >= 17 { c_131k += 1; }
    }
    let nf = ngames as f64;
    let mvs = sum_moves as f64 / play_secs.max(1e-6);
    println!(
        "TURBO ({ngames}g in {play_secs:.2}s | total {:.2}s): {:.1} g/s ({:.0} mv/s) | d2:{:.1}% d3:{:.1}% d4:{:.1}% vht:{} | avg_score: {:.1} | 8k:{:.2}% 16k:{:.2}% 32k:{:.2}% ({}/{}) 65k:{:.2}% ({}/{}) 131k:{:.2}%",
        t_total.elapsed().as_secs_f64(),
        nf / play_secs.max(1e-6),
        mvs,
        100.0 * tot_d2 as f64 / sum_moves.max(1) as f64,
        100.0 * tot_d3 as f64 / sum_moves.max(1) as f64,
        100.0 * tot_d4 as f64 / sum_moves.max(1) as f64,
        tot_vht,
        sum_score as f64 / nf,
        100.0 * c_8k as f64 / nf,
        100.0 * c_16k as f64 / nf,
        100.0 * c_32k as f64 / nf, c_32k, ngames,
        100.0 * c_65k as f64 / nf, c_65k, ngames,
        100.0 * c_131k as f64 / nf,
    );

    if !dump_32k.is_empty() {
        let dumped = (h_cnt[5] as usize).min(dump32k_cap as usize);
        let mut h_dump = vec![0u64; dumped];
        if dumped > 0 {
            cu.download(d_dump32k, &mut h_dump)?;
        }
        let mut f = File::create(&dump_32k)?;
        let bytes = unsafe { std::slice::from_raw_parts(h_dump.as_ptr() as *const u8, dumped * 8) };
        f.write_all(bytes)?;
        println!("[DUMP32K] wrote {dumped} real 32,768 arrival boards -> {dump_32k}");
    }

    if !vrs_out.is_empty() {
        let mut h_mlog = vec![0u8; ngames * (max_moves as usize)];
        cu.download(d_mlog, &mut h_mlog)?;
        let mut completed = Vec::with_capacity(ngames);
        for gi in 0..ngames {
            let seed = seed0 + gi as u64;
            let mut rng = WyrandRng::new(seed);
            let mut b16 = [0u8; 16];
            rng.spawn(&mut b16);
            rng.spawn(&mut b16);
            let init_b0 = board16_to_u64(&b16);
            let nm = final_states[gi].moves as usize;
            let mut plies = Vec::with_capacity(nm);
            let mut score = 0u64;
            let row_off = gi * (max_moves as usize);
            for pi in 0..nm {
                let d = h_mlog[row_off + pi];
                let (nb, sc, changed) = move_board16(&b16, d);
                anyhow::ensure!(changed, "VRS1 replay illegal move game={gi} ply={pi} dir={d}");
                b16 = nb;
                score += sc;
                let (cell, is4) = rng.spawn(&mut b16).context("VRS1 spawn failed")?;
                let rec: u16 = ((d as u16) & 3) | (((cell as u16) & 15) << 2) | (((is4 as u16) & 1) << 6);
                plies.push(rec);
            }
            let max_exp = b16.iter().copied().max().unwrap_or(0);
            let max_tile = if max_exp > 0 { 1u32 << max_exp } else { 0 };
            anyhow::ensure!(
                score == final_states[gi].score as u64,
                "VRS1 score parity mismatch game={gi}: cpu={score} gpu={}", final_states[gi].score
            );
            completed.push(CompletedGame {
                seed,
                init_b0,
                final_score: score,
                max_tile,
                plies,
            });
        }
        write_vrs1(Path::new(&vrs_out), &completed)?;
        println!("[VRS1] wrote canonical archive -> {vrs_out} ({ngames} games, bit-exact GPU/CPU parity)");
    }

    Ok(())
}
