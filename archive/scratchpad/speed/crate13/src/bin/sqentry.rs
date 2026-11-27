//! Boards on which real games enter the squeeze region: lock 2^TOP .. 2^(TOP-5) in cells 0..5, free tiles below 2^(TOP-5).
//! Plays the network alone at PLY and prints, per entering game, the first board inside the region (hex, oriented)
//! and whether that game reached 2^(TOP+1).
//! sqentry WEIGHTS NET TOP GAMES SEED PLY
use g2048::{board::*, net::Net, search::Search, sq::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let top: u64 = a[3].parse().unwrap(); let games: u64 = a[4].parse().unwrap(); let seed: u64 = a[5].parse().unwrap(); let ply: u32 = a[6].parse().unwrap();
    let sq = Sq::new(top, std::ptr::null_mut(), &t, Some(&net));
    let res: Vec<Option<(u64, bool)>> = (0..games).into_par_iter().map(|g| {
        Search::clear_cache();
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut ent = None; let mut won = false;
        loop {
            if ent.is_none() { ent = sq.orient(b); }
            let Some((x, _, _)) = s.choose(b, ply) else { break };
            if max_exp(x) as u64 > top { won = true; break; }
            b = spawn(x, &mut rng);
        }
        ent.map(|e| (e, won))
    }).collect();
    for r in res.iter().flatten() { println!("{:016x} {}", r.0, r.1 as u8); }
}
