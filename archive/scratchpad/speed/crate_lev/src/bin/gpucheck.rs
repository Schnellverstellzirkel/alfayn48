//! gpucheck: the values of the GPU move server against the CPU search, bit for bit, on real boards (speed agent, 2026-11-17).
//!   gpucheck WEIGHTS NET POOL GAMES STEPS [--nocheck]      (environment of the network set)
//! GAMES games from the pool advance STEPS moves in lockstep. At every step:
//!   - the distinct chance nodes of depth 1 under all the boards go to the GPU in one request (src/fastgpu.rs, kind 1) and
//!     every value is compared with Search::after_v(node, 3, 1) (the CPU's flast);
//!   - the same boards go as leaves (kind 0) and are compared with Net::v;
//!   - the scores of the four moves of every game, built on the CPU from the GPU values in the order of Search::fbest
//!     and Search::fchance, are compared with Search::scores(board, 3).
//! Then the game plays the best move and takes a new tile. The last line gives the counts and, after them, the times.
//! --nocheck: no comparison (for the moves per second of the batch path alone).
use g2048::{board::*, fastgpu::GpuNodes, net::Net, search::Search};
use rayon::prelude::*;
use std::time::Instant;
struct Plan { d: [bool; 4], r: [u32; 4], x: [u64; 4], ne: [u32; 4], item: Vec<(u32, u32, u8)> }   // item: (node, reward, replies of this new tile) per reply, in order
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (games, steps): (usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let check = !a.iter().any(|x| x == "--nocheck");
    let ms = pool[..games].iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap();
    let (net, _) = Net::load_from_sum(&a[1], &a[2], ms); let tb = Tables::new();
    let mut b: Vec<u64> = pool[..games].to_vec(); let mut rng: Vec<Rng> = (0..games).map(|g| Rng(0x9E3779B97F4A7C15u64.wrapping_mul(g as u64 + 1))).collect();
    let gpu = GpuNodes::start(&net, &a[2]).unwrap();
    let (mut n1, mut bad1, mut n0, mut bad0, mut ns, mut bads) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut tc, mut tg, mut tm, mut moves, mut nodes, mut raw) = (0f64, 0f64, 0f64, 0u64, 0u64, 0u64);
    for _step in 0..steps {
        let t0 = Instant::now();
        // collect: per game the list of replies; the afterstates get their index in one table for the whole step
        let per: Vec<(Plan, Vec<u64>)> = b.par_iter().map(|&s0| { let mut p = Plan { d: [false; 4], r: [0; 4], x: [0; 4], ne: [0; 4], item: Vec::new() }; let mut xs = Vec::new();
            if s0 == 0 { return (p, xs); }
            for d in 0..4 { let (x, r) = tb.mv(s0, d); if x == s0 { continue; } p.d[d] = true; p.r[d] = r; p.x[d] = x; p.ne[d] = count_empty(x);
                let sp = tb.spawned(x);
                for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for tile in [1u64, 2] { let s = x | tile << (4 * i); let (x4, r4) = tb.mv4(&sp, i, tile);
                    let k = (0..4).filter(|&q| x4[q] != s).count() as u8; if k == 0 { p.item.push((u32::MAX, 0, 0)); }
                    for q in 0..4 { if x4[q] != s { p.item.push((xs.len() as u32, r4[q], k)); xs.push(x4[q]); } } } } }
            (p, xs) }).collect();
        let mut index: std::collections::HashMap<u64, u32> = std::collections::HashMap::with_capacity(games * 128); let mut list: Vec<u64> = Vec::new();
        let maps: Vec<Vec<u32>> = per.iter().map(|(_, xs)| xs.iter().map(|&x| *index.entry(x).or_insert_with(|| { list.push(x); list.len() as u32 - 1 })).collect()).collect();
        raw += per.iter().map(|x| x.1.len() as u64).sum::<u64>(); nodes += list.len() as u64;
        let t1 = Instant::now();
        let vals = if list.is_empty() { Vec::new() } else { gpu.eval(1, list.clone()) };
        let t2 = Instant::now();
        // combine: fbest of depth 1 over the replies, fchance of depth 2 over the new tiles, then the best move
        let sc: Vec<[Option<f32>; 4]> = per.par_iter().zip(maps.par_iter()).map(|((p, _), m)| { let mut o = [None; 4]; let mut j = 0usize;
            for d in 0..4 { if !p.d[d] { continue; } let mut sum = 0f64;
                for k in 0..2 * p.ne[d] as usize { let it = p.item[j]; let mut best: Option<f32> = None;
                    if it.2 == 0 { j += 1; } else { for _ in 0..it.2 { let (n, r, _) = p.item[j]; let v = r as f32 + vals[m[n as usize] as usize]; if best.map_or(true, |bv| v > bv) { best = Some(v); } j += 1; } }
                    sum += (if k & 1 == 0 { 0.9f64 } else { 0.1f64 }) * best.unwrap_or(0.0) as f64; }
                o[d] = Some(p.r[d] as f32 + (sum / p.ne[d] as f64) as f32); }
            o }).collect();
        let t3 = Instant::now();
        if check && !list.is_empty() {
            let cpu1: Vec<f32> = list.par_iter().map(|&x| Search::new(&net, &tb).after_v(x, 3, 1)).collect();
            n1 += list.len() as u64; bad1 += cpu1.iter().zip(&vals).filter(|(x, y)| x.to_bits() != y.to_bits()).count() as u64;
            let g0 = gpu.eval(0, list.clone()); let cpu0: Vec<f32> = list.par_iter().map(|&x| net.v(x)).collect();
            n0 += list.len() as u64; bad0 += cpu0.iter().zip(&g0).filter(|(x, y)| x.to_bits() != y.to_bits()).count() as u64;
            let cs: Vec<[Option<f32>; 4]> = b.par_iter().map(|&s0| if s0 == 0 { [None; 4] } else { Search::new(&net, &tb).scores(s0, 3) }).collect();
            for g in 0..games { if b[g] == 0 { continue; } ns += 1; if (0..4).any(|d| cs[g][d].map(f32::to_bits) != sc[g][d].map(f32::to_bits)) { bads += 1; if bads <= 2 { println!("   board {:016x}: cpu {:?} gpu {:?}", b[g], cs[g], sc[g]); } } }
        }
        for g in 0..games { if b[g] == 0 { continue; } let mut best: Option<(f32, usize)> = None;
            for d in 0..4 { if let Some(v) = sc[g][d] { if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); } } }
            match best { None => b[g] = 0, Some((_, d)) => { let x = per[g].0.x[d]; if max_exp(x) >= 15 { b[g] = 0; } else { b[g] = spawn(x, &mut rng[g]); } moves += 1; } } }
        tc += (t1 - t0).as_secs_f64(); tg += (t2 - t1).as_secs_f64(); tm += (t3 - t2).as_secs_f64();
    }
    let tot = tc + tg + tm;
    if check { println!("gpucheck: chance nodes of depth 1: {bad1} of {n1} differ from Search::after_v | leaf values: {bad0} of {n0} differ from Net::v | 3-ply scores of the boards: {bads} of {ns} boards differ from Search::scores"); }
    println!("gpu batch: {moves} moves in {tot:.2} s = {:.0} moves per second | collect {tc:.2} s, gpu {tg:.2} s, combine {tm:.2} s | {:.0} chance nodes per move, {:.0} distinct ({:.0} nodes per second on the GPU) | {} threads on the CPU side",
        moves as f64 / tot, raw as f64 / moves as f64, nodes as f64 / moves as f64, nodes as f64 / tg, rayon::current_num_threads());
}
