//! whereloss POOL WEIGHTS GAMES [W]: where the 1-ply player loses the game between the first 16384 and the 32768.
//! Bands of the tile sum of width W (default 1024). For each band: the games that reach it, the games that die in it,
//! and the afterstates played in it.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap(); let w: u64 = a.get(4).map_or(1024, |s| s.parse().unwrap());
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6"); let nb = (40960 / w) as usize + 1;
    let z = || vec![[0f64; 3]; nb];
    let acc = pool.par_iter().enumerate().fold(z, |mut acc, (gi, &b0)| {
        let s = Search::new(&net, &t);
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0; let mut last = usize::MAX;
        let Some((mut x, _, _)) = s.choose(b, 1) else { return acc };
        loop {
            if max_exp(x) >= 15 { break; }
            let k = ((tsum(x) / w) as usize).min(nb - 1);
            if k != last { acc[k][0] += 1.0; last = k; }
            acc[k][2] += 1.0;
            b = spawn(x, &mut rng);
            match s.choose(b, 1) { Some((y, _, _)) => x = y, None => { acc[k][1] += 1.0; break } }
        }
        acc
    }).reduce(z, |mut p, q| { for k in 0..nb { for i in 0..3 { p[k][i] += q[k][i]; } } p });
    let n = pool.len() as f64; let dead: f64 = acc.iter().map(|e| e[1]).sum();
    println!("whereloss {} | {} pool games, 1-ply, to the death or to the 32768 | {:.2}% make the 32768", a[2].rsplit('/').next().unwrap(), pool.len(), 100.0 * (n - dead) / n);
    println!("tile sum from | games that reach the band | die in it | share of the band's games that die in it | share of all deaths | afterstates per game in the band");
    for k in 0..nb { let e = acc[k]; if e[0] < 1.0 { continue; }
        println!("{:6} | {:6.2}% | {:6.2}% | {:6.2}% | {:6.2}% | {:7.1}", k as u64 * w, 100.0 * e[0] / n, 100.0 * e[1] / n, 100.0 * e[1] / e[0], 100.0 * e[1] / dead, e[2] / e[0]); }
}
