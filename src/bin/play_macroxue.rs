//! play_macroxue: 100% GPU-Resident 256 KB Macroxue Heuristic + Iterative cprob/pass_score Expectimax
//! + 67 MB GPU Exact Endgame Hash Table!
//! Total storage: 67.4 MB (>1,000x smaller than 68 GB), Total VRAM: ~80 MB (>125x less than 10.3 GB)!
//! Usage: play_macroxue NGAMES SEED [D_EARLY] [D_MID] [D_LATE] [P_EARLY] [P_MID] [P_LATE]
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

fn tile_score(r: u32) -> i32 {
    if r == 0 { 0 } else { (r as i32) << r }
}

fn build_score_map() -> Vec<f32> {
    let mut sm = vec![0.0f32; 65536];
    for i in 0..65536u32 {
        let l = [i & 15, (i >> 4) & 15, (i >> 8) & 15, (i >> 12) & 15];
        let mut sc = tile_score(l[0]);
        for x in 0..3 {
            let a = tile_score(l[x]);
            let b = tile_score(l[x + 1]);
            sc += if a >= b { a + b } else { (a - b) * 12 };
            if a == b { sc += a; }
        }
        sm[i as usize] = sc as f32;
    }
    sm
}

fn build_nneonneo_map() -> Vec<f32> {
    // Classic SOTA nneonneo 256 KB row/col heuristic (strong even at depth 3-5!)
    let mut sm = vec![0.0f32; 65536];
    for i in 0..65536u32 {
        let l = [i & 15, (i >> 4) & 15, (i >> 8) & 15, (i >> 12) & 15];
        let mut sum = 0.0f64;
        let mut empty = 0.0f64;
        let mut merges = 0.0f64;
        let mut prev = 0u32;
        let mut counter = 0u32;
        for &rank in &l {
            sum += (rank as f64).powf(3.5);
            if rank == 0 {
                empty += 1.0;
            } else {
                if prev == rank {
                    counter += 1;
                } else if counter > 0 {
                    merges += 1.0 + counter as f64;
                    counter = 0;
                }
                prev = rank;
            }
        }
        if counter > 0 {
            merges += 1.0 + counter as f64;
        }
        let mut mono_l = 0.0f64;
        let mut mono_r = 0.0f64;
        for x in 1..4 {
            let a = (l[x - 1] as f64).powf(4.0);
            let b = (l[x] as f64).powf(4.0);
            if l[x - 1] > l[x] { mono_l += a - b; } else { mono_r += b - a; }
        }
        let sc = 200000.0 + 270.0 * empty + 700.0 * merges - 47.0 * mono_l.min(mono_r) - 11.0 * sum;
        sm[i as usize] = sc as f32;
    }
    sm
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let ngames: usize = a[1].parse()?;
    let seed: u64 = a[2].parse()?;
    let d_early: i32 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(3);
    let d_mid: i32 = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(5);
    let d_late: i32 = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(7);
    let p_early: f32 = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(0.05);
    let p_mid: f32 = a.get(7).map(|s| s.parse().unwrap()).unwrap_or(0.002);
    let p_late: f32 = a.get(8).map(|s| s.parse().unwrap()).unwrap_or(0.0005);

    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/play_macroxue.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let use_nneonneo = std::env::var("G2048_HEUR").map(|v| v == "nneonneo").unwrap_or(false);
    let opts: Vec<&str> = if use_nneonneo { vec!["-DNNEONNEO"] } else { vec![] };
    let ks = cu.compile(&src, &["play_mx_step"], &opts)?;
    let k_step = &ks[0];

    let sm = if use_nneonneo { build_nneonneo_map() } else { build_score_map() };
    let dsm = cu.alloc(sm.len() * 4)?;
    cu.upload(dsm, &sm)?;

    let (deg, eg_mask, eg_mb) = if let Ok(eg_path) = std::env::var("G2048_EGHT") {
        let eg_bytes = std::fs::read(&eg_path)?;
        assert!(eg_bytes.len() % 4 == 0 && (eg_bytes.len() / 4).is_power_of_two());
        let n_slots = eg_bytes.len() / 4;
        let d = cu.alloc(eg_bytes.len())?;
        cu.upload(d, &eg_bytes)?;
        (d, (n_slots - 1) as u32, eg_bytes.len() as f64 / 1e6)
    } else {
        (cu.alloc(4)?, 0u32, 0.0)
    };

    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr) = (cu.alloc(131072)?, cu.alloc(131072)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?;

    println!(
        "play_macroxue: heuristic=0.26 MB + EGHT={eg_mb:.2} MB = {:.2} MB TOTAL | games={ngames} d={d_early}/{d_mid}/{d_late} p={p_early}/{p_mid}/{p_late}",
        0.26 + eg_mb
    );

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
    let dcnt = cu.alloc(8)?;
    let zeros = [0i32; 2];
    let mut cnts = [0i32; 2];
    let mut tot_eg = 0u64;

    let block = 64u32;
    let grid = ((ngames as u32) + block - 1) / block;
    let ng_i = ngames as i32;

    cu.sync()?;
    let t0 = Instant::now();
    loop {
        cu.upload(dcnt, &zeros)?;
        cu.launch(k_step, grid, block, 0, &mut args!(
            dstates, dsm, deg, eg_mask, dtl, dtr, ng_i,
            d_early, d_mid, d_late, p_early, p_mid, p_late, dcnt
        ))?;
        cu.sync()?;
        cu.download(dcnt, &mut cnts)?;
        tot_eg += cnts[1] as u64;
        if cnts[0] == 0 { break; }
    }
    let dt = t0.elapsed().as_secs_f64();
    cu.download(dstates, &mut states)?;

    let total_moves: u64 = states.iter().map(|s| s.moves as u64).sum();
    let avg_score = states.iter().map(|s| s.score as f64).sum::<f64>() / ngames as f64;
    let pct = |e: u32| 100.0 * states.iter().filter(|s| s.max_e >= e).count() as f64 / ngames as f64;
    println!(
        "RESULT ({ngames} games in {dt:.2}s): {:.1} games/s ({:.0} mv/s) | eg_hits:{tot_eg} | avg {:.0} | 2k:{:.1}% 4k:{:.1}% 8k:{:.1}% 16k:{:.1}% 32k:{:.2}%",
        ngames as f64 / dt, total_moves as f64 / dt,
        avg_score, pct(11), pct(12), pct(13), pct(14), pct(15)
    );
    Ok(())
}
