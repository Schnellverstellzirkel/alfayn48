//! splitcheck FILE2 POOL: check of the late-table rules of net.rs. Builds a multi-stage network in memory from a
//! 2-stage file: late table k (k = 2, 3, ...) is the second table with every weight raised by k - 1. A board then reads
//! table k exactly when its value is 64 (k - 1) above the value of the 2-stage network. Compares with the rule written
//! out here, on the pool boards and on boards met in 1-ply games from them.
//! Run with G2048_SUMSPLIT=S1[,S2,...] and/or G2048_TIGHT=K, or neither (the published 16384 + 8192 rule, 3 tables).
use g2048::{board::*, net::Net, search::Search};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let spl: Vec<u64> = std::env::var("G2048_SUMSPLIT").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let tight: i32 = std::env::var("G2048_TIGHT").ok().map(|s| s.parse().unwrap()).unwrap_or(-1);
    let tmap: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let ns = if !tmap.is_empty() { tmap.iter().max().unwrap() + 1 } else if spl.is_empty() && tight < 0 { 3 } else { 2 + spl.len() + (tight >= 0) as usize };
    std::env::remove_var("G2048_SUMSPLIT"); std::env::remove_var("G2048_TIGHT"); std::env::remove_var("G2048_TMAP");
    let n2 = Net::load(&a[1], "8x6"); assert_eq!(n2.stages, 2);
    let h = n2.w.len() / 2; let mut w = n2.w.to_vec();
    for k in 2..ns { w.extend(n2.w[h..].iter().map(|x| x + (k - 1) as f32)); }
    let mut nn = Net::from_weights(w, "8x6"); assert_eq!(nn.stages, ns);
    nn.sumsplits = spl.clone(); nn.tight = tight; nn.tmap = tmap.clone();
    let t = Tables::new(); let s = Search::new(&n2, &t);
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(200).collect();
    let (mut n, mut bad) = (0u64, 0u64); let mut cnt = vec![0u64; ns];
    for (g, &p) in pool.iter().enumerate() {
        let mut rng = Rng(77 ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = p;
        loop {
            let es: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 0xF).collect();
            let mx = *es.iter().max().unwrap(); let ts: u64 = es.iter().filter(|&&e| e > 0).map(|&e| 1u64 << e).sum(); let ne = es.iter().filter(|&&e| e == 0).count() as i32;
            let band = if mx == 14 { spl.iter().filter(|&&x| ts >= x).count() } else { 0 };
            let want = if mx < 14 { 0 } else if spl.is_empty() && tight < 0 && tmap.is_empty() { if es.contains(&13) { 2 } else { 1 } }
                else if mx > 14 { 1 } else if !tmap.is_empty() { let half = tmap.len() / 2; if tight >= 0 && ne <= tight { tmap[half..][band] } else { tmap[..half][band] } } else if band > 0 { 1 + band } else if tight >= 0 && ne <= tight { ns - 1 } else { 1 };
            let d = nn.v(b) - n2.v(b); let lift = if want >= 2 { 64.0 * (want - 1) as f32 } else { 0.0 };
            n += 1; cnt[want] += 1;
            if (d - lift).abs() > 0.5 { bad += 1; }
            let Some((x, _, _)) = s.choose(b, 1) else { break };
            b = spawn(x, &mut rng);
            if max_exp(b) >= 15 && rng.next() % 8 == 0 { break; }
        }
    }
    println!("splitcheck sumsplit {spl:?} tight {tight} tmap {tmap:?} | {ns} tables | {n} boards, by table {cnt:?} | {bad} disagreements");
}
