//! distill_blk_ht: Distills a solved `blk_gpu --maskout DIR` directory into a compact
//! 10-nanosecond GPU-resident Exact Anonymous-Wall Hash Table (4 bytes/slot, sorted by visit frequency!).
//! Usage: distill_blk_ht MASK_DIR OUT_HT.bin POW2_SLOTS N_ROLLOUTS [POOL_BIN]
use g2048::blkt::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::io::Write;
use std::os::unix::fs::FileExt;
use std::time::Instant;

#[inline(always)]
fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[inline(always)]
fn canon_board(b: u64) -> (u64, usize) {
    let mut best = b;
    let mut bk = 0usize;
    for k in 1..8 {
        let s = fsym(b, k);
        if s < best { best = s; bk = k; }
    }
    (best, bk)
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
        if cur == 0 {
            ht[i] = entry;
            return true;
        }
        if (cur >> 4) == tag {
            return false;
        }
    }
    false
}

#[inline(always)]
fn rng_next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0xa0761d6478bd642f);
    let t = (*s as u128).wrapping_mul((*s ^ 0xe7037ed1a0b428db) as u128);
    (t as u64) ^ ((t >> 64) as u64)
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("Usage: distill_blk_ht MASK_DIR OUT_HT.bin POW2_SLOTS N_ROLLOUTS [POOL_BIN]");
        std::process::exit(1);
    }
    let dir = &a[1];
    let out_path = &a[2];
    let pow2: u32 = a[3].parse()?;
    let n_rollouts: usize = a[4].parse()?;
    let pool_path = a.get(5);

    let t0 = Instant::now();
    let meta = std::fs::read_to_string(format!("{dir}/meta.txt"))?;
    let mut lines = meta.lines();
    let p: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
    let (rows, g, k, usesym, nl): (usize, usize, usize, bool, usize) = (
        p[0].parse()?, p[1].parse()?, p[2].parse()?, p[3] == "1", p[4].parse()?
    );
    let only: Option<Vec<u32>> = lines.next().and_then(|l| {
        let v: Vec<u32> = l.split(',').filter(|s| !s.is_empty()).map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
        if v.is_empty() { None } else { Some(v) }
    });
    let x = Blk::new(rows, g, k, only, usesym);
    assert_eq!(x.nl, nl);

    let vfiles: Vec<Option<std::fs::File>> = (0..=x.hmax)
        .map(|h| std::fs::File::open(format!("{dir}/V{h}.bin")).ok())
        .collect();
    let has_valmask = vfiles.iter().any(|f| f.is_some());
    let files: Vec<Option<std::fs::File>> = if has_valmask {
        vfiles
    } else {
        (0..=x.hmax).map(|h| std::fs::File::open(format!("{dir}/L{h}.bin")).ok()).collect()
    };

    let pool_boards: Vec<u64> = if let Some(pp) = pool_path {
        let raw = std::fs::read(pp)?;
        raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect()
    } else {
        Vec::new()
    };

    println!(
        "distill_blk_ht: dir={dir} (G={g}, K={k}, nl={nl}, valmask={has_valmask}) | rollouts={n_rollouts} | pool={} | slots=2^{pow2} ({:.2} MB)",
        pool_boards.len(), ((1usize << pow2) * 4) as f64 / 1e6
    );

    let lookup_val_mask = |b: u64, h: usize| -> (u8, u8) {
        if h == 0 || h > x.hmax { return (0, 0); }
        unsafe {
            let (tb, l) = x.canon(b);
            if l == u32::MAX as usize { return (0, 0); }
            let Some(ref f) = files[h] else { return (0, 0); };
            let i = x.rank(h, std::arch::x86_64::_pext_u64(tb, x.fm[l])) * x.nl + l;
            let mut buf = [0u8; 1];
            if has_valmask {
                if f.read_exact_at(&mut buf, i as u64).is_err() { return (0, 0); }
                ((buf[0] >> 4) & 15, buf[0] & 15)
            } else {
                if f.read_exact_at(&mut buf, (i / 2) as u64).is_err() { return (0, 0); }
                (0, (buf[0] >> (4 * (i & 1))) & 15)
            }
        }
    };

    let n_threads = rayon::current_num_threads();
    let per_thread = (n_rollouts + n_threads - 1) / n_threads;

    let maps: Vec<(HashMap<u64, (u32, u8)>, usize, usize)> = (0..n_threads).into_par_iter().map(|tid| {
        let mut rng = 0x9e3779b97f4a7c15u64 ^ ((tid as u64 + 1).wrapping_mul(0xbf58476d1ce4e5b9));
        let mut counts: HashMap<u64, (u32, u8)> = HashMap::with_capacity(500_000);
        let mut wins = 0usize;
        let mut total_steps = 0usize;

        for r in 0..per_thread {
            // Start from either a real pool board (masked) or a random layout in x.masks with 1 spawn
            let mut b: u64 = if !pool_boards.is_empty() && (r & 3) == 0 {
                let rb = pool_boards[(rng_next(&mut rng) as usize) % pool_boards.len()];
                let mut bb = 0u64;
                let mut nb = 0usize;
                for i in 0..16 {
                    let e = ((rb >> (4 * i)) & 15) as usize;
                    if e >= g { bb |= X << (4 * i); nb += 1; } else { bb |= (e as u64) << (4 * i); }
                }
                if nb == k {
                    let (tb, l) = unsafe { x.canon(bb) };
                    if l != u32::MAX as usize { tb } else { 0 }
                } else { 0 }
            } else { 0 };

            if b == 0 {
                let l = (rng_next(&mut rng) as usize) % x.nl;
                let bm = x.bm[l];
                b = bm;
                let mut emp = [0usize; 16];
                let mut ne = 0usize;
                for i in 0..16 { if ((bm >> (4 * i)) & 15) == 0 { emp[ne] = i; ne += 1; } }
                // For valmask distillation, seed 30% of rollouts with pre-staged mid tiles so chained
                // stage-boundary probes (entering with 256+128+64 or 512+256+128!) hit >99%!
                if has_valmask && (r % 10) < 3 && g >= 7 {
                    let n_stage = 1 + ((rng_next(&mut rng) as usize) % 3);
                    for s_idx in 0..n_stage {
                        if ne <= 2 { break; }
                        let e_pick = (rng_next(&mut rng) as usize) % ne;
                        let pos = emp[e_pick];
                        emp.swap(e_pick, ne - 1);
                        ne -= 1;
                        let tile_exp = (g - 1 - s_idx).max(4) as u64;
                        b |= tile_exp << (4 * pos);
                    }
                }
                let pos = emp[(rng_next(&mut rng) as usize) % ne];
                let tile = if (rng_next(&mut rng) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
                b |= tile << (4 * pos);
            }

            let mut h: usize = (0..16).map(|i| { let e = ((b >> (4 * i)) & 15) as usize; if e == 15 { 0 } else { hv(e) } }).sum();

            for _ in 0..1024 {
                let (val4, mask) = lookup_val_mask(b, h);
                // Find canonical board and canonical move mask
                let (tb, l) = unsafe { x.canon(b) };
                if l == u32::MAX as usize { break; }

                let mut chosen_d = 4usize;
                let mut won = false;

                if mask != 0 {
                    // Record canonical board + canonical optimal move mask (plus val4 in high nibble!)
                    let (cb, bk) = canon_board(tb);
                    let mut opt_after = [0u64; 4];
                    let mut n_opt = 0usize;
                    for d in 0..4 {
                        if (mask >> d) & 1 != 0 {
                            let (ab, w) = unsafe { x.mv(tb, d) };
                            if ab != tb {
                                if w { won = true; }
                                opt_after[n_opt] = fsym(ab, bk);
                                n_opt += 1;
                            }
                        }
                    }
                    let mut cmask = 0u8;
                    for cd in 0..4 {
                        let (ca, _) = unsafe { x.mv(cb, cd) };
                        if ca != cb && opt_after[..n_opt].contains(&ca) {
                            cmask |= 1u8 << cd;
                        }
                    }
                    if cmask != 0 {
                        let packed_vc = (val4 << 4) | cmask;
                        let e = counts.entry(cb).or_insert((0, packed_vc));
                        e.0 = e.0.saturating_add(1);
                    }
                    // Pick a random optimal move from mask (explores ties!)
                    let mut opts = [0usize; 4];
                    let mut no = 0usize;
                    for d in 0..4 { if (mask >> d) & 1 != 0 { opts[no] = d; no += 1; } }
                    if no > 0 { chosen_d = opts[(rng_next(&mut rng) as usize) % no]; }
                } else {
                    // mask == 0 means all legal moves are tied (or lost); still record val4 for .vht!
                    if has_valmask && val4 > 0 {
                        let (cb, _) = canon_board(tb);
                        let e = counts.entry(cb).or_insert((0, val4 << 4));
                        e.0 = e.0.saturating_add(1);
                    }
                    for d in 0..4 {
                        let (ab, w) = unsafe { x.mv(tb, d) };
                        if ab != tb && w { chosen_d = d; won = true; break; }
                    }
                    if chosen_d == 4 {
                        let mut leg = [0usize; 4];
                        let mut nl_m = 0usize;
                        for d in 0..4 {
                            let (ab, _) = unsafe { x.mv(tb, d) };
                            if ab != tb && unsafe { x.canon(ab).1 } != u32::MAX as usize {
                                leg[nl_m] = d; nl_m += 1;
                            }
                        }
                        if nl_m > 0 { chosen_d = leg[(rng_next(&mut rng) as usize) % nl_m]; }
                    }
                }

                if chosen_d == 4 { break; }
                let (nb, w) = unsafe { x.mv(tb, chosen_d) };
                total_steps += 1;
                if w || won { wins += 1; break; }

                // Spawn a new tile
                let mut emp = [0usize; 16];
                let mut ne = 0usize;
                for i in 0..16 { if ((nb >> (4 * i)) & 15) == 0 { emp[ne] = i; ne += 1; } }
                if ne == 0 { break; }
                let pos = emp[(rng_next(&mut rng) as usize) % ne];
                let is4 = (rng_next(&mut rng) & 0xFFFF) < 6554;
                b = nb | ((if is4 { 2u64 } else { 1u64 }) << (4 * pos));
                h += if is4 { 2 } else { 1 };
            }
        }
        (counts, wins, total_steps)
    }).collect();

    let mut merged: HashMap<u64, (u32, u8)> = HashMap::with_capacity(8_000_000);
    let (mut tot_wins, mut tot_steps) = (0usize, 0usize);
    for (m, w, s) in maps {
        tot_wins += w;
        tot_steps += s;
        for (k, (cnt, cm)) in m {
            let e = merged.entry(k).or_insert((0, cm));
            e.0 = e.0.saturating_add(cnt);
        }
    }
    println!(
        "Rollouts done in {:.2}s: win={:.2}% ({tot_wins}/{}), unique advised states={}, total_steps={}",
        t0.elapsed().as_secs_f64(),
        100.0 * tot_wins as f64 / (per_thread * n_threads) as f64,
        per_thread * n_threads,
        merged.len(),
        tot_steps
    );

    // Sort by visit count descending so the most-visited optimal-play states ALWAYS win hash slots!
    let mut items: Vec<(u32, u64, u8)> = merged.into_iter().map(|(cb, (cnt, cm))| (cnt, cb, cm)).collect();
    items.par_sort_unstable_by(|a, b| b.0.cmp(&a.0));

    let n_slots = 1usize << pow2;
    let hmask = (n_slots - 1) as u64;
    let max_entries = (n_slots * 70) / 100;
    let mut ht = vec![0u32; n_slots];
    let mut vht = if has_valmask { vec![0u32; n_slots] } else { Vec::new() };
    let mut inserted = 0usize;
    let mut v_inserted = 0usize;
    let mut covered_visits = 0u64;
    let total_visits: u64 = items.iter().map(|x| x.0 as u64).sum();

    for (cnt, cb, vc) in items {
        let cm = (vc & 0xF) as u32;
        if cm != 0 && inserted < max_entries {
            if insert_ht(&mut ht, hmask, cb, cm) {
                inserted += 1;
                covered_visits += cnt as u64;
            }
        }
        if has_valmask && v_inserted < max_entries {
            let h = mix64(cb);
            let slot = (h & hmask) as usize;
            let mut tag24 = (h >> 40) as u32;
            if tag24 == 0 { tag24 = 1; }
            let ventry = (tag24 << 8) | (vc as u32);
            for p in 0..4 {
                let i = (slot + p) & (hmask as usize);
                if vht[i] == 0 { vht[i] = ventry; v_inserted += 1; break; }
                if (vht[i] >> 8) == tag24 { break; }
            }
        }
        if inserted >= max_entries && (!has_valmask || v_inserted >= max_entries) { break; }
    }

    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(ht.as_ptr() as *const u8, ht.len() * 4) };
    fh.write_all(bytes)?;
    fh.flush()?;
    if has_valmask {
        let vpath = format!("{out_path}.vht");
        let mut vf = std::io::BufWriter::new(std::fs::File::create(&vpath)?);
        let vbytes = unsafe { std::slice::from_raw_parts(vht.as_ptr() as *const u8, vht.len() * 4) };
        vf.write_all(vbytes)?;
        vf.flush()?;
        println!("Also wrote value-embedded {vpath} ({:.2} MB) for blk_gpu --chain!", vbytes.len() as f64 / 1e6);
    }
    println!(
        "Wrote {out_path} ({:.2} MB, {inserted}/{n_slots} = {:.1}% load, visit coverage = {:.2}%) in {:.2}s",
        bytes.len() as f64 / 1e6,
        100.0 * inserted as f64 / n_slots as f64,
        100.0 * covered_visits as f64 / total_visits.max(1) as f64,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
