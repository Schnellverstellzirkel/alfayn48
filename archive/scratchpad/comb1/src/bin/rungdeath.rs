//! rungdeath WEIGHTS POOL GAMES SEED [PLY]: games from pool boards to the death or to the 32768. For each tile-sum
//! threshold of the ladder (30720, 31744, 32256, ...: one more tile in the chain 16384, 8192, 4096, ...), the number
//! of games that reach it, the share of those that then make the 32768, and the share that reach the next threshold.
//! Third-table rules through the environment (G2048_SUMSPLIT, G2048_TIGHT), as bandsearch.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6"); let t = Tables::new();
    let games: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a.get(5).map_or(1, |s| s.parse().unwrap());
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let th: Vec<u64> = (0..12).map(|k| 32768 - (4096u64 >> k)).filter(|&x| x < 32768).collect();   // 28672, 30720, 31744, ...
    let r: Vec<(u64, bool, u64)> = (0..pool.len()).into_par_iter().map(|g| {
        let mut s = Search::new(&net, &t); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = pool[g];
        let start = tsum(b);
        loop {
            if max_exp(b) >= 15 { return (start, true, 32768); }
            let Some((x, _, _)) = s.choose(b, ply) else { return (start, false, tsum(b)) };
            b = spawn(x, &mut rng);
        }
    }).collect();
    println!("rungdeath {} | {} | {} games, seed {seed}, {ply}-ply | 32768 {:.2}%", a[1].rsplit('/').next().unwrap(), a[2].rsplit('/').next().unwrap(), r.len(), 100.0 * r.iter().filter(|x| x.1).count() as f64 / r.len() as f64);
    for (i, &s) in th.iter().enumerate() {
        // games that started below or at the threshold and reached it (alive with a tile sum of s or more, or won)
        let reach = r.iter().filter(|x| x.0 <= s && (x.1 || x.2 >= s)).count();
        if reach == 0 { continue; }
        let win = r.iter().filter(|x| x.0 <= s && x.1).count();
        let nx = th.get(i + 1).copied().unwrap_or(32768);
        let next = r.iter().filter(|x| x.0 <= s && (x.1 || x.2 >= nx)).count();
        println!("  tile sum {s:5}: reached by {reach:6} | then 32768 {:6.2}% | reach {nx:5}: {:6.2}% (deaths on this rung: {:5.2}% of all deaths)", 100.0 * win as f64 / reach as f64, 100.0 * next as f64 / reach as f64,
            100.0 * (reach - next) as f64 / r.iter().filter(|x| !x.1).count().max(1) as f64);
    }
}
