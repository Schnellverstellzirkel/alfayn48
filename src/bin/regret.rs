//! regret WEIGHTS NET GAMES SEED DEPTH STEP: play GAMES games with the 1-ply player. At every STEP-th move in the
//! 16384 band, score every legal move by r + B_DEPTH(afterstate) (B_d = expectimax value with d more moves, leaves
//! by V). The regret of the greedy move is the best such score minus the score of the greedy move.
//! Output: how the regret is spread over the moves (many small losses or few large ones), per part of the band.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let depth: u32 = a[5].parse().unwrap(); let step: u64 = a[6].parse().unwrap();
    const NB: usize = 3; const NK: usize = 6; const W: usize = 4;   // per bucket: moves, regret sum, empty cells sum, legal moves sum
    let tsum = |b: u64| -> f64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << e } }).sum::<u64>() as f64 };
    let band = |b: u64| -> usize { let f = (tsum(b) - 16384.0) / 16384.0; if f < 0.5 { 0 } else if f < 0.9 { 1 } else { 2 } };
    let bucket = |r: f64| -> usize { if r <= 0.0 { 0 } else if r <= 100.0 { 1 } else if r <= 1000.0 { 2 } else if r <= 10000.0 { 3 } else if r <= 50000.0 { 4 } else { 5 } };
    let acc = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut out = vec![[[0.0f64; W]; NK]; NB]; let mut k = 0u64;
        while let Some((x, _, _)) = s.choose(b, 1) {
            if max_exp(x) == 14 { k += 1; if k % step == 0 {
                let mut best = f64::MIN; let mut taken = 0.0; let mut legal = 0.0;
                for d in 0..4 { let (z, rr) = t.mv(b, d); if z == b { continue; } legal += 1.0; let q = rr as f64 + s.chance(z, depth) as f64; if q > best { best = q; } if z == x { taken = q; } }
                let r = best - taken; let o = &mut out[band(x)][bucket(r)];
                o[0] += 1.0; o[1] += r; o[2] += count_empty(b) as f64; o[3] += legal;
            } }
            b = spawn(x, &mut rng);
        }
        (out, (max_exp(b) >= 15) as u64)
    }).reduce(|| (vec![[[0.0f64; W]; NK]; NB], 0), |mut p, q| { for i in 0..NB { for j in 0..NK { for w in 0..W { p.0[i][j][w] += q.0[i][j][w]; } } } p.1 += q.1; p });
    println!("{games} games at 1-ply, 32768 reached in {:.1}%, moves scored by r + B{depth}, every {step}th move of the 16384 band", 100.0 * acc.1 as f64 / games as f64);
    println!("band    | regret of the greedy move | share of moves | mean regret | regret per game | share of regret | empty cells | legal moves");
    let bn = ["0-50%", "50-90%", "90-100%"]; let kn = ["0", "0-100", "100-1k", "1k-10k", "10k-50k", "over 50k"];
    for i in 0..NB {
        let n: f64 = (0..NK).map(|j| acc.0[i][j][0]).sum(); let tot: f64 = (0..NK).map(|j| acc.0[i][j][1]).sum(); if n == 0.0 { continue; }
        for j in 0..NK { let o = acc.0[i][j]; if o[0] == 0.0 { continue; }
            println!("{:7} | {:9} | {:6.2}% | {:9.1} | {:9.1} | {:5.1}% | {:4.1} | {:3.1}", bn[i], kn[j], 100.0 * o[0] / n, o[1] / o[0], o[1] * step as f64 / games as f64, 100.0 * o[1] / tot.max(1e-9), o[2] / o[0], o[3] / o[0]); }
        println!("{:7} | all       | {:7} samples | {:9.1} | {:9.1} |", bn[i], n as u64, tot / n, tot * step as f64 / games as f64);
    }
}
