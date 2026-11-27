//! mkbandpool WEIGHTS POOL GAMES SEED PLY S OUT: play PLY-ply games from the pool and write the first board of each
//! game whose tile sum is S or more (no 32768 on it). Games that die before are dropped.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6"); let t = Tables::new();
    let games: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap(); let smin: u64 = a[6].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let out: Vec<u64> = (0..pool.len()).into_par_iter().filter_map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = pool[g];
        loop {
            if max_exp(b) >= 15 { return None; }
            if tsum(b) >= smin { return Some(b); }
            let (x, _, _) = s.choose(b, ply)?;
            b = spawn(x, &mut rng);
        }
    }).collect();
    let bytes: Vec<u8> = out.iter().flat_map(|b| b.to_le_bytes()).collect();
    std::fs::write(&a[7], bytes).unwrap();
    println!("mkbandpool {} | {}-ply from {} games of {} | first board with a tile sum of {} or more | {} boards ({:.2}%) written to {}", a[1].rsplit('/').next().unwrap(), ply, pool.len(), a[2].rsplit('/').next().unwrap(), smin, out.len(), 100.0 * out.len() as f64 / pool.len() as f64, a[7]);
}
