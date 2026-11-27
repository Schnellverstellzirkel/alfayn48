//! How often does greedy play turn a board that just made 16384 into 32768? Plays fresh games until 16384 appears,
//! then counts the rest. Usage: from16k WEIGHTS NET GAMES
use g2048::board::*;
use rayon::prelude::*;
#[path = "play.rs"] #[allow(dead_code)] mod play;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = play::Net::load(&a[1], &a[2]);
    let n: usize = a[3].parse().unwrap();
    let t = Tables::new();
    let res: Vec<(bool, bool, u64)> = (0..n).into_par_iter().map(|g| {
        let mut rng = Rng(g as u64 * 7 + 1001);
        let mut b = new_game(&mut rng); let mut hit = false; let mut after = 0u64;
        while let Some((x, _, _)) = play::choose(&net, &t, b, 1) {
            b = spawn(x, &mut rng);
            if hit { after += 1; } else if max_exp(b) >= 14 { hit = true; }
        }
        (hit, max_exp(b) >= 15, after)
    }).collect();
    let hits = res.iter().filter(|r| r.0).count();
    let wins = res.iter().filter(|r| r.1).count();
    let mv: u64 = res.iter().filter(|r| r.0).map(|r| r.2).sum();
    println!("{n} games: {hits} reached 16384, {wins} then 32768 ({:.2}% of those); moves after 16384: {:.0} avg",
             wins as f64 / hits.max(1) as f64 * 100.0, mv as f64 / hits.max(1) as f64);
}
