//! Noise against decision gaps. Under greedy play, for every move: the TD error d = r + V(next afterstate) - V(afterstate)
//! and the gap between the best and the second-best move value. LMS theory (MATH.md, Lemma 15): at total rate alpha
//! the stationary noise variance of V is alpha / (2 - alpha) times Var(d), so a difference of two sibling values has
//! noise sd s(alpha) = sd(d) * sqrt(2 alpha / (2 - alpha)). Reports, by stage and window bin, how many decisions have a
//! gap below s(alpha).
//! tderr WEIGHTS NET GAMES SEED
use g2048::{board::*, net::Net};
use rayon::prelude::*;
fn half(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    // rows: (stage, bin, td error, gap or -1 when one legal move)
    let rows: Vec<(usize, usize, f64, f64)> = (0..games).into_par_iter().flat_map(|g| {
        let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut out = vec![]; let mut prev: Option<(u64, f64)> = None;
        loop {
            let mut vals: Vec<(f64, u64)> = (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some((r as f64 + net.v(x) as f64, x)) } }).collect();
            if vals.is_empty() { break; }
            vals.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
            let gap = if vals.len() > 1 { vals[0].0 - vals[1].0 } else { -1.0 };
            if let Some((px, pv)) = prev {
                let h = half(px); let p2 = (h + 1).next_power_of_two(); let f = h as f64 / p2 as f64;
                let bin = [0.5, 0.8, 0.9, 0.95, 0.98].iter().filter(|&&c| f >= c).count();
                let st = if max_exp(px) >= 14 { 1 } else { 0 };
                out.push((st, bin, vals[0].0 - pv, gap));
            }
            let x = vals[0].1; prev = Some((x, net.v(x) as f64)); b = spawn(x, &mut rng);
        }
        out
    }).collect();
    let names = ["<50%", "50-80%", "80-90%", "90-95%", "95-98%", ">98%"];
    println!("{games} greedy games. d = TD error, gap = best minus second-best move value, s(alpha) = sd(d) sqrt(2 alpha / (2 - alpha))");
    println!("{:<16} {:>8} {:>8} {:>8} {:>9} | share of decisions with gap < s(alpha): 0.1, 0.01, 0.001 | gap < 2 s: 0.01, 0.001", "", "n", "mean d", "sd d", "med gap");
    for st in 0..2 { for bin in 0..6 {
        let v: Vec<&(usize, usize, f64, f64)> = rows.iter().filter(|r| r.0 == st && r.1 == bin).collect();
        if v.len() < 500 { continue; }
        let n = v.len() as f64; let m = v.iter().map(|r| r.2).sum::<f64>() / n;
        let sd = (v.iter().map(|r| (r.2 - m).powi(2)).sum::<f64>() / n).sqrt();
        let mut gaps: Vec<f64> = v.iter().filter(|r| r.3 >= 0.0).map(|r| r.3).collect(); gaps.sort_by(|p, q| p.partial_cmp(q).unwrap());
        let s = |al: f64| sd * (2.0 * al / (2.0 - al)).sqrt();
        let share = |c: f64| gaps.iter().filter(|&&x| x < c).count() as f64 / gaps.len() as f64 * 100.0;
        println!("stage {} h {:>7} {:>8} {:>+8.0} {:>8.0} {:>9.0} | {:>5.1}% {:>5.1}% {:>5.1}% | {:>5.1}% {:>5.1}%", st + 1, names[bin], v.len(), m, sd, gaps[gaps.len() / 2],
            share(s(0.1)), share(s(0.01)), share(s(0.001)), share(2.0 * s(0.01)), share(2.0 * s(0.001)));
    }}
}
