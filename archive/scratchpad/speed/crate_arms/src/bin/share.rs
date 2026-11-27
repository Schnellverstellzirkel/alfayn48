//! share POOL WEIGHTS GAMES EVERY: how many weights the 1-ply move and the 2-ply move of the same board share.
//! Plays GAMES 1-ply games from the first boards of POOL (stops at the 32768) and looks at every EVERY-th board.
//! On a board where the 2-ply move a2 differs from the 1-ply move a1 it counts k = the number of the 64 lookups of a1
//! that are also lookups of a2 (same table entry), and prints the means of k / 64, gap, adv and d = gap + adv
//! (MATH.md Lemma 86 and Lemma 87). An update of V(a2) by u through its 64 weights moves V(a1) by u k / 64.
use g2048::{board::*, net::Net};
use rayon::prelude::*;
fn lookups(net: &Net, b: u64) -> Vec<usize> {
    let base = net.stage_base(b); let mut v = Vec::with_capacity(64);
    for x in g2048::net::syms(b) { for p in 0..net.pats.len() { v.push(base + ((p << net.sh) | net.index(x, p))); } }
    v.sort_unstable(); v
}
fn common(a: &[usize], b: &[usize]) -> usize { let (mut i, mut j, mut k) = (0, 0, 0); while i < a.len() && j < b.len() { if a[i] == b[j] { k += 1; i += 1; j += 1; } else if a[i] < b[j] { i += 1; } else { j += 1; } } k }
fn b1(net: &Net, t: &Tables, a: u64) -> f32 {
    let (mut s, mut n) = (0f64, 0);
    for c in 0..16 { if (a >> (4 * c)) & 0xF != 0 { continue; } n += 1;
        for (e, pr) in [(1u64, 0.9f64), (2, 0.1)] { let b = a | (e << (4 * c)); let mut best = 0f32; let mut any = false;
            for d in 0..4 { let (y, r) = t.mv(b, d); if y == b { continue; } let v = r as f32 + net.v(y); if !any || v > best { best = v; any = true; } }
            s += pr * best as f64; } }
    (s / n as f64) as f32
}
/// share of the 64 weights of afterstate `a` that its successor uses (one random spawn, then the 1-ply move). None if the game ends.
fn succ_share(net: &Net, t: &Tables, a: u64, rng: &mut Rng) -> Option<f64> {
    let b = spawn(a, rng); let mut best: Option<(f32, u64)> = None;
    for d in 0..4 { let (y, r) = t.mv(b, d); if y == b { continue; } let v = r as f32 + net.v(y); if best.map_or(true, |x| v > x.0) { best = Some((v, y)); } }
    best.map(|(_, y)| common(&lookups(net, a), &lookups(net, y)) as f64 / 64.0)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap(); let every: usize = a[4].parse().unwrap();
    let pb = std::fs::read(&a[1]).unwrap();
    let pool: Vec<u64> = pb.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6");
    // per game: boards seen, boards where the moves differ, sums of k/64, gap, adv, k/64 of best and runner-up, runner-up boards, histogram of k/64 in tenths
    let res: Vec<([f64; 12], [f64; 11], Vec<(f32, f32, f32, f32)>, [f64; 3])> = pool.par_iter().enumerate().map(|(gi, &b0)| {
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0; let mut o = [0f64; 12]; let mut h = [0f64; 11]; let mut m = 0usize; let mut pairs: Vec<(f32, f32, f32, f32)> = Vec::new(); let mut res1 = [0f64; 3];
        loop {
            let mv: Vec<(u64, f32)> = (0..4).filter_map(|d| { let (y, r) = t.mv(b, d); if y == b { None } else { Some((y, r as f32)) } }).collect();
            if mv.is_empty() { break; }
            let v: Vec<f32> = mv.iter().map(|&(y, r)| r + net.v(y)).collect();
            let i1 = (0..mv.len()).max_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap()).unwrap();
            if m % every == 0 && mv.len() > 1 {
                let s: Vec<f32> = mv.iter().map(|&(y, r)| r + b1(&net, &t, y)).collect();
                let i2 = (0..mv.len()).max_by(|&i, &j| s[i].partial_cmp(&s[j]).unwrap()).unwrap();
                let l1 = lookups(&net, mv[i1].0);
                let ir = (0..mv.len()).filter(|&i| i != i1).max_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap()).unwrap();
                o[0] += 1.0; o[5] += common(&l1, &lookups(&net, mv[ir].0)) as f64 / 64.0; o[6] += 1.0; o[7] += (v[i1] - v[ir]) as f64;
                let mut r2 = Rng(rng.0 ^ 0xABCDEF);
                if let Some(x) = succ_share(&net, &t, mv[i1].0, &mut r2) { o[8] += x; o[9] += 1.0; }
                if i2 != i1 { if let Some(x) = succ_share(&net, &t, mv[i2].0, &mut r2) { o[10] += x; o[11] += 1.0; } }
                if i2 != i1 { let k = common(&l1, &lookups(&net, mv[i2].0)) as f64 / 64.0;
                    o[1] += 1.0; o[2] += k; o[3] += (v[i1] - v[i2]) as f64; o[4] += (s[i2] - s[i1]) as f64; h[(k * 10.0) as usize] += 1.0; pairs.push((v[i1] - v[i2], s[i2] - s[i1], v[i1] - s[i1], (0..16).filter(|c| (b >> (4 * c)) & 0xF == 0).count() as f32)); }
                let e = (v[i1] - s[i1]) as f64; res1[0] += e; res1[1] += e.abs(); res1[2] += (0..16).filter(|c| (b >> (4 * c)) & 0xF == 0).count() as f64;
            }
            b = spawn(mv[i1].0, &mut rng); m += 1;
            if max_exp(b) >= 15 { break; }
        }
        (o, h, pairs, res1)
    }).collect();
    let mut o = [0f64; 12]; let mut h = [0f64; 11];
    for (x, y, _, _) in &res { for i in 0..12 { o[i] += x[i]; } for i in 0..11 { h[i] += y[i]; } }
    println!("{}: {} boards, the 2-ply move differs on {:.2}%", a[2], o[0], 100.0 * o[1] / o[0]);
    println!("  where it differs: shared lookups k/64 = {:.3}, gap {:.0}, adv {:.0}, d {:.0}", o[2] / o[1], o[3] / o[1], o[4] / o[1], (o[3] + o[4]) / o[1]);
    println!("  1-ply move and its runner-up on every board: shared k/64 = {:.3}, gap {:.0}", o[5] / o[6], o[7] / o[6]);
    println!("  weights that an afterstate shares with its successor (one spawn, then the 1-ply move): {:.3} after the 1-ply move, {:.3} after the 2-ply move where it differs", o[8] / o[9], o[10] / o[11]);
    println!("  histogram of k/64 in tenths (0.0-0.1, ..., 1.0): {}", h.iter().map(|x| format!("{:.1}%", 100.0 * x / o[1])).collect::<Vec<_>>().join(" "));
    // quantiles of adv and gap where the moves differ, and the share of the total adv carried by the largest values
    let mut adv: Vec<f32> = res.iter().flat_map(|r| r.2.iter().map(|p| p.1)).collect(); adv.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut gap: Vec<f32> = res.iter().flat_map(|r| r.2.iter().map(|p| p.0)).collect(); gap.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |v: &Vec<f32>, x: f64| v[((v.len() - 1) as f64 * x) as usize];
    let qs = [0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 0.999];
    println!("  adv quantiles 10, 25, 50, 75, 90, 99, 99.9%: {}", qs.iter().map(|&x| format!("{:.0}", q(&adv, x))).collect::<Vec<_>>().join(" "));
    println!("  gap quantiles 10, 25, 50, 75, 90, 99, 99.9%: {}", qs.iter().map(|&x| format!("{:.0}", q(&gap, x))).collect::<Vec<_>>().join(" "));
    let tot: f64 = adv.iter().map(|&x| x as f64).sum();
    for top in [0.001, 0.01, 0.1] { let n = (adv.len() as f64 * top) as usize; let t: f64 = adv[adv.len() - n..].iter().map(|&x| x as f64).sum();
        println!("  the largest {:.1}% of the adv values carry {:.1}% of the total adv", 100.0 * top, 100.0 * t / tot); }
    for th in [100.0f32, 300.0, 1000.0, 3000.0, 10000.0] { let n = adv.iter().filter(|&&x| x > th).count();
        println!("  adv > {:.0}: {:.2}% of the differing boards, {:.3}% of all boards", th, 100.0 * n as f64 / adv.len() as f64, 100.0 * n as f64 / o[0]); }
    // d = gap + adv = e1 + e2 with e1 = V(a1) - B1(a1) (the search lowers the 1-ply move) and e2 = B1(a2) - V(a2) (the search raises the 2-ply move)
    let mut r1 = [0f64; 3]; for r in &res { for i in 0..3 { r1[i] += r.3[i]; } }
    println!("  every board: mean of V(a1) - B1(a1) = {:.0}, mean absolute value {:.0}, mean empty cells {:.2}", r1[0] / o[0], r1[1] / o[0], r1[2] / o[0]);
    let all: Vec<(f32, f32, f32, f32)> = res.iter().flat_map(|r| r.2.iter().cloned()).collect();
    for (lo, hi) in [(0.0f32, 100.0f32), (100.0, 300.0), (300.0, 1000.0), (1000.0, 3000.0), (3000.0, 10000.0), (10000.0, 1e30)] {
        let sel: Vec<&(f32, f32, f32, f32)> = all.iter().filter(|p| p.1 > lo && p.1 <= hi).collect(); let n = sel.len() as f64; if n == 0.0 { continue; }
        let m = |f: &dyn Fn(&(f32, f32, f32, f32)) -> f32| sel.iter().map(|p| f(p) as f64).sum::<f64>() / n;
        let pos = sel.iter().filter(|p| p.2 > p.0 + p.1 - p.2).count() as f64;
        println!("  adv in ({:.0}, {:.0}]: {} boards, gap {:.0}, adv {:.0}, e1 = V(a1) - B1(a1) {:.0}, e2 = B1(a2) - V(a2) {:.0}, e1 > e2 on {:.1}%, gap > e1 on {:.1}%, empty cells {:.2}", lo, hi, sel.len(), m(&|p| p.0), m(&|p| p.1), m(&|p| p.2), m(&|p| p.0 + p.1 - p.2), 100.0 * pos / n, 100.0 * sel.iter().filter(|p| p.0 > p.2).count() as f64 / n, m(&|p| p.3)); }
}
