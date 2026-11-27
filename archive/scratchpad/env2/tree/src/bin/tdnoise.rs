//! tdnoise POOL WAVG WA WB GAMES: is the one-move residual of the value function the noise of the weights or a lack of fit?
//! WAVG is the average of several saves of one run, WA and WB are two of those saves. The games are played 1-ply with
//! WAVG from the pool to the death or to the 32768. At each afterstate a, for each network: e = B1(a) - V(a).
//! Noise of the weights: the residuals of two saves are not correlated and the average has a much smaller residual.
//! Lack of fit: the residuals of two saves are the same and the average keeps it.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
const NV: usize = 10;
fn b1(net: &Net, t: &Tables, a: u64) -> f64 {
    let (mut m, mut ne) = (0.0f64, 0.0f64);
    for c in 0..16 { if (a >> (4 * c)) & 0xF != 0 { continue; } ne += 1.0;
        for (tile, p) in [(1u64, 0.9f64), (2, 0.1)] {
            let b = a | (tile << (4 * c)); let mut best: Option<f64> = None;
            for d in 0..4 { let (y, r) = t.mv(b, d); if y == b { continue; } let v = r as f64 + net.v(y) as f64; if best.map_or(true, |x| v > x) { best = Some(v); } }
            m += p * best.unwrap_or(0.0);
        } }
    m / ne
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[5].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let n0 = Net::load(&a[2], "8x6"); let na = Net::load(&a[3], "8x6"); let nb = Net::load(&a[4], "8x6");
    // per class: n, e0^2, ea^2, eb^2, ea*eb, (va-vb)^2, (va-v0)^2, ea, eb, e0*ea
    let z = || vec![[0f64; NV]; 17];
    let acc = pool.par_iter().enumerate().fold(z, |mut acc, (gi, &b0)| {
        let s = Search::new(&n0, &t);
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0;
        let Some((mut x, _, _)) = s.choose(b, 1) else { return acc };
        loop {
            let (v0, va, vb) = (n0.v(x) as f64, na.v(x) as f64, nb.v(x) as f64);
            let (e0, ea, eb) = (b1(&n0, &t, x) - v0, b1(&na, &t, x) - va, b1(&nb, &t, x) - vb);
            let k = count_empty(x) as usize;
            for k in [k, 16] { let q = &mut acc[k]; q[0] += 1.0; q[1] += e0 * e0; q[2] += ea * ea; q[3] += eb * eb; q[4] += ea * eb; q[5] += (va - vb) * (va - vb); q[6] += (va - v0) * (va - v0); q[7] += ea; q[8] += eb; q[9] += e0 * ea; }
            b = spawn(x, &mut rng);
            match s.choose(b, 1) { Some((y, _, _)) => x = y, None => break }
            if max_exp(x) >= 15 { break; }
        }
        acc
    }).reduce(z, |mut p, q| { for k in 0..17 { for i in 0..NV { p[k][i] += q[k][i]; } } p });
    let nm = |s: &String| s.rsplit('/').next().unwrap().to_string();
    println!("tdnoise | average {} | save A {} | save B {} | {} pool games to the death or to the 32768 | {:.2} M afterstates", nm(&a[2]), nm(&a[3]), nm(&a[4]), pool.len(), acc[16][0] / 1e6);
    println!("empty cells | share | RMS residual of A | of B | of the average | correlation of the residuals of A and B | of A and the average | RMS of V_A - V_B | RMS of V_A - V_average");
    for k in 0..17 { let q = acc[k]; if q[0] < 100.0 { continue; }
        let n = q[0]; let cab = (q[4] / n - q[7] / n * q[8] / n) / ((q[2] / n - (q[7] / n).powi(2)) * (q[3] / n - (q[8] / n).powi(2))).sqrt();
        let c0a = q[9] / (q[1] * q[2]).sqrt();
        println!("{} | {:6.2}% | {:7.1} | {:7.1} | {:7.1} | {:5.3} | {:5.3} | {:7.1} | {:7.1}", if k == 16 { "all".to_string() } else { format!("{k:3}") }, 100.0 * n / acc[16][0],
            (q[2] / n).sqrt(), (q[3] / n).sqrt(), (q[1] / n).sqrt(), cab, c0a, (q[5] / n).sqrt(), (q[6] / n).sqrt()); }
}
