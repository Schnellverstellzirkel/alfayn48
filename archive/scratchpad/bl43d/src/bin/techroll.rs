//! techroll WEIGHTS NET BOARDS K SEED (techniques agent A, 2026-11-21): position test of the 1024 build. For each line of BOARDS
//! (id, moves before death, board hex, played afterstate hex), every legal move gets K rollouts with rung 3 (4-ply, 5-ply at two or
//! fewer empty cells, cprob 0.05). A rollout wins when a 1024 is made (or the 32768) and loses at the death. Rollout i uses the
//! same spawn stream for every move of the board (paired). Prints the win rate of each move and the paired difference of the
//! best move against the played one, with its standard error.
use g2048::{board::*, net::Net, search::Search};
fn mix(x: u64) -> u64 { let mut x = x.wrapping_add(0x9E3779B97F4A7C15); x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB); x ^ (x >> 31) }
fn has(b: u64, e: u64) -> bool { (0..16).any(|i| { let v = (b >> (4 * i)) & 15; v == e || v >= 15 }) }
fn roll(s: &Search, x: u64, seed: u64) -> (bool, u32) {
    let mut rng = Rng(seed); let mut b = spawn(x, &mut rng); let mut n = 0;
    loop {
        let ply = if count_empty(b) <= 2 { 5 } else { 4 };
        match s.choose(b, ply) { Some((y, _, _)) => { n += 1; if has(y, 10) { return (true, n); } b = spawn(y, &mut rng); }, None => return (false, n) }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let k: u64 = a[4].parse().unwrap(); let seed: u64 = a[5].parse().unwrap();
    let mut s = Search::new(&net, &t); s.cprob = 0.05;
    for (li, line) in std::fs::read_to_string(&a[3]).unwrap().lines().enumerate() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let b = u64::from_str_radix(f[2], 16).unwrap(); let played = u64::from_str_radix(f[3], 16).unwrap();
        if k == 0 { let ply = if count_empty(b) <= 2 { 5 } else { 4 }; let c = s.choose(b, ply).map(|q| q.2);
            let pd = (0..4).find(|&d| t.mv(b, d).0 == played && t.mv(b, d).0 != b);
            println!("{} {} {:016x} rung3 d{:?} played d{:?}", f[0], f[1], b, c, pd); continue; }
        if has(b, 10) { println!("{} {} skip: a 1024 on the board", f[0], f[1]); continue; }
        let t0 = std::time::Instant::now();
        let mut res: Vec<(usize, u64, Vec<bool>)> = vec![]; let mut nmoves = 0u64;
        for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; }
            let v: Vec<bool> = (0..k).map(|i| { let (w, n) = roll(&s, x, mix(seed ^ ((li as u64) << 32) ^ i)); nmoves += n as u64; w }).collect();
            res.push((d, x, v)); }
        let pi = res.iter().position(|r| r.1 == played);
        let rate = |v: &Vec<bool>| v.iter().filter(|&&w| w).count() as f64 / k as f64;
        let bi = (0..res.len()).max_by(|&i, &j| rate(&res[i].2).partial_cmp(&rate(&res[j].2)).unwrap()).unwrap();
        let mut line_out = format!("{} {} {:016x}", f[0], f[1], b);
        for r in &res { line_out += &format!(" | d{}{} {:.3}", r.0, if Some(res.iter().position(|q| q.1 == r.1).unwrap()) == pi { "*" } else { "" }, rate(&r.2)); }
        if let Some(p) = pi {
            let dif: Vec<f64> = (0..k as usize).map(|i| res[bi].2[i] as i32 as f64 - res[p].2[i] as i32 as f64).collect();
            let m = dif.iter().sum::<f64>() / k as f64; let var = dif.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (k as f64 - 1.0);
            line_out += &format!(" | best d{} minus played {:+.3} +- {:.3}", res[bi].0, m, (var / k as f64).sqrt());
        } else { line_out += " | played move not found"; }
        println!("{} | {} rollout moves, {:.0} s", line_out, nmoves, t0.elapsed().as_secs_f64());
    }
}
