//! gaproll WEIGHTS NET DIS LMIN N K SEED (techniques agent A, 2026-11-24): the transfer test of the gap shift. DIS = gapread's dis.txt
//! (original, played afterstate, image-best afterstate, image loss, gap level h). Takes N lines with image loss >= LMIN (spread over the
//! file), and from both afterstates runs K paired rollouts (same spawn stream i for both) with our search (rung 3: 4-ply, 5-ply at two or
//! fewer empty cells, cprob 0.05). A rollout wins when a 2^h tile appears (the gap is filled: the image's win event) and loses at the death.
//! Prints per board and pooled: win rate of the image's move minus ours, against the image's predicted loss.
use g2048::{board::*, net::Net, search::Search}; use rayon::prelude::*;
fn mix(x: u64) -> u64 { let mut x = x.wrapping_add(0x9E3779B97F4A7C15); x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB); x ^ (x >> 31) }
fn has(b: u64, e: u64) -> bool { (0..16).any(|i| { let v = (b >> (4 * i)) & 15; v == e || v >= 15 }) }
fn roll(s: &Search, x: u64, h: u64, seed: u64) -> (bool, u32) { if has(x, h) { return (true, 0); }
    let mut rng = Rng(seed); let mut b = spawn(x, &mut rng); let mut n = 0;
    loop { let ply = if count_empty(b) <= 2 { 5 } else { 4 };
        match s.choose(b, ply) { Some((y, _, _)) => { n += 1; if has(y, h) { return (true, n); } b = spawn(y, &mut rng); }, None => return (false, n) } } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let lmin: f64 = a[4].parse().unwrap(); let nmax: usize = a[5].parse().unwrap(); let k: u64 = a[6].parse().unwrap(); let seed: u64 = a[7].parse().unwrap();
    let all: Vec<(u64, u64, u64, f64, u64)> = std::fs::read_to_string(&a[3]).unwrap().lines().filter_map(|l| { let f: Vec<&str> = l.split_whitespace().collect();
        let r = (u64::from_str_radix(f[0], 16).unwrap(), u64::from_str_radix(f[1], 16).unwrap(), u64::from_str_radix(f[2], 16).unwrap(), f[3].parse::<f64>().unwrap(), f[4].parse::<u64>().unwrap()); if r.3 >= lmin { Some(r) } else { None } }).collect();
    let step = (all.len() / nmax.max(1)).max(1); let pick: Vec<_> = all.iter().step_by(step).take(nmax).cloned().collect();
    println!("gaproll: {} lines with image loss >= {lmin}, {} taken, {k} paired rollouts each", all.len(), pick.len());
    let res: Vec<(f64, f64, f64, f64, u64)> = pick.par_iter().enumerate().map(|(li, &(b, xp, xb, loss, h))| { let mut s = Search::new(&net, &t); s.cprob = 0.05;
        let (mut wp, mut wb, mut moves) = (0f64, 0f64, 0u64); let mut d2 = 0f64;
        for i in 0..k { let sd = mix(seed ^ ((li as u64) << 32) ^ i); let (p, n1) = roll(&s, xp, h, sd); let (q, n2) = roll(&s, xb, h, sd); moves += (n1 + n2) as u64;
            wp += p as i32 as f64; wb += q as i32 as f64; let dd = q as i32 as f64 - p as i32 as f64; d2 += dd * dd; }
        println!("{:016x} h {h} image loss {loss:.4} | ours {:.3} image's {:.3} | {} moves", b, wp / k as f64, wb / k as f64, moves);
        (wp / k as f64, wb / k as f64, loss, d2 / k as f64, moves) }).collect();
    let n = res.len() as f64; let md = res.iter().map(|r| r.1 - r.0).sum::<f64>() / n; let ml = res.iter().map(|r| r.2).sum::<f64>() / n;
    let var = res.iter().map(|r| (r.1 - r.0 - md).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    let better = res.iter().filter(|r| r.1 > r.0).count(); let worse = res.iter().filter(|r| r.1 < r.0).count();
    println!("gaproll pooled: {} boards, image's move minus ours {:+.4} +- {:.4} (between-board se), image predicted {:+.4}; image's move better on {better}, ours better on {worse}; ours {:.4}, image's {:.4}",
        res.len(), md, (var / n).sqrt(), ml, res.iter().map(|r| r.0).sum::<f64>() / n, res.iter().map(|r| r.1).sum::<f64>() / n);
}
