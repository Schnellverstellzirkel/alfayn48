//! crit POOL WEIGHTS GAMES TH N: print N boards of 1-ply pool games where the 2-ply search prefers another move by more than TH.
//! For each legal move: direction (0..3 as in Tables::mv), reward, V of the afterstate, B1 of the afterstate.
use g2048::{board::*, net::Net, search::Search};
fn show(b: u64) -> Vec<String> { (0..4).map(|r| (0..4).map(|c| { let e = (b >> (4 * (4 * r + c))) & 0xF; if e == 0 { "     .".to_string() } else { format!("{:6}", 1u64 << e) } }).collect::<String>()).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap(); let th: f32 = a[4].parse().unwrap(); let n: usize = a[5].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6"); let s = Search::new(&net, &t); let mut shown = 0;
    for (gi, &b0) in pool.iter().enumerate() {
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0; let mut m = 0usize;
        loop {
            let s1 = s.scores(b, 1); let Some(i1) = (0..4).filter(|&d| s1[d].is_some()).max_by(|&i, &j| s1[i].unwrap().partial_cmp(&s1[j].unwrap()).unwrap()) else { break };
            if m % 5 == 0 {
                let s2 = s.scores(b, 2); let i2 = (0..4).filter(|&d| s2[d].is_some()).max_by(|&i, &j| s2[i].unwrap().partial_cmp(&s2[j].unwrap()).unwrap()).unwrap();
                let adv = s2[i2].unwrap() - s2[i1].unwrap();
                if adv > th {
                    println!("game {gi} move {m}: 1-ply move {i1}, 2-ply move {i2}, gap {:.0}, adv {:.0}", s1[i1].unwrap() - s1[i2].unwrap(), adv);
                    let bs = show(b); let a1 = show(t.mv(b, i1).0); let a2 = show(t.mv(b, i2).0);
                    println!("  {:<26} {:<26} {:<26}", "board", "after the 1-ply move", "after the 2-ply move");
                    for r in 0..4 { println!("  {}   {}   {}", bs[r], a1[r], a2[r]); }
                    for d in 0..4 { if let Some(v) = s1[d] { let (_, r) = t.mv(b, d); println!("  move {d}: reward {r:5}, V {:9.0}, B1 {:9.0}, B1 - V {:8.0}", v - r as f32, s2[d].unwrap() - r as f32, s2[d].unwrap() - v); } }
                    shown += 1; if shown >= n { return; }
                    break;
                }
            }
            b = spawn(t.mv(b, i1).0, &mut rng); m += 1;
            if max_exp(b) >= 15 { break; }
        }
    }
}
