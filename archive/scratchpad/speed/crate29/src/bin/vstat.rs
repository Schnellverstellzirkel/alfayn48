//! vstat POOL WEIGHTS...: the level of each network on the same boards. For the first 4000 boards of POOL (u64 boards,
//! written by gpu_eval --makepool), the mean and the spread of r + V of the best move, and the mean gap to the second.
use g2048::{board::*, net::Net};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pb = std::fs::read(&a[1]).unwrap();
    let pool: Vec<u64> = pb.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(4000).collect();
    let t = Tables::new();
    for w in &a[2..] {
        let net = Net::load(w, "8x6");
        let (mut s, mut s2, mut g, mut n, mut ng) = (0f64, 0f64, 0f64, 0f64, 0f64);
        for &b in &pool {
            let mut vs: Vec<f32> = (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some(r as f32 + net.v(x)) } }).collect();
            if vs.is_empty() { continue; }
            vs.sort_by(|x, y| y.partial_cmp(x).unwrap());
            s += vs[0] as f64; s2 += (vs[0] as f64).powi(2); n += 1.0;
            if vs.len() > 1 { g += (vs[0] - vs[1]) as f64; ng += 1.0; }
        }
        let m = s / n;
        println!("{w}: best r + V mean {m:.0}, sd {:.0}, gap to the second {:.0} ({n} boards)", (s2 / n - m * m).sqrt(), g / ng);
    }
}
