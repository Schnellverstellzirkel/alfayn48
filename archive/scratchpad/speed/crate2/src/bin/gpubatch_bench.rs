//! gpubatch_bench: what a GPU move server can give the 3-ply network search (speed agent, 2026-11-17).
//!   gpubatch_bench WEIGHTS NET POOL GAMES STEPS [--check K] [--cpu]
//! GAMES games from the pool are in flight at once. One step = one move of every game:
//!   collect  on the CPU, for every game: the four moves, every new tile, every reply: the distinct afterstates two
//!            moves down (the chance nodes of depth 1 of the 3-ply search)
//!   gpu      one request to the GPU leaf server (src/gpuleaf.rs, kind 1): the last chance layer of every such node
//!   combine  on the CPU: the maxima and the weighted sums of the two upper layers, in the order of Search::fchance
//! --check K: on the first step, the scores of the first K games are compared with Search::scores(b, 3) bit for bit.
//! --cpu: the same games and steps with the CPU search alone (rayon), for the moves per second on the same boards.
use g2048::{board::*, gpuleaf::GpuLeaf, net::Net, search::Search};
use rayon::prelude::*;
use std::time::Instant;
struct Plan { d: [bool; 4], r: [u32; 4], x: [u64; 4], ne: [u32; 4], item: Vec<(u32, u32, u8)> }   // item: (node, reward, replies of this new tile) per reply, in order
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (games, steps): (usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let check: usize = a.iter().position(|x| x == "--check").map_or(0, |i| a[i + 1].parse().unwrap());
    let net = Net::load(&a[1], &a[2]); let tb = Tables::new();
    let mut b: Vec<u64> = pool[..games].to_vec(); let mut rng: Vec<Rng> = (0..games).map(|g| Rng(0x9E3779B97F4A7C15u64.wrapping_mul(g as u64 + 1))).collect();
    if a.iter().any(|x| x == "--cpu") {
        let t = Instant::now();
        let moves: u64 = b.par_iter().zip(rng.par_iter_mut()).map(|(&b0, rng)| { let s = Search::new(&net, &tb); let (mut b, mut n) = (b0, 0u64);
            for _ in 0..steps { let Some((x, _, _)) = s.choose(b, 3) else { break }; b = spawn(x, rng); n += 1; } n }).sum();
        let dt = t.elapsed().as_secs_f64();
        println!("cpu search: {moves} moves in {dt:.2} s = {:.0} moves per second on {} threads", moves as f64 / dt, rayon::current_num_threads()); return;
    }
    let gpu = GpuLeaf::start(&net, &a[2]).unwrap();
    let (mut tc, mut tg, mut tm, mut moves, mut nodes, mut raw) = (0f64, 0f64, 0f64, 0u64, 0u64, 0u64);
    for step in 0..steps {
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
        let vals = if list.is_empty() { Vec::new() } else { gpu.eval(1, list) };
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
        if step == 0 && check > 0 { let s = Search::new(&net, &tb); let mut bad = 0;
            for g in 0..check.min(games) { let c = s.scores(b[g], 3); if (0..4).any(|d| c[d].map(f32::to_bits) != sc[g][d].map(f32::to_bits)) { bad += 1; if bad <= 2 { println!("   game {g}: cpu {:?} gpu {:?}", c, sc[g]); } } }
            println!("check: {} of {} boards differ from Search::scores(b, 3)", bad, check.min(games)); }
        for g in 0..games { if b[g] == 0 { continue; } let mut best: Option<(f32, usize)> = None;
            for d in 0..4 { if let Some(v) = sc[g][d] { if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); } } }
            match best { None => b[g] = 0, Some((_, d)) => { let x = per[g].0.x[d]; if max_exp(x) >= 15 { b[g] = 0; } else { b[g] = spawn(x, &mut rng[g]); } moves += 1; } } }
        tc += (t1 - t0).as_secs_f64(); tg += (t2 - t1).as_secs_f64(); tm += (t3 - t2).as_secs_f64();
    }
    let tot = tc + tg + tm;
    println!("gpu batch: {moves} moves in {tot:.2} s = {:.0} moves per second | collect {tc:.2} s, gpu {tg:.2} s, combine {tm:.2} s | {:.0} chance nodes per move, {:.0} distinct ({:.0} nodes per second on the GPU) | {} threads on the CPU side",
        moves as f64 / tot, raw as f64 / moves as f64, nodes as f64 / moves as f64, nodes as f64 / tg, rayon::current_num_threads());
}
