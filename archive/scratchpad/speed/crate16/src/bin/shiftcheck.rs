//! Tests the scale symmetry of a trained network: for boards whose biggest tile is 16384,
//! compare V(s) with V(tau_m s), where tau_m lowers every tile of 2^(m+1) or more by one step.
//! If V(s) ~ c V(tau_m s) + d with high R^2, the 16384 stage is a rescaled copy of the 8192 stage.
//! Usage: shiftcheck WEIGHTS NET GAMES
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
pub fn tau(b: u64, m: u64) -> u64 {
    let mut o = 0u64;
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; o |= (if e > m { e - 1 } else { e }) << (4 * i); }
    o
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let games: usize = a[3].parse().unwrap(); let t = Tables::new();
    // afterstates with a 16384 from greedy games, every 25th
    let boards: Vec<u64> = (0..games).into_par_iter().flat_map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(g as u64 * 7919 + 3); let mut b = new_game(&mut rng); let mut out = Vec::new(); let mut k = 0;
        while let Some((x, _, _)) = s.choose(b, 1) { if max_exp(x) == 14 { k += 1; if k % 25 == 0 { out.push(x); } } b = spawn(x, &mut rng); }
        out
    }).collect();
    println!("{} afterstates with a 16384", boards.len());
    let v: Vec<f64> = boards.iter().map(|&b| net.v(b) as f64).collect();
    for m in 7..=13u64 {
        let x: Vec<f64> = boards.iter().map(|&b| net.v(tau(b, m)) as f64).collect();
        let n = x.len() as f64; let mx = x.iter().sum::<f64>() / n; let my = v.iter().sum::<f64>() / n;
        let sxy: f64 = x.iter().zip(&v).map(|(a, b)| (a - mx) * (b - my)).sum(); let sxx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
        let syy: f64 = v.iter().map(|b| (b - my).powi(2)).sum();
        let c = sxy / sxx; let d = my - c * mx; let r2 = sxy * sxy / (sxx * syy);
        // how often the two functions rank pairs of afterstates of the same board the same way
        println!("m = {m:2} (shift tiles >= {:5}): V(s) = {c:.3} V(tau s) + {d:8.0}   R^2 = {r2:.3}   mean V(s) {my:.0}  mean V(tau s) {mx:.0}", 1u32 << (m + 1));
    }
}
