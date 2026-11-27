//! bandsearch WEIGHTS POOL GAMES SEED SPEC [CPROB]: pool games to the death or to the 32768 with a search whose depth
//! depends on the tile sum of the board. SPEC = p0,S1:p1,S2:p2,...: ply p0 at the start, ply p_i from tile sum S_i on.
//! "1,30720:3" plays 1-ply below a tile sum of 30720 and 3-ply from there. A ply can be a list by empty cells of the
//! board, "5/5/3/1": 5-ply with 0 or 1 empty cell, 3-ply with 2, 1-ply with 3 or more (the last entry repeats).
//! CPROB > 0 turns on the probability pruning of the search (a chance branch below that probability is searched one
//! more ply only).
//! --down SUM: tile downgrading at the root (Guei et al. 2021) for boards with a tile sum of SUM or more. If a tile
//! value below the largest tile is missing, every tile above the largest missing value is halved, the search runs on
//! that board, and the move it picks is played on the real board.
use g2048::{board::*, net::Net, search::{Search, LEAVES}};
use rayon::prelude::*;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
/// the board with every tile above the largest missing tile value halved (None when no value is missing)
fn down(b: u64) -> Option<u64> {
    let mut have = [false; 16]; for i in 0..16 { have[((b >> (4 * i)) & 0xF) as usize] = true; }
    let m = (1..max_exp(b) as u64).rev().find(|&e| !have[e as usize])?;
    Some((0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; (if e > m { e - 1 } else { e }) << (4 * i) }).sum())
}
fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    let dsum: u64 = match a.iter().position(|x| x == "--down") { Some(i) => { let v = a[i + 1].parse().unwrap(); a.drain(i..i + 2); v } None => u64::MAX };
    let net = Net::load(&a[1], "8x6"); let t = Tables::new();
    let games: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let mut spec: Vec<(u64, Vec<u32>)> = Vec::new();
    let plies = |q: &str| -> Vec<u32> { q.split('/').map(|x| x.parse().unwrap()).collect() };
    for (i, p) in a[5].split(',').enumerate() { if i == 0 { spec.push((0, plies(p))); } else { let (s, q) = p.split_once(':').unwrap(); spec.push((s.parse().unwrap(), plies(q))); } }
    let cprob: f32 = a.get(6).map_or(0.0, |s| s.parse().unwrap());
    let t0 = std::time::Instant::now();
    // progress on stderr: games done, wins so far and the rate, about 32 times per run
    let (done, wins) = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0)); let step = (pool.len() / 32).max(16);
    let r: Vec<(bool, u64, [u64; 16], u64, u64)> = (0..pool.len()).into_par_iter().map(|g| {
        let mut s = Search::new(&net, &t); s.cprob = cprob;
        let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = pool[g];
        let mut moves = 0u64; let mut nd = 0u64; let mut at = [0u64; 16]; let l0 = LEAVES.with(|c| c.get()); let mut won = false;
        loop {
            if max_exp(b) >= 15 { won = true; break; }
            let sum = tsum(b); let pl = &spec.iter().rev().find(|e| sum >= e.0).unwrap().1;
            let ne = (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count(); let ply = pl[ne.min(pl.len() - 1)];
            let root = if sum >= dsum { down(b).unwrap_or(b) } else { b };
            let Some((x, _, _)) = s.choose(root, ply) else { break };
            let x = if root != b { nd += 1; let d = (0..4).find(|&d| t.mv(root, d).0 == x).unwrap(); t.mv(b, d).0 } else { x };
            moves += 1; at[ply as usize] += 1;
            b = spawn(x, &mut rng);
        }
        let w = wins.fetch_add(won as usize, std::sync::atomic::Ordering::Relaxed) + won as usize; let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if k % step == 0 && k < pool.len() { eprintln!("progress {k}/{} games | 32768 {:.2}% so far ({w} wins) | {:.0} s", pool.len(), 100.0 * w as f64 / k as f64, t0.elapsed().as_secs_f64()); }
        (won, moves, at, LEAVES.with(|c| c.get()) - l0, nd)
    }).collect();
    let n = r.len() as f64; let p = r.iter().filter(|x| x.0).count() as f64 / n;
    let mv: u64 = r.iter().map(|x| x.1).sum(); let lv: u64 = r.iter().map(|x| x.3).sum();
    let shares: Vec<String> = (1..16).filter_map(|k| { let c: u64 = r.iter().map(|x| x.2[k]).sum(); if c > 0 { Some(format!("{k}-ply {:.2}%", 100.0 * c as f64 / mv as f64)) } else { None } }).collect();
    let nd: u64 = r.iter().map(|x| x.4).sum(); let dn = if dsum < u64::MAX { format!(", downgraded root from tile sum {dsum} ({:.1}% of the moves)", 100.0 * nd as f64 / mv as f64) } else { String::new() };
    println!("bandsearch {} | plies by tile sum {}{dn} | cprob {} | {} pool games, seed {seed} | 32768 {:.2}% +- {:.2} | moves: {} | {:.0} leaf evaluations per move | {:.2} s per game per core",
        a[1].rsplit('/').next().unwrap(), a[5], cprob, r.len(), 100.0 * p, 100.0 * (p * (1.0 - p) / n).sqrt(), shares.join(", "), lv as f64 / mv as f64, t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / n);
}
