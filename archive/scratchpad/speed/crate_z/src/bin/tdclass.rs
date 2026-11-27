//! tdclass POOL WEIGHTS GAMES: where the 1-ply value function fits its own one-move backup the worst.
//! 1-ply pool games played until death. At each afterstate a:
//!   B1(a) = mean over the spawns of the best reward + V of the next afterstate (0 when the game ends),
//!   e(a) = B1(a) - V(a), the exact one-move residual of the stored value,
//!   the spawn variance = the variance over the spawns of that best score, which no value of a can remove,
//!   delta = the sampled TD error = e(a) + spawn noise.
//! TD learning drives the mean of e to 0 on every class the patterns can express. The size of e that stays is what the
//! patterns cannot fit. The tables say in which classes of afterstates that size sits.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
const NF: usize = 7; const NC: usize = 20; const NV: usize = 7;
const NAMES: [&str; NF] = ["empty cells of the afterstate", "sum of the tiles in bands of 2048 (band 8 starts at 16384)", "exponent of the second largest tile",
    "tiles of 512 or more", "largest tile in a corner (2) + second largest next to it (1)", "directions that move the afterstate", "V in powers of 2 (band 0 is below 1024)"];
fn feats(x: u64, v: f64, t: &Tables) -> [usize; NF] {
    let mut e = [0u32; 16]; for i in 0..16 { e[i] = ((x >> (4 * i)) & 0xF) as u32; }
    let ne = e.iter().filter(|&&k| k == 0).count();
    let sum: u64 = e.iter().filter(|&&k| k > 0).map(|&k| 1u64 << k).sum();
    let mut s = e; s.sort_unstable_by(|a, b| b.cmp(a));
    let big = e.iter().filter(|&&k| k >= 9).count();
    let imax = (0..16).max_by_key(|&i| e[i]).unwrap(); let (r, c) = (imax / 4, imax % 4);
    let corner = matches!(imax, 0 | 3 | 12 | 15);
    let adj = [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)].iter().any(|&(rr, cc)| rr < 4 && cc < 4 && s[1] > 0 && e[rr * 4 + cc] == s[1]);
    let legal = (0..4).filter(|&d| t.mv(x, d).0 != x).count();
    let vb = if v < 1024.0 { 0 } else { (v.log2() - 9.0) as usize };
    [ne, ((sum / 2048) as usize).min(NC - 1), s[1] as usize, big, corner as usize * 2 + adj as usize, legal, vb.min(NC - 1)]
}
/// (B1, spawn variance) of an afterstate under the 1-ply player
fn b1(net: &Net, t: &Tables, a: u64) -> (f64, f64) {
    let (mut m, mut m2, mut ne) = (0.0f64, 0.0f64, 0.0f64);
    for c in 0..16 { if (a >> (4 * c)) & 0xF != 0 { continue; } ne += 1.0;
        for (tile, p) in [(1u64, 0.9f64), (2, 0.1)] {
            let b = a | (tile << (4 * c)); let mut best: Option<f64> = None;
            for d in 0..4 { let (y, r) = t.mv(b, d); if y == b { continue; } let v = r as f64 + net.v(y) as f64; if best.map_or(true, |x| v > x) { best = Some(v); } }
            let x = best.unwrap_or(0.0); m += p * x; m2 += p * x * x;
        } }
    let m = m / ne; (m, (m2 / ne - m * m).max(0.0))
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6"); let stopwin = a.len() > 4 && a[4] == "stopwin";
    // per feature and class: n, sum delta, sum delta^2, sum e, sum e^2, sum |e|, sum spawn variance
    let z = || vec![[[0f64; NV]; NC]; NF];
    let acc = pool.par_iter().enumerate().fold(z, |mut acc, (gi, &b0)| {
        let s = Search::new(&net, &t);
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0;
        let Some((mut x, _, _)) = s.choose(b, 1) else { return acc };
        loop {
            let v = net.v(x) as f64; let f = feats(x, v, &t); let (m, var) = b1(&net, &t, x); let e = m - v;
            b = spawn(x, &mut rng);
            let (d, dead) = match s.choose(b, 1) { Some((y, r, _)) => { let d = r as f64 + net.v(y) as f64 - v; x = y; (d, false) } None => (-v, true) };
            for j in 0..NF { let q = &mut acc[j][f[j]]; q[0] += 1.0; q[1] += d; q[2] += d * d; q[3] += e; q[4] += e * e; q[5] += e.abs(); q[6] += var; }
            if dead || (stopwin && max_exp(x) >= 15) { break; }
        }
        acc
    }).reduce(z, |mut p, q| { for j in 0..NF { for k in 0..NC { for i in 0..NV { p[j][k][i] += q[j][k][i]; } } } p });
    let tot: f64 = acc[0].iter().map(|e| e[0]).sum(); let te2: f64 = acc[0].iter().map(|e| e[4]).sum();
    let te: f64 = acc[0].iter().map(|e| e[3]).sum(); let ta: f64 = acc[0].iter().map(|e| e[5]).sum(); let tv: f64 = acc[0].iter().map(|e| e[6]).sum();
    println!("tdclass {} | {} pool games {} | {:.2} M afterstates", a[2].rsplit('/').next().unwrap(), pool.len(), if stopwin { "to the death or to the 32768" } else { "to the death" }, tot / 1e6);
    println!("all afterstates: mean residual {:.1} | RMS residual {:.1} | mean absolute residual {:.1} | RMS spawn noise {:.1}", te / tot, (te2 / tot).sqrt(), ta / tot, (tv / tot).sqrt());
    for j in 0..NF {
        println!("\nby {}", NAMES[j]);
        println!("class | share of afterstates | mean TD error +- se | mean residual | RMS residual | mean absolute residual | RMS spawn noise | share of the squared residual");
        for k in 0..NC { let q = acc[j][k]; if q[0] < 1.0 { continue; }
            let m = q[1] / q[0]; let sd = (q[2] / q[0] - m * m).max(0.0).sqrt();
            println!("{k:2} | {:6.2}% | {:8.1} +- {:6.1} | {:8.1} | {:8.1} | {:8.1} | {:8.1} | {:6.2}%", 100.0 * q[0] / tot, m, sd / q[0].sqrt(), q[3] / q[0], (q[4] / q[0]).sqrt(), q[5] / q[0], (q[6] / q[0]).sqrt(), 100.0 * q[4] / te2); }
    }
}
