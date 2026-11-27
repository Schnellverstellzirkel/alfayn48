//! vbpipe NET ARCH POOL GAMES MOVES ROUNDS (speed agent, 2026-11-20): the value batch of Net::v_batch_k as now (even rounds)
//! against prefetch one chunk ahead (odd rounds, net::VBPIPE), on the same games: the player's search (--fold, cprob 0.05,
//! ply 4 on boards with at most one empty cell, else 3). Prints the time and a checksum of the boards played per round.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (games, cap, rounds): (usize, u64, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let mut net = Net::load(&a[1], &a[2]); net.relabel(); let tb = Tables::new();
    let id0 = net.id;
    let sm = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    println!("after the load: {}", sm.lines().filter(|l| l.starts_with("AnonHugePages") || l.starts_with("FilePmdMapped") || l.starts_with("Rss")).map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(", "));
    for r in 0..rounds {
        net.id = id0 + 7919 * (r + 1);   // a new id per round: every thread clears its search tables on first use, so no round reuses another's values
        let pipe = std::env::var("VBPIPE_ALT").is_ok() && r % 2 == 1; g2048::net::VBPIPE.store(pipe, std::sync::atomic::Ordering::Relaxed);
        let t = std::time::Instant::now();
        let res: Vec<(u64, u64)> = (0..games).into_par_iter().map(|g| { let mut s = Search::new(&net, &tb); s.cprob = 0.05; let mut rng = Rng(0x9E3779B97F4A7C15u64.wrapping_mul(g as u64 + 1));
            let (mut b, mut n, mut h) = (pool[g], 0u64, 0u64);
            while n < cap { let ply = if count_empty(b) <= 1 { 4 } else { 3 }; let Some((x, _, _)) = s.choose(b, ply) else { break }; if max_exp(x) >= 15 { break; } b = spawn(x, &mut rng); n += 1; h = (h ^ b).wrapping_mul(0x100000001B3); }
            (n, h) }).collect();
        let dt = t.elapsed().as_secs_f64(); let moves: u64 = res.iter().map(|x| x.0).sum(); let sum = res.iter().fold(0u64, |s, x| s.wrapping_mul(31).wrapping_add(x.1));
        println!("round {r} {}: {moves} moves in {dt:.2} s = {:.0} moves/s, checksum {sum:016x}", if pipe { "pipe" } else { "now " }, moves as f64 / dt);
    }
    let sm = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    println!("after the rounds: {}", sm.lines().filter(|l| l.starts_with("AnonHugePages") || l.starts_with("FilePmdMapped") || l.starts_with("Rss")).map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(", "));
}
