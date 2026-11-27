//! trigrate TRACE N... (architecture agent, 2026-11-23): how often the deep critical-move search would fire. TRACE is `luck --trace --tracex`
//! output (b0 x0 b1 x1 ... bT, then a zero word). For each root b_k with tile sum in [20480, 31744), and each horizon n, it counts the roots where
//! survive::survival of the played afterstate x_k is below 1, and the roots where no legal move reaches 1. Per game reaching 20480, and per loss.
use g2048::board::*; use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e > 0 { 1u64 << e } else { 0 } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let w: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut games: Vec<Vec<u64>> = Vec::new(); let mut cur = Vec::new();
    for &x in &w { if x == 0 { if !cur.is_empty() { games.push(std::mem::take(&mut cur)); } } else { cur.push(x); } }
    let ns: Vec<u32> = a[2..].iter().map(|s| s.parse().unwrap()).collect();
    println!("{} games", games.len());
    for &n in &ns {
        let r: Vec<(u64, u64, u64, bool, bool)> = games.par_iter().map(|g| { let (mut roots, mut played, mut none) = (0u64, 0u64, 0u64);
            let mut k = 0; while k + 1 < g.len() { let (b, x) = (g[k], g[k + 1]); let s = tsum(b);
                if s >= 20480 && s < 31744 { roots += 1;
                    if g2048::survive::survival(&t, x, n) < 1.0 { played += 1;
                        let best = g2048::survive::survival_of_moves(&t, b, n).iter().flatten().fold(0f32, |m, &v| m.max(v)); if best < 1.0 { none += 1; } } }
                k += 2; }
            let last = *g.last().unwrap(); let won = (0..16).any(|i| (last >> (4 * i)) & 15 >= 15);
            (roots, played, none, roots > 0, !won) }).collect();
        let reach: Vec<_> = r.iter().filter(|x| x.3).collect(); let lost: Vec<_> = reach.iter().filter(|x| x.4).collect();
        let sm = |v: &Vec<&&(u64, u64, u64, bool, bool)>, f: fn(&(u64, u64, u64, bool, bool)) -> u64| v.iter().map(|x| f(x)).sum::<u64>() as f64 / v.len().max(1) as f64;
        let rr: Vec<&&_> = reach.iter().collect();
        println!("n {n}: games reaching 20480 {} | per game: roots in band {:.0}, played move below 1 {:.2}, no move at 1 {:.2} | lost games ({}): {:.2} and {:.2}",
            reach.len(), sm(&rr, |x| x.0), sm(&rr, |x| x.1), sm(&rr, |x| x.2), lost.len(), sm(&lost, |x| x.1), sm(&lost, |x| x.2));
    }
}
