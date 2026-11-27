//! resid: how well the direct value of a network agrees with its own search, on and off the path of the 3-ply
//! player (journal 2026-11-11, the regression of j14).
//!   resid WEIGHTS NET TRACE N SUMLO SUMHI [SEED]
//! N boards to move are sampled from TRACE (`luck --trace`) among those with a tile sum in [SUMLO, SUMHI). For each
//! legal move d: s1[d] = reward + V(afterstate) and s3[d] = the score of the 3-ply search. The 3-ply player takes the
//! best s3 (the path). Printed: the mean and the root mean square of s1 - s3 on the path and off the path, how often
//! the 1-ply choice differs from the 3-ply choice, and what the 1-ply choice loses by s3. Table rule from the environment.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let (n, lo, hi): (usize, u64, u64) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let seed: u64 = a.get(7).map_or(1, |x| x.parse().unwrap());
    let all: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0 && { let s = g2048::net::tile_sum(b); s >= lo && s < hi }).collect();
    let mut rng = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let boards: Vec<u64> = (0..n).map(|_| { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; all[(rng % all.len() as u64) as usize] }).collect();
    // per board: (on-path diff, sum and sum of squares and count of the off-path diffs, differs, loss)
    let r: Vec<(f64, f64, f64, f64, f64, f64)> = boards.par_iter().map(|&b| {
        let s = Search::new(&net, &t); let (s1, s3) = (s.scores(b, 1), s.scores(b, 3));
        let best = |x: &[Option<f32>; 4]| (0..4).filter(|&d| x[d].is_some()).max_by(|&p, &q| x[p].unwrap().partial_cmp(&x[q].unwrap()).unwrap());
        let (Some(b3), Some(b1)) = (best(&s3), best(&s1)) else { return (0.0, 0.0, 0.0, 0.0, 0.0, -1.0) };
        let on = (s1[b3].unwrap() - s3[b3].unwrap()) as f64; let (mut so, mut sq, mut c) = (0.0, 0.0, 0.0);
        for d in 0..4 { if d != b3 { if let (Some(x), Some(y)) = (s1[d], s3[d]) { let e = (x - y) as f64; so += e; sq += e * e; c += 1.0; } } }
        (on, so, sq, c, (s3[b3].unwrap() - s3[b1].unwrap()) as f64, if b1 != b3 { 1.0 } else { 0.0 }) }).collect();
    let ok: Vec<&(f64, f64, f64, f64, f64, f64)> = r.iter().filter(|x| x.5 >= 0.0).collect(); let m = ok.len() as f64;
    let on_mean = ok.iter().map(|x| x.0).sum::<f64>() / m; let on_rms = (ok.iter().map(|x| x.0 * x.0).sum::<f64>() / m).sqrt();
    let c: f64 = ok.iter().map(|x| x.3).sum(); let off_mean = ok.iter().map(|x| x.1).sum::<f64>() / c; let off_rms = (ok.iter().map(|x| x.2).sum::<f64>() / c).sqrt();
    println!("{} | tile sum {lo} to {hi} | {} boards | direct minus 3-ply value: on the path mean {on_mean:.0} rms {on_rms:.0} | off the path mean {off_mean:.0} rms {off_rms:.0} | 1-ply choice differs on {:.1}% of the boards and loses {:.0} points of 3-ply value per board",
        a[1].rsplit('/').next().unwrap(), ok.len(), 100.0 * ok.iter().map(|x| x.5).sum::<f64>() / m, ok.iter().map(|x| x.4).sum::<f64>() / m);
}
