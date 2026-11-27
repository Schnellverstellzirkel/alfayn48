//! Calibration of the value network against its own greedy play. TD learns V(afterstate) = expected future score
//! under greedy play, so mean(V - realized future score) should be 0 everywhere. Reports the mean and the standard
//! error of the bias by stage and by position of the half-sum h below the next power of two.
//! calib WEIGHTS NET GAMES SEED
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn half(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    // rows: (stage, window bin, V - G)
    let rows: Vec<(usize, usize, f64, u32)> = (0..games).into_par_iter().flat_map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut traj: Vec<(u64, f64, u64)> = vec![]; let mut score = 0u64;
        while let Some((x, r, _)) = s.choose(b, 1) { score += r as u64; traj.push((x, net.v(x) as f64, score)); b = spawn(x, &mut rng); }
        traj.into_iter().map(move |(x, v, sc)| {
            let h = half(x); let p2 = (h + 1).next_power_of_two(); let f = h as f64 / p2 as f64;
            // bins of the fraction h / next power of two: <0.5, 0.5-0.8, 0.8-0.9, 0.9-0.95, 0.95-0.98, >0.98
            let bin = [0.5, 0.8, 0.9, 0.95, 0.98].iter().filter(|&&c| f >= c).count();
            let st = if max_exp(x) >= 14 { 1 } else { 0 };
            (st, bin, v - (score - sc) as f64, count_empty(x))
        }).collect::<Vec<_>>()
    }).collect();
    let names = ["<50%", "50-80%", "80-90%", "90-95%", "95-98%", ">98%"];
    println!("bias = mean(V - realized future score) under greedy play, {games} games");
    for st in 0..2 { for bin in 0..6 {
        let v: Vec<f64> = rows.iter().filter(|r| r.0 == st && r.1 == bin).map(|r| r.2).collect();
        if v.len() < 50 { continue; }
        let m = v.iter().sum::<f64>() / v.len() as f64; let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
        println!("stage {} h {:>7}: n {:>8}  bias {:>+9.0}  (se {:>6.0}, sd {:>7.0})", st + 1, names[bin], v.len(), m, sd / (v.len() as f64).sqrt(), sd);
    }}
    // at fixed window position, does the bias depend on how many cells are empty? (decision-relevant part)
    println!("stage 2, h in the last 10%: bias by empty cells of the afterstate");
    for e in 0..10u32 {
        let v: Vec<f64> = rows.iter().filter(|r| r.0 == 1 && r.1 >= 3 && r.3 == e).map(|r| r.2).collect();
        if v.len() < 200 { continue; }
        let m = v.iter().sum::<f64>() / v.len() as f64;
        println!("  {e} empty: n {:>7}  bias {:>+9.0}", v.len(), m);
    }
}
