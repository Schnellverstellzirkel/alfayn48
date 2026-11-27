//! Random-play throughput on the CPU: moves per second on 1 thread and on all threads.
use g2048::board::*;
use rayon::prelude::*;
use std::time::Instant;

fn play(t: &Tables, rng: &mut Rng, moves_budget: u64) -> (u64, u64) {
    let (mut moves, mut games) = (0u64, 0u64);
    let mut b = new_game(rng);
    while moves < moves_budget {
        let mut legal = [0u64; 4];
        let mut n = 0;
        for d in 0..4 {
            let (nb, _) = t.mv(b, d);
            if nb != b { legal[n] = nb; n += 1; }
        }
        if n == 0 { games += 1; b = new_game(rng); continue; }
        b = spawn(legal[rng.below(n as u32) as usize], rng);
        moves += 1;
    }
    (moves, games)
}

fn main() {
    let t = Tables::new();
    let per = 20_000_000u64;
    let t0 = Instant::now();
    let (m, g) = play(&t, &mut Rng(1), per);
    let dt = t0.elapsed().as_secs_f64();
    println!("1 thread: {:.1} M moves/s ({} games)", m as f64 / dt / 1e6, g);
    let n = rayon::current_num_threads();
    let t0 = Instant::now();
    let tot: u64 = (0..n).into_par_iter().map(|i| play(&t, &mut Rng(i as u64 + 7), per).0).sum();
    let dt = t0.elapsed().as_secs_f64();
    println!("{} threads: {:.1} M moves/s", n, tot as f64 / dt / 1e6);
}
