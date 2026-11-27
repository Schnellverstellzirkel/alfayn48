//! hybrid WEIGHTS NET GAMES SEED PLYS: play GAMES games with a search whose depth depends on the number of empty
//! cells of the board. PLYS = p0,p1,...: p_k is the ply at k empty cells and the last value holds for more cells.
//! "3,3,3,1" searches 3-ply with 2 or fewer empty cells and 1-ply otherwise.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    let plys: Vec<u32> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    let t0 = std::time::Instant::now();
    // progress on stderr about 32 times per run, so a stopped run still leaves a partial result
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    let (done, w14, w15) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)); let step = (games / 32).max(8);
    let r: Vec<(u64, u32, u64, [u64; 2])> = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut score = 0u64; let mut moves = 0u64; let mut deep = [0u64; 2];
        loop {
            let ply = plys[(count_empty(b) as usize).min(plys.len() - 1)];
            let Some((x, rr, _)) = s.choose(b, ply) else { break };
            score += rr as u64; moves += 1; deep[(ply > plys[plys.len() - 1]) as usize] += 1;
            b = spawn(x, &mut rng);
        }
        let e = max_exp(b) as u32;
        let a14 = w14.fetch_add((e >= 14) as u64, Relaxed) + (e >= 14) as u64; let a15 = w15.fetch_add((e >= 15) as u64, Relaxed) + (e >= 15) as u64; let k = done.fetch_add(1, Relaxed) + 1;
        if k % step == 0 && k < games { eprintln!("progress {k}/{games} games | 16384 {:.2}% | 32768 {:.2}% so far ({a15} wins) | {:.0} s", 100.0 * a14 as f64 / k as f64, 100.0 * a15 as f64 / k as f64, t0.elapsed().as_secs_f64()); }
        (score, e, moves, deep)
    }).collect();
    let n = games as f64; let rate = |e: u32| 100.0 * r.iter().filter(|x| x.1 >= e).count() as f64 / n;
    let mv: u64 = r.iter().map(|x| x.2).sum(); let dp: u64 = r.iter().map(|x| x.3[1]).sum();
    println!("plys {} | {games} games | score {:.0} | 16384 {:.2}% | 32768 {:.2}% | 65536 {:.2}% | {:.1}% of moves at another depth than the last | {:.2} s per game per core",
        a[5], r.iter().map(|x| x.0).sum::<u64>() as f64 / n, rate(14), rate(15), rate(16), 100.0 * dp as f64 / mv as f64, t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / n);
}
