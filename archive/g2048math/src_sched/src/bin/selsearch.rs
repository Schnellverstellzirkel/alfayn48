//! selsearch WEIGHTS NET POOL GAMES SEED MIN MAX T R: a search that goes deeper only where one more ply changes the picture.
//! Plays GAMES games from the first boards of POOL (stops at the 32768; POOL = "-" plays whole games from the start).
//! At each board the search starts at MIN ply. Let m be the move of the k-ply search and m' the move of the
//! (k+1)-ply search. The search stops at k+1 plies and plays m' when both hold:
//!   - the (k+1)-ply search prefers m' to m by at most T points (T < 0: this test is off and a changed move never deepens),
//!   - the score of m' moved by at most R points between k and k+1 plies (R < 0: this test is off).
//! Otherwise it goes one ply deeper, up to MAX plies. MIN = MAX is the plain fixed-depth search.
//! See MATH.md Measurement 91: the gain of the 2-ply search over the 1-ply player sits in rare boards with a large advantage.
use g2048::{board::*, net::Net, search::{Search, LEAVES}};
use rayon::prelude::*;
fn arg(s: &[Option<f32>; 4]) -> Option<usize> { (0..4).filter(|&d| s[d].is_some()).max_by(|&i, &j| s[i].unwrap().partial_cmp(&s[j].unwrap()).unwrap()) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: usize = a[4].parse().unwrap(); let seed: u64 = a[5].parse().unwrap();
    let (min, max): (u32, u32) = (a[6].parse().unwrap(), a[7].parse().unwrap()); let (th, rh): (f32, f32) = (a[8].parse().unwrap(), a[9].parse().unwrap());
    let pool: Option<Vec<u64>> = if a[3] == "-" { None } else { Some(std::fs::read(&a[3]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect()) };
    let t0 = std::time::Instant::now();
    // per game: (made the 32768, moves, moves decided at each ply, leaf evaluations)
    let r: Vec<(bool, u64, [u64; 16], u64)> = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15));
        let mut b = match &pool { Some(p) => p[g], None => new_game(&mut rng) };
        let mut moves = 0u64; let mut at = [0u64; 16]; let l0 = LEAVES.with(|c| c.get()); let mut won = false;
        loop {
            if pool.is_some() && max_exp(b) >= 15 { won = true; break; }
            let mut k = min; let mut sc = s.scores(b, k); let Some(mut m) = arg(&sc) else { break };
            while k < max {
                let sn = s.scores(b, k + 1); let mn = arg(&sn).unwrap();
                let adv = sn[mn].unwrap() - sn[m].unwrap(); let shift = (sn[mn].unwrap() - sc[mn].unwrap()).abs();
                k += 1; m = mn; sc = sn;
                if !(th >= 0.0 && adv > th) && !(rh >= 0.0 && shift > rh) { break; }
            }
            at[k as usize] += 1; moves += 1;
            b = spawn(t.mv(b, m).0, &mut rng);
        }
        if pool.is_none() { won = max_exp(b) >= 15; }
        (won, moves, at, LEAVES.with(|c| c.get()) - l0)
    }).collect();
    let n = games as f64; let w = r.iter().filter(|x| x.0).count() as f64 / n; let mv: u64 = r.iter().map(|x| x.1).sum();
    let mut at = [0u64; 16]; for x in &r { for i in 0..16 { at[i] += x.2[i]; } }
    let lv: u64 = r.iter().map(|x| x.3).sum();
    println!("selsearch {} | {} | plies {min}..{max} T {th} R {rh} | {games} games | 32768 {:.2}% +- {:.2} | moves decided at ply {} | {:.0} leaf evaluations per move | {:.2} s per game per core",
        a[1].rsplit('/').next().unwrap(), if pool.is_some() { "pool" } else { "whole games" }, 100.0 * w, 100.0 * (w * (1.0 - w) / n).sqrt(),
        (1..16).filter(|&i| at[i] > 0).map(|i| format!("{i}: {:.2}%", 100.0 * at[i] as f64 / mv as f64)).collect::<Vec<_>>().join(", "),
        lv as f64 / mv as f64, t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / n);
}
