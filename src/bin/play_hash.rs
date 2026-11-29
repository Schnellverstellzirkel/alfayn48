//! play_hash: 100% GPU-Resident Zero-Divergence Stream-Compacted Adaptive Expectimax Player.
//! Usage: play_hash WEIGHTS HASHBITS STAGES NGAMES SEED [D2_E] [D3_E] [D4_E] [D2_S] [D3_S] [D4_S] [PCUT]
use g2048::{args, board::*, cuda::Cuda};
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy)]
struct PlayState {
    b: u64,
    rng: u64,
    score: u32,
    moves: u32,
    done: u32,
    max_e: u32,
}

fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x7FFFFF;
    if exp == 255 { return sign | 0x7C00 | if mant != 0 { 1 } else { 0 }; }
    let e = exp - 127 + 15;
    if e >= 31 { return sign | 0x7BFF; }
    if e <= 0 { return sign; }
    sign | ((e as u16) << 10) | ((mant >> 13) as u16)
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let wpath = &a[1];
    let hashbits: u32 = a[2].parse()?;
    let stages: usize = a[3].parse()?;
    let ngames: usize = a[4].parse()?;
    let seed: u64 = a[5].parse()?;
    let d2_empty: i32 = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(2);
    let d3_empty: i32 = a.get(7).map(|s| s.parse().unwrap()).unwrap_or(1);
    let d4_empty: i32 = a.get(8).map(|s| s.parse().unwrap()).unwrap_or(-1);
    let d2_sum: u32 = a.get(9).map(|s| s.parse().unwrap()).unwrap_or(28672);
    let d3_sum: u32 = a.get(10).map(|s| s.parse().unwrap()).unwrap_or(30720);
    let d4_sum: u32 = a.get(11).map(|s| s.parse().unwrap()).unwrap_or(999999);
    let p_cut: f32 = a.get(12).map(|s| s.parse().unwrap()).unwrap_or(0.05);

    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/play_hash.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));

    let int16_out = hashbits == 215;
    let fp16_dense = hashbits == 216;
    let fp32_test = hashbits == 232;
    let q8_net = hashbits == 208;
    let q4_net = hashbits == 204;
    let lut8_net = hashbits == 201;
    let sparse_tagged = !int16_out && !fp16_dense && !fp32_test && !q8_net && !q4_net && !lut8_net && hashbits >= 100;
    let real_hb = if sparse_tagged { hashbits - 100 } else { hashbits };
    let exact5 = !int16_out && !fp16_dense && !fp32_test && !q8_net && !q4_net && !lut8_net && !sparse_tagged && hashbits == 0;
    let hbdef = if exact5 { "-DEXACT5".to_string() } else { format!("-DHASHBITS={real_hb}") };
    let stdef = format!("-DSTAGES={stages}");
    let sumsplit = std::env::var("G2048_SUMSPLIT").ok().map(|s| format!("-DSUMSPLIT={s}"));
    let tight = std::env::var("G2048_TIGHT").ok().map(|s| format!("-DTIGHT={s}"));
    let tmap = std::env::var("G2048_TMAP").ok().map(|s| format!("-DTMAP={s}"));
    let wink = std::env::var("G2048_WINK").ok().map(|s| format!("-DWIN_VAL={s}f"));
    let scshift = std::env::var("G2048_SCALE_SHIFT").ok().map(|s| format!("-DSCALE_SHIFT={s}"));
    let scbonus = std::env::var("G2048_SCALE_BONUS").ok().map(|s| format!("-DSCALE_BONUS={s}"));
    let gaptrig = std::env::var("G2048_GAP").ok().map(|s| format!("-DGAP_TRIG={s}"));
    let gapskip = std::env::var("G2048_GAP_SKIP").ok().map(|s| format!("-DGAP_SKIP={s}"));
    let riskdrop = std::env::var("G2048_RISK_DROP").ok().map(|s| format!("-DRISK_DROP={s}"));
    let noguard = std::env::var("G2048_NOGUARD").is_ok();
    let net4 = std::env::var("G2048_NET4").is_ok();
    let np: usize = if net4 { 4 } else { 8 };
    let mut opts: Vec<&str> = vec![&hbdef, &stdef];
    if net4 { opts.push("-DNET4"); }
    if noguard { opts.push("-DNOGUARD"); }
    if let Some(s) = &scshift { opts.push(s); }
    if let Some(s) = &scbonus { opts.push(s); }
    if let Some(s) = &gaptrig { opts.push(s); }
    if let Some(s) = &gapskip { opts.push(s); }
    if let Some(s) = &riskdrop { opts.push(s); }
    if int16_out { opts.push("-DINT16_OUT"); }
    if fp16_dense { opts.push("-DFP16_DENSE"); }
    if fp32_test { opts.push("-DFP32_TEST"); }
    if q8_net { opts.push("-DQ8_NET"); }
    if q4_net { opts.push("-DQ4_NET"); }
    if lut8_net { opts.push("-DLUT8_NET"); }
    if sparse_tagged { opts.push("-DSPARSE_TAGGED"); }
    if let Some(s) = &sumsplit { opts.push(s); }
    if let Some(s) = &tight { opts.push(s); }
    if let Some(s) = &tmap { opts.push(s); }
    if let Some(s) = &wink { opts.push(s); }

    let ks = cu.compile(&src, &["play_fast_and_queue", "play_deep_queue"], &opts)?;
    let (k_fast, k_deep) = (&ks[0], &ks[1]); println!("REGS fast={:?} deep={:?}", cu.regs(k_fast), cu.regs(k_deep));

    let bytes = std::fs::read(wpath)?;
    let dw = if int16_out {
        let out_slots: usize = 1usize << 18;
        let out_mask: u32 = (out_slots - 1) as u32;
        let expected = stages * np * (1usize << 24);
        let packed_bytes = out_slots * 8 + expected * 2;
        if wpath.ends_with(".i16") {
            assert_eq!(bytes.len(), packed_bytes, "INT16_OUT .i16 file size mismatch");
            println!("play_hash (INT16_OUT lossless): {wpath} | size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
                bytes.len() as f64 / 1e6);
            let d = cu.alloc(bytes.len())?;
            cu.upload(d, &bytes)?;
            d
        } else {
            let n_floats = (bytes.len() / 4).min(expected);
            assert_eq!(n_floats, expected, "INT16_OUT input size mismatch");
            let mut out_tbl = vec![0u64; out_slots];
            let mut w16 = vec![0i16; expected];
            let mut n_out = 0usize;
            let mut n_drop = 0usize;
            for st in 0..stages {
                for p in 0..np {
                    let base = (st * np + p) * (1usize << 24);
                    for idx in 0..(1usize << 24) {
                        let gi = base + idx;
                        let v = f32::from_le_bytes(bytes[gi * 4..(gi + 1) * 4].try_into().unwrap());
                        let q = v.round();
                        if q >= -32767.0 && q <= 32767.0 {
                            w16[gi] = q as i16;
                        } else {
                            w16[gi] = -32768i16;
                            let key = (((st as u32) << 27) | ((p as u32) << 24) | (idx as u32)) + 1;
                            let h = key.wrapping_mul(2654435761u32) ^ (key >> 16);
                            let slot = h & out_mask;
                            let entry = (key as u64) | ((v.to_bits() as u64) << 32);
                            let mut placed = false;
                            for pr in 0..64u32 {
                                let i = ((slot + pr) & out_mask) as usize;
                                if out_tbl[i] == 0 { out_tbl[i] = entry; placed = true; n_out += 1; break; }
                            }
                            if !placed { n_drop += 1; }
                        }
                    }
                }
            }
            let mut buf = Vec::with_capacity(packed_bytes);
            buf.extend_from_slice(unsafe { std::slice::from_raw_parts(out_tbl.as_ptr() as *const u8, out_slots * 8) });
            buf.extend_from_slice(unsafe { std::slice::from_raw_parts(w16.as_ptr() as *const u8, expected * 2) });
            if let Ok(sp) = std::env::var("G2048_SAVE_I16") {
                std::fs::write(&sp, &buf)?;
                println!("Saved lossless INT16_OUT weights to {sp} ({:.2} MB, {n_out} outliers, {n_drop} dropped)", buf.len() as f64 / 1e6);
            }
            println!("play_hash (INT16_OUT lossless): {wpath} | size: {:.2} MB ({n_out} outliers, {n_drop} dropped) | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
                buf.len() as f64 / 1e6);
            let d = cu.alloc(buf.len())?;
            cu.upload(d, &buf)?;
            d
        }
    } else if fp16_dense {
        let expected = stages * np * (1usize << 24);
        let n_floats = (bytes.len() / 4).min(expected);
        assert_eq!(n_floats, expected, "FP16_DENSE size mismatch (file too small)");
        let mut w16: Vec<u16> = Vec::with_capacity(expected);
        for c in bytes[..expected * 4].chunks_exact(4) {
            w16.push(f32_to_f16_bits(f32::from_le_bytes(c.try_into().unwrap()) * (1.0f32 / 32.0f32)));
        }
        println!("play_hash (FP16_DENSE 1/32): {wpath} | FP16 size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
            (w16.len() * 2) as f64 / 1e6);
        let d = cu.alloc(w16.len() * 2)?;
        cu.upload(d, &w16)?;
        d
    } else if fp32_test {
        let st_bytes = 8 * (1usize << 24) * 4;
        let pick: Vec<usize> = (0..stages).collect();
        let mut buf: Vec<u8> = Vec::with_capacity(pick.len() * st_bytes);
        for &st in &pick {
            buf.extend_from_slice(&bytes[st * st_bytes..(st + 1) * st_bytes]);
        }
        println!("play_hash (FP32 CONTROL): {wpath} stages {:?} | {:.2} MB", pick, buf.len() as f64 / 1e6);
        let d = cu.alloc(buf.len())?;
        cu.upload(d, &buf)?;
        d
    } else if q8_net {
        let expected_bytes = stages * 8 * (1usize << 20) * 20;
        assert_eq!(bytes.len(), expected_bytes, "Q8_NET file size mismatch: got {}, expected {}", bytes.len(), expected_bytes);
        println!("play_hash (Q8_0 ZERO-MISS): {wpath} | size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
            bytes.len() as f64 / 1e6);
        let d = cu.alloc(bytes.len())?;
        cu.upload(d, &bytes)?;
        d
    } else if lut8_net {
        let expected_bytes = stages * np * (1024 + (1usize << 24));
        assert_eq!(bytes.len(), expected_bytes, "LUT8_NET file size mismatch: got {}, expected {}", bytes.len(), expected_bytes);
        println!("play_hash (LUT8 1B/W ZERO-MISS): {wpath} | size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
            bytes.len() as f64 / 1e6);
        let d = cu.alloc(bytes.len())?;
        cu.upload(d, &bytes)?;
        d
    } else if q4_net {
        let expected_bytes = stages * 8 * (1usize << 20) * 12;
        assert_eq!(bytes.len(), expected_bytes, "Q4_NET file size mismatch: got {}, expected {}", bytes.len(), expected_bytes);
        println!("play_hash (Q4_0 ZERO-MISS): {wpath} | size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
            bytes.len() as f64 / 1e6);
        let d = cu.alloc(bytes.len())?;
        cu.upload(d, &bytes)?;
        d
    } else if sparse_tagged {
        println!("play_hash (SPARSE_TAGGED var-cap): {wpath} | size: {:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}",
            bytes.len() as f64 / 1e6);
        let d = cu.alloc(bytes.len())?;
        cu.upload(d, &bytes)?;
        d
    } else {
        let n_floats = bytes.len() / 4;
        let tlen_per_tuple = if exact5 { 1usize << 20 } else { 1usize << real_hb };
        let expected = stages * 8 * tlen_per_tuple;
        assert_eq!(n_floats, expected, "weight file size mismatch: got {n_floats}, expected {expected}");
        let mut w16: Vec<u16> = Vec::with_capacity(n_floats);
        for c in bytes.chunks_exact(4) {
            w16.push(f32_to_f16_bits(f32::from_le_bytes(c.try_into().unwrap())));
        }
        let fp16_mb = (w16.len() * 2) as f64 / 1e6;
        println!("play_hash: {wpath} | FP16 size: {fp16_mb:.2} MB | games={ngames} d2={d2_empty}/{d2_sum} d3={d3_empty}/{d3_sum} d4={d4_empty}/{d4_sum} pcut={p_cut}");
        let d = cu.alloc(w16.len() * 2)?;
        cu.upload(d, &w16)?;
        d
    };

    let load_ht = |env_name: &str| -> anyhow::Result<(u64, u32, bool)> {
        if let Ok(path) = std::env::var(env_name) {
            let b = std::fs::read(&path)?;
            assert!(b.len() % 4 == 0 && (b.len() / 4).is_power_of_two(), "{env_name} must be power-of-2 u32 table");
            let n_slots = b.len() / 4;
            let is_vht = path.ends_with(".vht");
            let d = cu.alloc(b.len())?;
            cu.upload(d, &b)?;
            println!("Loaded GPU Exact Table ({env_name}, {}): {path} ({:.2} MB, {n_slots} slots)", if is_vht { "vht" } else { "ht" }, b.len() as f64 / 1e6);
            Ok((d, (n_slots - 1) as u32, is_vht))
        } else {
            Ok((cu.alloc(4)?, 0u32, false))
        }
    };
    let (deg, eg_mask, v_eg) = load_ht("G2048_EGHT")?;
    let (df11_512,  mf11_512,  v_f11_512)  = load_ht("G2048_HT_F11_512")?;
    let (df11_512c, mf11_512c, v_f11_512c) = load_ht("G2048_HT_F11_512C")?;
    let (df10_512,  mf10_512,  v_f10_512)  = load_ht("G2048_HT_F10_512")?;
    let (df10_256,  mf10_256,  v_f10_256)  = load_ht("G2048_HT_F10_256")?;
    let (df12_512,  mf12_512,  v_f12_512)  = load_ht("G2048_HT_F12_512")?;
    let (df12_1k,   mf12_1k,   v_f12_1k)   = load_ht("G2048_HT_F12_1K")?;
    let (df12_1kc,  mf12_1kc,  v_f12_1kc)  = load_ht("G2048_HT_F12_1KC")?;
    let (df11_1k,   mf11_1k,   v_f11_1k)   = load_ht("G2048_HT_F11_1K")?;
    let (df12_2k,   mf12_2k,   v_f12_2k)   = load_ht("G2048_HT_F12_2K")?;
    let vht_flags: u32 =
        (if v_f11_512  { 1 } else { 0 }) |
        (if v_f10_512  { 2 } else { 0 }) |
        (if v_f12_512  { 4 } else { 0 }) |
        (if v_f12_1k   { 8 } else { 0 }) |
        (if v_f11_1k   { 16 } else { 0 }) |
        (if v_f12_2k   { 32 } else { 0 }) |
        (if v_eg       { 64 } else { 0 }) |
        (if v_f12_1kc  { 128 } else { 0 }) |
        (if v_f11_512c { 256 } else { 0 }) |
        (if v_f10_256  { 512 } else { 0 });
    let (df12_leaf, mv_f12_1k) = if v_f12_1kc { (df12_1kc, mf12_1kc) } else if v_f12_1k { (df12_1k, mf12_1k) } else { (df12_1k, 0u32) };
    let mv_f11_1k = if v_f11_1k { mf11_1k } else { 0u32 };
    let (df11_leaf, mv_f11_512) = if v_f11_512c { (df11_512c, mf11_512c) } else if v_f11_512 { (df11_512, mf11_512) } else { (df11_512, 0u32) };
    let mv_f10_512 = if v_f10_512 { mf10_512 } else { 0u32 };

    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;

    let mut states: Vec<PlayState> = Vec::with_capacity(ngames);
    for i in 0..ngames {
        let mut s = seed.wrapping_add((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let next = |r: &mut u64| -> u64 {
            *r = r.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = *r;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let sp = |b: u64, r: &mut u64| -> u64 {
            let mut emp = [0usize; 16]; let mut ne = 0;
            for j in 0..16 { if ((b >> (4 * j)) & 15) == 0 { emp[ne] = j; ne += 1; } }
            let idx = emp[(next(r) as usize) % ne];
            let tile = if (next(r) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
            b | (tile << (4 * idx))
        };
        states.push(PlayState { b: sp(sp(0, &mut s), &mut s), rng: s, score: 0, moves: 0, done: 0, max_e: 0 });
    }

    let dstates = cu.alloc(ngames * std::mem::size_of::<PlayState>())?;
    cu.upload(dstates, &states)?;
    let dq2 = cu.alloc(ngames * 4)?;
    let dq3 = cu.alloc(ngames * 4)?;
    let dq4 = cu.alloc(ngames * 4)?;
    let dcnt = cu.alloc(20)?;
    let zeros = [0i32; 5];
    let mut cnts = [0i32; 5];

    let trace_out = std::env::var("G2048_TRACE_OUT").ok();
    let trace_cap: u32 = if trace_out.is_some() {
        std::env::var("G2048_TRACE_CAP").ok().map(|s| s.parse().unwrap()).unwrap_or(32_000_000)
    } else { 0 };
    let trace_minsum: u32 = std::env::var("G2048_TRACE_MINSUM").ok().map(|s| s.parse().unwrap()).unwrap_or(15360);
    let dtrace = cu.alloc((trace_cap as usize).max(1) * 8)?;
    let dtpos = cu.alloc(4)?;
    cu.upload(dtpos, &[0u32])?;

    let block = 128u32;
    let grid = ((ngames as u32) + block - 1) / block;
    let ng_i = ngames as i32;
    let fast_steps: i32 = 256;
    let (mut tot_d2, mut tot_d3, mut tot_d4, mut tot_eg) = (0u64, 0u64, 0u64, 0u64);

    let debug = std::env::var("G2048_DEBUG").is_ok();
    let mut iter = 0usize;
    cu.sync()?;
    let t0 = Instant::now();
    loop {
        cu.upload(dcnt, &zeros)?;
        cu.launch(k_fast, grid, block, 0, &mut args!(
            dstates, dw, deg, eg_mask, df11_512, mf11_512, df11_512c, mf11_512c, df10_512, mf10_512, df10_256, mf10_256, df12_512, mf12_512, df12_1k, mf12_1k, df12_1kc, mf12_1kc, df11_1k, mf11_1k, df12_2k, mf12_2k, vht_flags,
            dtl, dtr, dsl, dsr, ng_i, fast_steps,
            d2_empty, d3_empty, d4_empty, d2_sum, d3_sum, d4_sum,
            dq2, dq3, dq4, dcnt, dtrace, dtpos, trace_cap, trace_minsum
        ))?;
        cu.sync()?;
        cu.download(dcnt, &mut cnts)?;
        if debug && (iter < 15 || iter % 100 == 0) {
            let mut st0 = [states[0]; 16];
            cu.download(dstates, &mut st0[..ngames.min(16)])?;
            eprintln!("iter={iter} t={:.2}s cnts={:?} st0=(mv={} b={:016x}) st1=(mv={} b={:016x})",
                t0.elapsed().as_secs_f64(), cnts, st0[0].moves, st0[0].b, st0[1.min(ngames-1)].moves, st0[1.min(ngames-1)].b);
        }
        iter += 1;
        tot_eg += cnts[4] as u64;
        if cnts[3] == 0 { break; }

        if cnts[0] > 0 {
            let n = cnts[0]; tot_d2 += n as u64;
            let d = 1i32;
            let g = ((n as u32) + 63) / 64;
            cu.launch(k_deep, g, 64, 0, &mut args!(dstates, dq2, n, d, p_cut, dw, deg, eg_mask, df12_leaf, mv_f12_1k, df11_1k, mv_f11_1k, df11_leaf, mv_f11_512, df10_512, mv_f10_512, vht_flags, dtl, dtr, dsl, dsr))?;
        }
        if cnts[1] > 0 {
            let n = cnts[1]; tot_d3 += n as u64;
            let d = 2i32;
            let g = ((n as u32) + 63) / 64;
            cu.launch(k_deep, g, 64, 0, &mut args!(dstates, dq3, n, d, p_cut, dw, deg, eg_mask, df12_leaf, mv_f12_1k, df11_1k, mv_f11_1k, df11_leaf, mv_f11_512, df10_512, mv_f10_512, vht_flags, dtl, dtr, dsl, dsr))?;
        }
        if cnts[2] > 0 {
            let n = cnts[2]; tot_d4 += n as u64;
            let d = 3i32;
            let g = ((n as u32) + 63) / 64;
            cu.launch(k_deep, g, 64, 0, &mut args!(dstates, dq4, n, d, p_cut, dw, deg, eg_mask, df12_leaf, mv_f12_1k, df11_1k, mv_f11_1k, df11_leaf, mv_f11_512, df10_512, mv_f10_512, vht_flags, dtl, dtr, dsl, dsr))?;
        }
        cu.sync()?;
    }
    let dt = t0.elapsed().as_secs_f64();
    cu.download(dstates, &mut states)?;
    if let Some(ref tp) = trace_out {
        let mut tpos_h = [0u32];
        cu.download(dtpos, &mut tpos_h)?;
        let n_rec = (tpos_h[0] as usize).min(trace_cap as usize);
        let mut tbuf = vec![0u64; n_rec];
        if n_rec > 0 { cu.download(dtrace, &mut tbuf)?; }
        let bytes = unsafe { std::slice::from_raw_parts(tbuf.as_ptr() as *const u8, n_rec * 8) };
        std::fs::write(tp, bytes)?;
        println!("Dumped {n_rec} late-game trace boards ({:.1} MB) to {tp} (total seen {})",
            bytes.len() as f64 / 1e6, tpos_h[0]);
    }

    let total_moves: u64 = states.iter().map(|s| s.moves as u64).sum();
    let avg_score = states.iter().map(|s| s.score as f64).sum::<f64>() / ngames as f64;
    let pct = |e: u32| 100.0 * states.iter().filter(|s| s.max_e >= e).count() as f64 / ngames as f64;
    println!(
        "RESULT ({ngames} games in {dt:.2}s): {:.1} games/s ({:.0} mv/s) | d2:{:.1}% d3:{:.1}% d4:{:.1}% eg:{tot_eg} | avg {:.0} | 2k:{:.1}% 4k:{:.1}% 8k:{:.1}% 16k:{:.1}% 32k:{:.2}%",
        ngames as f64 / dt, total_moves as f64 / dt,
        100.0 * tot_d2 as f64 / total_moves.max(1) as f64,
        100.0 * tot_d3 as f64 / total_moves.max(1) as f64,
        100.0 * tot_d4 as f64 / total_moves.max(1) as f64,
        avg_score, pct(11), pct(12), pct(13), pct(14), pct(15)
    );
    if std::env::var("G2048_DEBUG").is_ok() {
        let mut bins = [0usize; 6];
        for st in &states {
            if st.max_e == 14 {
                let ts: u32 = (0..16).map(|i| ((st.b >> (4 * i)) & 15) as u32).filter(|&e| e > 0).map(|e| 1u32 << e).sum();
                let bi = if ts < 24576 { 0 } else if ts < 28672 { 1 } else if ts < 30720 { 2 } else if ts < 31744 { 3 } else if ts < 32256 { 4 } else { 5 };
                bins[bi] += 1;
            }
        }
        println!("  DEAD@16k breakdown: 16-24k:{} 24-28k:{} 28-30.7k:{} 30.7-31.7k:{} 31.7-32.2k:{} 32.2k+:{}",
            bins[0], bins[1], bins[2], bins[3], bins[4], bins[5]);
        for (label, target_e) in [("DEAD@8k", 13u32), ("DEAD@16k", 14u32)] {
            let mut shown = 0;
            for st in &states {
                if st.max_e == target_e && shown < 6 {
                    let cells: Vec<u32> = (0..16).map(|i| ((st.b >> (4 * i)) & 15) as u32).collect();
                    let ts: u32 = cells.iter().filter(|&&e| e > 0).map(|&e| 1u32 << e).sum();
                    println!("  {label} sum={ts:5} sc={:6} mv={:5} | {:?} / {:?} / {:?} / {:?}",
                        st.score, st.moves, &cells[0..4], &cells[4..8], &cells[8..12], &cells[12..16]);
                    shown += 1;
                }
            }
        }
    }
    Ok(())
}
