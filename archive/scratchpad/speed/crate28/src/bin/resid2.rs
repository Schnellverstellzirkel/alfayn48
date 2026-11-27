//! resid2 WEIGHTS NET GAMES SEED PLY: play GAMES games with a PLY-ply search. On the afterstates the player visits in
//! the 16384 band compare the network value V = B0 with its deeper backups B1, B2, B3 (Bd = expectimax value of the
//! afterstate with d more moves, leaves valued by V). Also: how often the player's move differs from the greedy move,
//! and how much r + V it gives up when it does.
//! Reading: if B1 - B0 is large and B2 - B1, B3 - B2 are small, V has holes that one move of lookahead fills.
//! If every level adds the same amount, the gain is the bias of the max over noisy leaves.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap();
    const NB: usize = 5; const W: usize = 12;
    let tsum = |b: u64| -> f64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << e } }).sum::<u64>() as f64 };
    let band = |b: u64| -> usize { let f = (tsum(b) - 16384.0) / 16384.0; if f < 0.5 { 0 } else if f < 0.75 { 1 } else if f < 0.9 { 2 } else if f < 0.97 { 3 } else { 4 } };
    let acc = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut out = vec![[0.0f64; W]; NB]; let mut k = 0u64;
        while let Some((x, r, _)) = s.choose(b, ply) {
            if max_exp(x) == 14 {
                let o = &mut out[band(x)];
                // the greedy move from b
                let mut gb = f64::MIN; for d in 0..4 { let (z, rr) = t.mv(b, d); if z != b { let q = rr as f64 + net.v(z) as f64; if q > gb { gb = q; } } }
                let mine = r as f64 + net.v(x) as f64;
                o[8] += 1.0; if mine < gb - 0.5 { o[9] += 1.0; o[10] += gb - mine; }
                k += 1;
                if k % 32 == 0 {
                    let c: Vec<f64> = (0..4).map(|d| s.chance(x, d) as f64).collect();
                    o[0] += 1.0; o[1] += c[0];
                    for d in 0..3 { o[2 + 2 * d] += c[d + 1] - c[d]; o[3 + 2 * d] += (c[d + 1] - c[d]).abs(); }
                }
            }
            b = spawn(x, &mut rng);
        }
        (out, (max_exp(b) >= 15) as u64)
    }).reduce(|| (vec![[0.0f64; W]; NB], 0), |mut p, q| { for i in 0..NB { for j in 0..W { p.0[i][j] += q.0[i][j]; } } p.1 += q.1; p });
    println!("{games} games at {ply}-ply, 32768 reached in {:.1}%", 100.0 * acc.1 as f64 / games as f64);
    println!("band     | afterstates |    mean V | B1 - B0 (abs) | B2 - B1 (abs) | B3 - B2 (abs) | moves | not greedy | r + V given up when not greedy");
    let bn = ["0-50%", "50-75%", "75-90%", "90-97%", "97-100%"];
    for i in 0..NB { let o = acc.0[i]; if o[0] == 0.0 { continue; } let n = o[0];
        println!("{:8} | {:11} | {:9.0} | {:+7.1} ({:6.1}) | {:+7.1} ({:6.1}) | {:+7.1} ({:6.1}) | {:9} | {:5.1}% | {:8.1}", bn[i], n as u64, o[1] / n,
            o[2] / n, o[3] / n, o[4] / n, o[5] / n, o[6] / n, o[7] / n, o[8] as u64, 100.0 * o[9] / o[8], if o[9] > 0.0 { o[10] / o[9] } else { 0.0 }); }
}
