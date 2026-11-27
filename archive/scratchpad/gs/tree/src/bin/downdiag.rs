//! downdiag WEIGHTS POOL GAMES SEED: 1-ply games from pool boards. At each board, compare the 1-ply move with the 1-ply
//! move of the downgraded board (every tile above the largest missing tile value halved). Agreement by missing value.
use g2048::{board::*, net::Net};
fn down(b: u64) -> Option<(u64, u64)> {
    let mut have = [false; 16]; for i in 0..16 { have[((b >> (4 * i)) & 0xF) as usize] = true; }
    let m = (1..max_exp(b) as u64).rev().find(|&e| !have[e as usize])?;
    Some(((0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; (if e > m { e - 1 } else { e }) << (4 * i) }).sum(), m))
}
fn show(b: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (b >> (4 * (4 * r + c))) & 0xF; if e == 0 { "     .".to_string() } else { format!("{:6}", 1u64 << e) } }).collect::<String>()).collect::<Vec<_>>().join("\n") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6"); let t = Tables::new();
    let games: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let mut tot = [0u64; 16]; let mut agree = [0u64; 16]; let mut shown = 0;
    for g in 0..pool.len() {
        let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = pool[g];
        loop {
            if max_exp(b) >= 15 { break; }
            let vals = |x: u64| -> Vec<Option<f32>> { (0..4).map(|d| { let (y, r) = t.mv(x, d); if y == x { None } else { Some(r as f32 + net.v(y)) } }).collect() };
            let pick = |v: &Vec<Option<f32>>| -> Option<usize> { let mut bd = None; let mut bv = 0.0; for d in 0..4 { if let Some(x) = v[d] { if bd.is_none() || x > bv { bv = x; bd = Some(d); } } } bd };
            let v = vals(b); let Some(d) = pick(&v) else { break };
            if let Some((y, m)) = down(b) {
                let vd = vals(y); let dd = pick(&vd).unwrap();
                tot[m as usize] += 1; if dd == d { agree[m as usize] += 1; }
                if dd != d && shown < 6 && g % 7 == 3 { shown += 1; println!("missing {}: real picks {d}, downgraded picks {dd}\nreal values {:?}\ndown values {:?}\n{}\n", 1u64 << m, v, vd, show(b)); }
            }
            b = spawn(t.mv(b, d).0, &mut rng);
        }
    }
    for m in 1..15 { if tot[m] > 0 { println!("largest missing {:5}: {:8} boards, the two moves agree at {:.1}%", 1u64 << m, tot[m], 100.0 * agree[m] as f64 / tot[m] as f64); } }
}
