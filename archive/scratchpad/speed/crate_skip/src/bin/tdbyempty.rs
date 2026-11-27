//! tdbyempty POOL WEIGHTS GAMES: the TD error of the 1-ply player by the number of empty cells of the afterstate.
//! 1-ply pool games played until death. At each afterstate a: delta = (reward + V of the next afterstate) - V(a),
//! and delta = -V(a) when the game ends after the spawn. A network that sees everything has a mean delta of 0 in
//! every class of afterstates. A mean far from 0 in a class is a fact the network does not see.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6");
    // per class: n, sum delta, sum |delta|, sum delta^2, deaths
    let z = || vec![[0f64; 5]; 16];
    let acc = pool.par_iter().enumerate().fold(z, |mut acc, (gi, &b0)| {
        let s = Search::new(&net, &t);
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0;
        let Some((mut x, _, _)) = s.choose(b, 1) else { return acc };
        loop {
            let v = net.v(x) as f64; let k = count_empty(x) as usize;
            b = spawn(x, &mut rng);
            let (d, dead) = match s.choose(b, 1) { Some((y, r, _)) => { let d = r as f64 + net.v(y) as f64 - v; x = y; (d, false) } None => (-v, true) };
            let e = &mut acc[k]; e[0] += 1.0; e[1] += d; e[2] += d.abs(); e[3] += d * d; if dead { e[4] += 1.0; }
            if dead { break; }
        }
        acc
    }).reduce(z, |mut p, q| { for k in 0..16 { for j in 0..5 { p[k][j] += q[k][j]; } } p });
    let tot: f64 = acc.iter().map(|e| e[0]).sum();
    println!("tdbyempty {} | {} pool games to the death | {:.1} M afterstates", a[2].rsplit('/').next().unwrap(), pool.len(), tot / 1e6);
    println!("empty cells of the afterstate | share of afterstates | mean TD error +- standard error | mean absolute TD error | deaths after the spawn per 1000");
    for k in 0..16 { let e = acc[k]; if e[0] < 1.0 { continue; }
        let m = e[1] / e[0]; let sd = (e[3] / e[0] - m * m).max(0.0).sqrt();
        println!("{k:2} | {:6.2}% | {:8.1} +- {:6.1} | {:7.1} | {:7.3}", 100.0 * e[0] / tot, m, sd / e[0].sqrt(), e[2] / e[0], 1000.0 * e[4] / e[0]); }
    let e = acc.iter().fold([0f64; 5], |mut p, q| { for j in 0..5 { p[j] += q[j]; } p });
    let m = e[1] / e[0]; let sd = (e[3] / e[0] - m * m).max(0.0).sqrt();
    println!("all | 100.00% | {:8.1} +- {:6.1} | {:7.1} | {:7.3}", m, sd / e[0].sqrt(), e[2] / e[0], 1000.0 * e[4] / e[0]);
}
