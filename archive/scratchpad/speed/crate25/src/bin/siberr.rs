//! Decision-relevant error of the value network near the bottleneck. For sampled late positions (max tile 16384,
//! no 32768 yet, h in the last 10% below the next power of two), every legal move is scored by Monte Carlo:
//! P(reach 32768) over K greedy rollouts from its afterstate. Half the rollouts pick the MC-best move, the other half
//! measure it against the move chosen by 1-ply and by 3-ply search, so the regret estimate is not biased by selection.
//! siberr WEIGHTS NET POSITIONS K SEED
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn half(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum() }
fn rollout(s: &Search, x: u64, seed: u64) -> f64 {
    let mut rng = Rng(seed); let mut b = spawn(x, &mut rng);
    loop {
        if max_exp(b) >= 15 { return 1.0; }
        match s.choose(b, 1) { Some((y, _, _)) => b = spawn(y, &mut rng), None => return 0.0 }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let npos: usize = a[3].parse().unwrap(); let k: u64 = a[4].parse().unwrap(); let seed: u64 = a[5].parse().unwrap();
    // sample positions from greedy games: every 40th move inside the target region
    let mut pos = vec![]; let mut g = 0u64;
    while pos.len() < npos {
        let batch: Vec<u64> = (g..g + 64).into_par_iter().flat_map(|gi| {
            let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (gi.wrapping_mul(0x9E3779B97F4A7C15)) ^ 7); let mut b = new_game(&mut rng);
            let mut out = vec![]; let mut n = 0;
            while let Some((x, _, _)) = s.choose(b, 1) {
                let h = half(b); let p2 = (h + 1).next_power_of_two();
                if max_exp(b) == 14 && h as f64 >= 0.9 * p2 as f64 { n += 1; if n % 40 == 1 { out.push(b); } }
                if max_exp(b) >= 15 { break; }
                b = spawn(x, &mut rng);
            }
            out
        }).collect();
        pos.extend(batch); g += 64;
    }
    pos.truncate(npos);
    eprintln!("{} positions from {} games", pos.len(), g);
    // per position: (n legal, differs1, differs3, regret1, regret3, spread) with regrets measured on the held-out half
    let res: Vec<(f64, f64, bool, bool, f64)> = pos.par_iter().enumerate().map(|(pi, &b)| {
        let s = Search::new(&net, &t);
        let moves: Vec<(usize, u64, u32)> = (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x != b { Some((d, x, r)) } else { None } }).collect();
        let est = |x: u64, lo: u64, hi: u64| (lo..hi).map(|j| rollout(&s, x, seed ^ (pi as u64) << 32 ^ j)).sum::<f64>() / (hi - lo) as f64;
        let pa: Vec<f64> = moves.iter().map(|m| est(m.1, 0, k / 2)).collect();
        let pb: Vec<f64> = moves.iter().map(|m| est(m.1, k / 2, k)).collect();
        let mc = (0..moves.len()).max_by(|&i, &j| pa[i].partial_cmp(&pa[j]).unwrap()).unwrap();
        let d1 = s.choose(b, 1).unwrap().2; let d3 = s.choose(b, 3).unwrap().2;
        let i1 = moves.iter().position(|m| m.0 == d1).unwrap(); let i3 = moves.iter().position(|m| m.0 == d3).unwrap();
        let spread = pb.iter().cloned().fold(0.0, f64::max) - pb.iter().cloned().fold(1.0, f64::min);
        (pb[mc] - pb[i1], pb[mc] - pb[i3], i1 != mc, i3 != mc, spread)
    }).collect();
    let n = res.len() as f64;
    let ms = |f: &dyn Fn(&(f64, f64, bool, bool, f64)) -> f64| { let v: Vec<f64> = res.iter().map(f).collect(); let m = v.iter().sum::<f64>() / n; let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt(); (m, sd / n.sqrt()) };
    let (r1, e1) = ms(&|r| r.0); let (r3, e3) = ms(&|r| r.1);
    println!("{} positions, {} rollouts per move (half choose, half measure)", res.len(), k);
    println!("1-ply differs from MC-best: {:.1}%   regret in P(32768): {:+.4} (se {:.4})", 100.0 * res.iter().filter(|r| r.2).count() as f64 / n, r1, e1);
    println!("3-ply differs from MC-best: {:.1}%   regret in P(32768): {:+.4} (se {:.4})", 100.0 * res.iter().filter(|r| r.3).count() as f64 / n, r3, e3);
    println!("mean spread of held-out P across legal moves: {:.4}", ms(&|r| r.4).0);
}
