//! truth POOL WEIGHTS GAMES TH ROLL EVERY: the real continuation of the 1-ply move and of the 2-ply move.
//! 1-ply pool games. At one board in EVERY (random), the 2-ply scores are computed. Where the search prefers another
//! move by more than TH, both moves are continued by ROLL 1-ply games each, played until death. For each move the
//! output compares three scores of the move: reward + V, reward + B1, and reward + the mean points of the continued
//! games. Bands of adv as in MATH.md Measurement 90. The pool game itself goes on with the 1-ply move.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
struct S { adv: f32, gap: f32, v: [f32; 2], b1: [f32; 2], g: [f64; 2], win: [f64; 2], empty: [u32; 2] }
fn roll(a: u64, rng: &mut Rng, s: &Search, t: &Tables) -> (f64, bool) {
    let mut b = spawn(a, rng); let mut pts = 0f64; let mut won = max_exp(a) >= 15;
    while let Some((x, r, _)) = s.choose(b, 1) { pts += r as f64; if max_exp(x) >= 15 { won = true; } b = spawn(x, rng); }
    (pts, won)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let games: usize = a[3].parse().unwrap(); let th: f32 = a[4].parse().unwrap(); let nroll: usize = a[5].parse().unwrap(); let every: u32 = a[6].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    let t = Tables::new(); let net = Net::load(&a[2], "8x6");
    let t0 = std::time::Instant::now();
    let all: Vec<S> = pool.par_iter().enumerate().flat_map_iter(|(gi, &b0)| {
        let s = Search::new(&net, &t); let mut out = Vec::new();
        let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1) * 0xD1B54A32D192ED03); let mut b = b0;
        loop {
            let s1 = s.scores(b, 1); let Some(i1) = (0..4).filter(|&d| s1[d].is_some()).max_by(|&i, &j| s1[i].unwrap().partial_cmp(&s1[j].unwrap()).unwrap()) else { break };
            if rng.below(every) == 0 {
                let s2 = s.scores(b, 2); let i2 = (0..4).filter(|&d| s2[d].is_some()).max_by(|&i, &j| s2[i].unwrap().partial_cmp(&s2[j].unwrap()).unwrap()).unwrap();
                let adv = s2[i2].unwrap() - s2[i1].unwrap();
                if adv > th {
                    let mut x = S { adv, gap: s1[i1].unwrap() - s1[i2].unwrap(), v: [s1[i1].unwrap(), s1[i2].unwrap()], b1: [s2[i1].unwrap(), s2[i2].unwrap()], g: [0.0; 2], win: [0.0; 2], empty: [0; 2] };
                    for (k, &d) in [i1, i2].iter().enumerate() {
                        let (y, r) = t.mv(b, d); x.empty[k] = count_empty(y);
                        for _ in 0..nroll { let (p, w) = roll(y, &mut rng, &s, &t); x.g[k] += (r as f64 + p) / nroll as f64; if w { x.win[k] += 1.0 / nroll as f64; } }
                    }
                    out.push(x);
                }
            }
            b = spawn(t.mv(b, i1).0, &mut rng);
            if max_exp(b) >= 15 { break; }
        }
        out
    }).collect();
    println!("truth {} | {} pool games | adv > {th} | {nroll} continued games per move | one board in {every} | {} boards | {:.0} s", a[2].rsplit('/').next().unwrap(), pool.len(), all.len(), t0.elapsed().as_secs_f64());
    println!("scores of a move = reward + value. V = network, B1 = one-move backup, G = continued 1-ply games. a1 = 1-ply move, a2 = 2-ply move.");
    let bands = [(th, 1000.0f32), (1000.0, 3000.0), (3000.0, 10000.0), (10000.0, f32::INFINITY), (th, f32::INFINITY)];
    for (lo, hi) in bands {
        let v: Vec<&S> = all.iter().filter(|x| x.adv > lo && x.adv <= hi).collect(); let n = v.len() as f64; if v.is_empty() { continue; }
        let m = |f: &dyn Fn(&S) -> f64| v.iter().map(|x| f(x)).sum::<f64>() / n;
        let se = |f: &dyn Fn(&S) -> f64| { let mu = m(f); (v.iter().map(|x| (f(x) - mu).powi(2)).sum::<f64>() / n / n.max(2.0)).sqrt() };
        println!("adv {lo:.0} to {hi:.0}: {} boards | gap {:.0} adv {:.0}", v.len(), m(&|x| x.gap as f64), m(&|x| x.adv as f64));
        for k in 0..2 {
            println!("  a{}: V {:.0} | B1 {:.0} | G {:.0} +- {:.0} | G - V {:.0} +- {:.0} | G - B1 {:.0} +- {:.0} | reaches 32768 {:.2}% | empty cells {:.2}", k + 1,
                m(&|x| x.v[k] as f64), m(&|x| x.b1[k] as f64), m(&|x| x.g[k]), se(&|x| x.g[k]), m(&|x| x.g[k] - x.v[k] as f64), se(&|x| x.g[k] - x.v[k] as f64),
                m(&|x| x.g[k] - x.b1[k] as f64), se(&|x| x.g[k] - x.b1[k] as f64), 100.0 * m(&|x| x.win[k]), m(&|x| x.empty[k] as f64));
        }
        println!("  G(a2) - G(a1) {:.0} +- {:.0} | reaches 32768: a2 - a1 {:.2}% +- {:.2}", m(&|x| x.g[1] - x.g[0]), se(&|x| x.g[1] - x.g[0]), 100.0 * m(&|x| x.win[1] - x.win[0]), 100.0 * se(&|x| x.win[1] - x.win[0]));
    }
}
