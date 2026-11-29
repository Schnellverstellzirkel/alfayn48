//! blk_gpu: 100% GPU-Native u16/u8 Exact Anonymous-Wall Retrograde Solver (RTX 4060).
//! Usage: blk_gpu G K [--only LAYOUT,LAYOUT,...] [--sym] [--u8] [--maskout DIR [--maskmaxh H] [--eps E]] [--v8out DIR] [--stamp TRACES_CSV OUT.ht POW2]
use anyhow::Context;
use g2048::{anon_atlas::encode_quad_u8, args, blkt::*, cuda::Cuda};
use rayon::prelude::*;
use std::collections::HashMap;
use std::io::Write;
use std::time::Instant;

#[inline(always)]
fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[inline(always)]
fn canon_board(b: u64) -> u64 {
    let mut best = b;
    for k in 1..8 {
        let s = fsym(b, k);
        if s < best { best = s; }
    }
    best
}

#[inline(always)]
fn insert_ht(ht: &mut [u32], hmask: u64, cb: u64, cmask: u32) -> bool {
    let h = mix64(cb);
    let slot = (h & hmask) as usize;
    let mut tag = (h >> 36) as u32;
    if tag == 0 { tag = 1; }
    let entry = (tag << 4) | (cmask & 0xF);
    for p in 0..4 {
        let i = (slot + p) & (hmask as usize);
        let cur = ht[i];
        if cur == 0 { ht[i] = entry; return true; }
        if (cur >> 4) == tag { return false; }
    }
    false
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (g, k): (usize, usize) = (a[1].parse()?, a[2].parse()?);
    let only: Option<Vec<u32>> = a.iter().position(|s| s == "--only").map(|i| {
        a[i + 1].split(',').map(|l| {
            let mut m = 0u32;
            for (r, row) in l.split('/').enumerate() {
                for (c, ch) in row.chars().enumerate() {
                    if ch == 'X' { m |= 1 << (4 * r + c); }
                }
            }
            m
        }).collect()
    });
    let usesym = a.iter().any(|s| s == "--sym");
    let use_u8 = a.iter().any(|s| s == "--u8");
    let use_valmask = a.iter().any(|s| s == "--valmask");
    let chain_path: Option<String> = a.iter().position(|s| s == "--chain").map(|i| a[i + 1].clone());
    let chain2_path: Option<String> = a.iter().position(|s| s == "--chain2").map(|i| a[i + 1].clone());
    let vbytes: usize = if use_u8 { 1 } else { 2 };
    let _vmax_f: f64 = if use_u8 { 255.0 } else { 65535.0 };
    let maskout: Option<String> = a.iter().position(|s| s == "--maskout").map(|i| a[i + 1].clone());
    let v8out: Option<String> = a.iter().position(|s| s == "--v8out").map(|i| a[i + 1].clone());
    let maskmaxh: usize = a.iter().position(|s| s == "--maskmaxh").map_or(usize::MAX, |i| a[i + 1].parse().unwrap());
    let starth_arg: Option<usize> = a.iter().position(|s| s == "--starth").map(|i| a[i + 1].parse().unwrap());
    let meps: f32 = a.iter().position(|s| s == "--eps").map_or(2e-4, |i| a[i + 1].parse().unwrap());
    let eps_u16: u32 = if use_u8 { 0 } else { ((meps * 65535.0).round() as u32).max(1) };

    let stamp_cfg: Option<(String, String, u32)> = a.iter().position(|s| s == "--stamp").map(|i| {
        (a[i + 1].clone(), a[i + 2].clone(), a[i + 3].parse().unwrap())
    });

    let t0 = Instant::now();
    let x = Blk::new(4, g, k, only.clone(), usesym);
    let nl = x.nl;
    let m = x.m;
    let hmax1 = x.hmax + 1;
    let h_start = starth_arg.unwrap_or(x.hmax).min(x.hmax);
    let max_len = (0..=h_start).map(|h| x.len(h)).max().unwrap();
    let max_states = max_len * nl;
    let total_states: u64 = (1..=h_start).map(|h| x.len(h) as u64).sum::<u64>() * nl as u64;
    let mask_states: u64 = (1..=h_start.min(maskmaxh)).map(|h| x.len(h) as u64).sum::<u64>() * nl as u64;
    println!(
        "blk_gpu ({}): G={}, K={} ({} free), {} layouts, h_start={}/{}, {} states, max layer {:.3} GB, 3-buf {:.3} GB (mask disk {:.2} GB)",
        if use_u8 { "u8-compand" } else { "u16" },
        g, k, x.n, nl, h_start, x.hmax, total_states,
        (max_states * vbytes) as f64 / 1e9,
        (max_states * 3 * vbytes) as f64 / 1e9,
        (mask_states / 2) as f64 / 1e9
    );
    if a.iter().any(|s| s == "--size") { return Ok(()); }

    if let Some(dir) = &maskout {
        std::fs::create_dir_all(dir)?;
        let save_masks = only.as_ref().unwrap_or(&x.masks);
        let only_str = save_masks.iter().map(|m| format!("{m:04x}")).collect::<Vec<_>>().join(",");
        std::fs::write(format!("{dir}/meta.txt"), format!("4 {g} {k} {} {nl} {meps}\n{only_str}\n", usesym as u8))?;
    }
    if let Some(dir) = &v8out {
        std::fs::create_dir_all(dir)?;
        let only_str = match &only {
            Some(v) => v.iter().map(|m| format!("{m:04x}")).collect::<Vec<_>>().join(","),
            None => "all".to_string(),
        };
        std::fs::write(
            format!("{dir}/meta.txt"),
            format!(
                "rows=4\ng={g}\nk={k}\nnl={nl}\nonly={only_str}\nusesym={}\nhmax={}\nh_start={h_start}\ncompand=quad_u8\n",
                usesym as u8, x.hmax
            ),
        )?;
    }

    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/blk_gpu.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let opts: Vec<&str> = if use_u8 { vec!["-DU8_VAL"] } else { vec![] };
    let ks = cu.compile(&src, &["pass_a_u16", "pass_v_u16", "stamp_layer"], &opts)?;
    let (k_a, k_v, k_stamp) = (&ks[0], &ks[1], &ks[2]);

    // Flatten and upload ranking metadata (~5 MB total -> L2 cached!)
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
        hs_all.extend_from_slice(&x.hs[j]);
        idx_all.extend_from_slice(&x.idx[j]);
        t_all.extend_from_slice(&x.t[j]);
        pre_off.push(pre_all.len() as u64);
        pre_all.extend_from_slice(&x.pre[j]);
        w_arr.push(x.w[j] as i32);
        list_base.push(list_off.len() as i32);
        for ls in &x.lists[j] {
            list_off.push(list_data.len() as u64);
            list_data.extend_from_slice(ls);
        }
    }

    let d_hs = cu.alloc(hs_all.len() * 2)?; cu.upload(d_hs, &hs_all)?;
    let d_idx = cu.alloc(idx_all.len() * 4)?; cu.upload(d_idx, &idx_all)?;
    let d_t = cu.alloc(t_all.len() * 8)?; cu.upload(d_t, &t_all)?;
    let d_pre = cu.alloc(pre_all.len() * 8)?; cu.upload(d_pre, &pre_all)?;
    let d_pre_off = cu.alloc(pre_off.len() * 8)?; cu.upload(d_pre_off, &pre_off)?;
    let d_w = cu.alloc(w_arr.len() * 4)?; cu.upload(d_w, &w_arr)?;
    let d_ldata = cu.alloc(list_data.len() * 2)?; cu.upload(d_ldata, &list_data)?;
    let d_loff = cu.alloc(list_off.len() * 8)?; cu.upload(d_loff, &list_off)?;
    let d_lbase = cu.alloc(list_base.len() * 4)?; cu.upload(d_lbase, &list_base)?;

    let d_rl = cu.alloc(x.rl.len() * 4)?; cu.upload(d_rl, &x.rl)?;
    let d_rr = cu.alloc(x.rr.len() * 4)?; cu.upload(d_rr, &x.rr)?;
    let d_fm = cu.alloc(x.fm.len() * 8)?; cu.upload(d_fm, &x.fm)?;
    let d_bm = cu.alloc(x.bm.len() * 8)?; cu.upload(d_bm, &x.bm)?;
    let d_lidx = cu.alloc(x.lidx.len() * 4)?; cu.upload(d_lidx, &x.lidx)?;
    let d_symof = cu.alloc(x.symof.len())?; cu.upload(d_symof, &x.symof)?;

    // 3 rotating layer buffers: use VRAM if <= 7.0 GB total, else CUDA Unified Managed Memory (8 GB VRAM + 30 GB RAM)!
    let use_managed = (max_states * 3 * vbytes) > 7_000_000_000;
    let alloc_buf = |sz: usize| -> anyhow::Result<u64> {
        if use_managed { cu.alloc_managed(sz) } else { cu.alloc(sz) }
    };
    if use_managed { println!("  -> Using CUDA Unified Managed Memory (exceeds 7.0 GB VRAM)"); }
    let mut d_v1 = alloc_buf(max_states * vbytes)?;
    let mut d_v2 = alloc_buf(max_states * vbytes)?;
    let d_a = alloc_buf(max_states * vbytes)?;
    let d_mk = if maskout.is_some() { alloc_buf(max_states)? } else { 0u64 };

    let mut has_v1 = 0i32;
    let mut has_v2 = 0i32;
    let mut done_states = 0u64;
    let mut last_sec = 0u64;
    let mut h_v1 = vec![0u16; x.len(1) * nl];
    let mut h_v2 = vec![0u16; x.len(2) * nl];
    let mut h_v1_u8 = vec![0u8; x.len(1) * nl];
    let mut h_v2_u8 = vec![0u8; x.len(2) * nl];
    let mut mk_host: Vec<u8> = if maskout.is_some() { vec![0u8; max_states] } else { Vec::new() };
    let mut v8_u16_host: Vec<u16> = if v8out.is_some() && !use_u8 { vec![0u16; max_states] } else { Vec::new() };

    // Optional Zero-Disk In-VRAM Distillation (--stamp TRACES_CSV OUT.ht POW2):
    // Streams trace files, collects canonical masked boards matching (G, K, lidx), buckets by half-sum h!
    let mut stamp_buckets: Vec<Vec<u64>> = vec![Vec::new(); if stamp_cfg.is_some() { x.hmax + 1 } else { 0 }];
    let mut stamp_ht: Vec<u32> = Vec::new();
    let mut stamp_vht: Vec<u32> = Vec::new();
    let mut stamp_hmask: u64 = 0;
    let mut stamp_inserted: usize = 0;
    let mut stamp_v_inserted: usize = 0;
    let mut d_qcb: u64 = 0;
    let mut d_qmk: u64 = 0;
    if let Some((ref traces_csv, _, pow2)) = stamp_cfg {
        let ts0 = Instant::now();
        let n_slots = 1usize << pow2;
        stamp_hmask = (n_slots - 1) as u64;
        stamp_ht = vec![0u32; n_slots];
        stamp_vht = vec![0u32; n_slots];
        let max_keep = (n_slots * 70) / 100;
        let mut counts: HashMap<u64, (u32, u16)> = HashMap::with_capacity(4_000_000);
        for path in traces_csv.split(',') {
            let raw = std::fs::read(path)?;
            for chunk in raw.chunks_exact(8) {
                let b = u64::from_le_bytes(chunk.try_into().unwrap());
                if b == 0 { continue; }
                let (mut bb, mut nb, mut seen, mut h) = (0u64, 0usize, 0u32, 0usize);
                let mut dup = false;
                for i in 0..16 {
                    let e = ((b >> (4 * i)) & 15) as usize;
                    if e >= g {
                        if (seen >> e) & 1 != 0 { dup = true; break; }
                        seen |= 1 << e;
                        nb += 1;
                        bb |= X << (4 * i);
                    } else {
                        bb |= (e as u64) << (4 * i);
                        h += hv(e);
                    }
                }
                if dup || nb != k || h == 0 || h > x.hmax { continue; }
                // Check if any symmetry puts blocks onto a listed layout in x.lidx
                let mut fits = false;
                for s in 0..8 {
                    let t = fsym(bb, s);
                    let m16 = unsafe { std::arch::x86_64::_pext_u64(t & (t >> 1) & (t >> 2) & (t >> 3), LOW) } as usize;
                    if x.lidx[m16] != u32::MAX { fits = true; break; }
                }
                if !fits { continue; }
                let cb = canon_board(bb);
                let e = counts.entry(cb).or_insert((0, h as u16));
                e.0 = e.0.saturating_add(1);
            }
        }
        let mut items: Vec<(u32, u64, u16)> = counts.into_iter().map(|(cb, (cnt, h))| (cnt, cb, h)).collect();
        items.par_sort_unstable_by(|a, b| b.0.cmp(&a.0));
        items.truncate(max_keep);
        let n_kept = items.len();
        for (_, cb, h) in items {
            stamp_buckets[h as usize].push(cb);
        }
        let max_bucket = stamp_buckets.iter().map(|v| v.len()).max().unwrap_or(0).max(1);
        d_qcb = cu.alloc(max_bucket * 8)?;
        d_qmk = cu.alloc(max_bucket)?;
        println!(
            "  --stamp: collected {n_kept} unique canonical states across {} traces (max bucket {max_bucket}) in {:.2}s (0 bytes temp disk!)",
            traces_csv.split(',').count(), ts0.elapsed().as_secs_f64()
        );
    }

    let (d_chain, chain_mask) = if let Some(ref cp) = chain_path {
        let cb = std::fs::read(cp)?;
        assert!(cb.len() % 4 == 0 && (cb.len() / 4).is_power_of_two(), "--chain file must be power-of-2 u32 vht");
        let n_slots = cb.len() / 4;
        let d = cu.alloc(cb.len())?;
        cu.upload(d, &cb)?;
        println!("  --chain: loaded {cp} ({:.2} MB, {n_slots} slots)", cb.len() as f64 / 1e6);
        (d, (n_slots - 1) as u32)
    } else {
        (cu.alloc(4)?, 0u32)
    };

    let (d_chain2, chain_mask2) = if let Some(ref cp) = chain2_path {
        let cb = std::fs::read(cp)?;
        assert!(cb.len() % 4 == 0 && (cb.len() / 4).is_power_of_two(), "--chain2 file must be power-of-2 u32 vht");
        let n_slots = cb.len() / 4;
        let d = cu.alloc(cb.len())?;
        cu.upload(d, &cb)?;
        println!("  --chain2: loaded {cp} ({:.2} MB, {n_slots} slots)", cb.len() as f64 / 1e6);
        (d, (n_slots - 1) as u32)
    } else {
        (cu.alloc(4)?, 0u32)
    };

    let n_i = x.n as i32;
    let nl_i = nl as i32;
    let m_i = m as i32;
    let hmax1_i = hmax1 as i32;
    let g_i = g as i32;
    let _write_mk_i = if maskout.is_some() { 1i32 } else { 0i32 };

    let (wr_tx, wr_handle) = if let Some(dir) = maskout.clone() {
        let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Vec<u8>)>(1);
        let h = std::thread::spawn(move || {
            for (hh, buf) in rx {
                if use_valmask {
                    std::fs::write(format!("{dir}/V{hh}.bin"), &buf).expect("write V");
                } else {
                    let n = buf.len();
                    let mut packed = vec![0u8; (n + 1) / 2];
                    packed.par_iter_mut().enumerate().for_each(|(i, y)| {
                        *y = buf[2 * i] | if 2 * i + 1 < n { buf[2 * i + 1] << 4 } else { 0 };
                    });
                    std::fs::write(format!("{dir}/L{hh}.bin"), &packed).expect("write L");
                }
            }
        });
        (Some(tx), Some(h))
    } else {
        (None, None)
    };

    let (mut v8_tx, v8_ret_rx, mut v8_handle) = if let Some(dir) = v8out.clone() {
        let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Vec<u8>)>(1);
        let (ret_tx, ret_rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(2);
        ret_tx.send(Vec::with_capacity(max_states)).unwrap();
        ret_tx.send(Vec::with_capacity(max_states)).unwrap();
        let jh = std::thread::spawn(move || -> anyhow::Result<()> {
            for (hh, buf) in rx {
                let path = format!("{dir}/U{hh}.bin");
                std::fs::write(&path, &buf)
                    .with_context(|| format!("writing {path} ({} bytes)", buf.len()))?;
                let _ = ret_tx.send(buf);
            }
            Ok(())
        });
        (Some(tx), Some(ret_rx), Some(jh))
    } else {
        (None, None, None)
    };

    for h in (1..=h_start).rev() {
        let len_h = x.len(h);
        if len_h == 0 {
            // Shift v2 <- v1, v1 <- empty
            std::mem::swap(&mut d_v1, &mut d_v2);
            has_v2 = has_v1;
            has_v1 = 0;
            continue;
        }
        let h_i = h as i32;
        let len_u64 = len_h as u64;

        // Pass A: writes into d_a using d_v1 (h+1) and d_v2 (h+2)
        let grid_a = ((len_h as u64 + 127) / 128) as u32;
        let mut pa = args!(
            h_i, len_u64, n_i, nl_i, m_i, hmax1_i, has_v1, has_v2,
            d_v1, d_v2, d_a,
            d_hs, d_idx, d_t, d_pre, d_pre_off, d_w, d_ldata, d_loff, d_lbase
        );
        cu.launch(k_a, grid_a, 128, 0, &mut pa)?;

        // Pass V: writes V0 directly into d_v2 (since h+2 is no longer needed!)
        let st_h = len_h * nl;
        let do_mk_h = if maskout.is_some() && h <= maskmaxh { if use_valmask { 2i32 } else { 1i32 } } else { 0i32 };
        let grid_v = ((st_h as u64 + 127) / 128) as u32;
        let mut pv = args!(
            h_i, len_u64, nl_i, m_i, hmax1_i, do_mk_h, eps_u16, g_i,
            d_chain, chain_mask, d_chain2, chain_mask2,
            d_a, d_v2, d_mk,
            d_rl, d_rr, d_fm, d_bm, d_lidx, d_symof,
            d_hs, d_idx, d_t, d_pre, d_pre_off, d_w, d_ldata, d_loff, d_lbase
        );
        cu.launch(k_v, grid_v, 128, 0, &mut pv)?;

        if do_mk_h != 0 {
            cu.sync()?;
            cu.download(d_mk, &mut mk_host[..st_h])?;
            let buf = mk_host[..st_h].to_vec();
            wr_tx.as_ref().unwrap().send((h, buf)).unwrap();
        }

        if v8out.is_some() {
            if do_mk_h == 0 {
                cu.sync()?;
            }
            let mut buf = match v8_ret_rx.as_ref().unwrap().recv() {
                Ok(b) => b,
                Err(_) => {
                    drop(v8_tx.take());
                    if let Some(jh) = v8_handle.take() {
                        jh.join().map_err(|_| anyhow::anyhow!("v8out writer thread panicked"))??;
                    }
                    anyhow::bail!("v8out writer thread exited unexpectedly");
                }
            };
            buf.resize(st_h, 0);
            if use_u8 {
                cu.download(d_v2, &mut buf[..st_h])?;
            } else {
                cu.download(d_v2, &mut v8_u16_host[..st_h])?;
                v8_u16_host[..st_h]
                    .par_iter()
                    .zip(buf[..st_h].par_iter_mut())
                    .for_each(|(&q16, dst)| {
                        *dst = encode_quad_u8(q16 as f64 / 65535.0);
                    });
            }
            if v8_tx.as_ref().unwrap().send((h, buf)).is_err() {
                drop(v8_tx.take());
                if let Some(jh) = v8_handle.take() {
                    jh.join().map_err(|_| anyhow::anyhow!("v8out writer thread panicked"))??;
                }
                anyhow::bail!("v8out writer thread closed channel");
            }
        }

        if stamp_cfg.is_some() && !stamp_buckets[h].is_empty() {
            let qb = &stamp_buckets[h];
            let nq = qb.len() as i32;
            cu.upload(d_qcb, qb)?;
            let g_st = ((qb.len() as u32) + 127) / 128;
            let mut ps = args!(
                h_i, nq, nl_i, m_i, hmax1_i, eps_u16, g_i,
                d_chain, chain_mask, d_chain2, chain_mask2,
                d_qcb, d_qmk, d_a,
                d_rl, d_rr, d_fm, d_lidx, d_symof,
                d_hs, d_idx, d_t, d_pre, d_pre_off, d_w
            );
            cu.launch(k_stamp, g_st, 128, 0, &mut ps)?;
            cu.sync()?;
            let mut qmk = vec![0u8; qb.len()];
            cu.download(d_qmk, &mut qmk)?;
            for (&cb, &vc) in qb.iter().zip(&qmk) {
                let cm = (vc & 0xF) as u32;
                if cm != 0 && insert_ht(&mut stamp_ht, stamp_hmask, cb, cm) {
                    stamp_inserted += 1;
                }
                if vc != 0 {
                    let hh = mix64(cb);
                    let slot = (hh & stamp_hmask) as usize;
                    let mut tag24 = (hh >> 40) as u32;
                    if tag24 == 0 { tag24 = 1; }
                    let ventry = (tag24 << 8) | (vc as u32);
                    for p in 0..4 {
                        let i = (slot + p) & (stamp_hmask as usize);
                        if stamp_vht[i] == 0 { stamp_vht[i] = ventry; stamp_v_inserted += 1; break; }
                        if (stamp_vht[i] >> 8) == tag24 { break; }
                    }
                }
            }
        }

        if h == 2 {
            cu.sync()?;
            if use_u8 { cu.download(d_v2, &mut h_v2_u8)?; for i in 0..h_v2.len() { h_v2[i] = h_v2_u8[i] as u16; } }
            else { cu.download(d_v2, &mut h_v2)?; }
        } else if h == 1 {
            cu.sync()?;
            if use_u8 { cu.download(d_v2, &mut h_v1_u8)?; for i in 0..h_v1.len() { h_v1[i] = h_v1_u8[i] as u16; } }
            else { cu.download(d_v2, &mut h_v1)?; }
        }

        // Rotate: new v1 = old d_v2 (just computed V0!), new v2 = old d_v1!
        std::mem::swap(&mut d_v1, &mut d_v2);
        has_v2 = has_v1;
        has_v1 = 1;

        done_states += st_h as u64;
        let sec = t0.elapsed().as_secs();
        if sec >= last_sec + 15 {
            cu.sync()?;
            last_sec = t0.elapsed().as_secs();
            println!("  h={h:4}, {:5.1}% ({:.2e} st/s, {last_sec}s)", 100.0 * done_states as f64 / total_states as f64, done_states as f64 / t0.elapsed().as_secs_f64());
        }
    }
    cu.sync()?;
    drop(wr_tx);
    if let Some(jh) = wr_handle { jh.join().unwrap(); }
    drop(v8_tx.take());
    if let Some(jh) = v8_handle.take() {
        jh.join().map_err(|_| anyhow::anyhow!("v8out writer thread panicked"))??;
    }
    let el = t0.elapsed().as_secs_f64();
    println!("SOLVED ON GPU in {:.2}s ({:.2e} states/sec)!", el, total_states as f64 / el);

    let decode_v = |q: u16| -> f64 {
        if use_u8 {
            let r = (255.0 - q as f64) / 255.0;
            1.0 - r * r
        } else {
            q as f64 / 65535.0
        }
    };
    let start = |l: usize| -> f64 {
        (0..x.n).map(|j| {
            let v1 = decode_v(h_v1[x.rank(1, 1 << (4 * j)) * nl + l]);
            let v2 = decode_v(h_v2[x.rank(2, 2 << (4 * j)) * nl + l]);
            0.9 * v1 + 0.1 * v2
        }).sum::<f64>() / x.n as f64
    };
    let mut v: Vec<(f64, usize)> = (0..nl).map(|l| (start(l), l)).collect();
    v.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
    let show = |m: u32| (0..4).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/");
    println!("start value: best {:.5}, median {:.5}, worst {:.5}", v[0].0, v[nl / 2].0, v[nl - 1].0);
    for (val, l) in v.iter().take(12) {
        println!("   {:.5}  {}", val, show(x.masks[*l]));
    }
    if let Some((_, ref out_ht, _)) = stamp_cfg {
        let mut fh = std::io::BufWriter::new(std::fs::File::create(out_ht)?);
        let bytes = unsafe { std::slice::from_raw_parts(stamp_ht.as_ptr() as *const u8, stamp_ht.len() * 4) };
        fh.write_all(bytes)?;
        fh.flush()?;
        let vpath = format!("{out_ht}.vht");
        let mut vf = std::io::BufWriter::new(std::fs::File::create(&vpath)?);
        let vbytes = unsafe { std::slice::from_raw_parts(stamp_vht.as_ptr() as *const u8, stamp_vht.len() * 4) };
        vf.write_all(vbytes)?;
        vf.flush()?;
        println!(
            "Wrote zero-disk distilled GPU HT: {out_ht} ({:.2} MB, {stamp_inserted}/{} = {:.1}% load) + {vpath} ({stamp_v_inserted} vht)",
            bytes.len() as f64 / 1e6, stamp_ht.len(), 100.0 * stamp_inserted as f64 / stamp_ht.len() as f64
        );
    }
    Ok(())
}
