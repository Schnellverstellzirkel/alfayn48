//! survive WEIGHTS POOL N SEED PLY curve DMAX | survive WEIGHTS POOL N SEED PLY play PLAYD TOL
//! Exact survival without the network. S(b, d) = the largest probability, over all ways of playing, that d more
//! moves can be made from board b (a 32768 counts as success). Exhaustive expectimax with a memo. A board with d or
//! more empty cells has S = 1 (Lemma 8), and a move with S = 1 ends the maximum.
//! curve: the mean of S(b, D) over the first N pool boards for D = 1..DMAX, next to the share of real games (PLY-ply
//!   with the network) that make D moves or more. If the two curves agree, the deaths are decided before the pool
//!   boards. If the exact curve is far above, a survival search can save games.
//! play: games from the pool boards with the survival-first player. Among the moves whose S(afterstate, PLAYD - 1)
//!   is within TOL of the best, take the best network score at PLY plies. TOL < 0: take the largest S^(-TOL) times score.
//! survive WEIGHTS POOL N SEED PLY dump D: one CSV line per pool board (board, tile sum, tiles, S(b, D), outcome of one
//!   real game, moves to the death, network value).
//! Table rules through the environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP), as bandsearch.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
#[derive(Default)] struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) { for &b in bytes { self.write_u64(b as u64); } }
    fn write_u64(&mut self, x: u64) { let h = (self.0.rotate_left(5) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15); self.0 = h ^ (h >> 29); }
}
type Map = HashMap<u64, f32, BuildHasherDefault<Fx>>;
/// The memo is bounded: at `cap` entries the levels are dropped from the lowest depth up until half is left
/// (G2048_SURV_CAP, default 4,000,000 entries per search, about 130 MB at the worst).
struct Surv<'a> { t: &'a Tables, memo: Vec<Map>, nodes: u64, count: usize, cap: usize }
impl<'a> Surv<'a> {
    fn new(t: &'a Tables, dmax: usize) -> Self {
        let cap = std::env::var("G2048_SURV_CAP").ok().and_then(|x| x.parse().ok()).unwrap_or(4_000_000usize);
        Surv { t, memo: (0..=dmax).map(|_| Map::default()).collect(), nodes: 0, count: 0, cap }
    }
    fn shrink(&mut self) { let mut k = 0; while self.count > self.cap / 2 && k < self.memo.len() { self.count -= self.memo[k].len(); self.memo[k] = Map::default(); k += 1; } }
    /// the largest probability of making d more moves from the board b
    fn s(&mut self, b: u64, d: u32) -> f32 {
        if d == 0 || count_empty(b) >= d { return 1.0; }
        if let Some(&v) = self.memo[d as usize].get(&b) { return v; }
        self.nodes += 1;
        let mut best = 0.0f32;
        for dir in 0..4 { let (y, _) = self.t.mv(b, dir); if y == b { continue; } let v = self.after(y, d - 1); if v > best { best = v; if best >= 1.0 { break; } } }
        if self.count >= self.cap { self.shrink(); }
        if self.memo[d as usize].insert(b, best).is_none() { self.count += 1; }
        best
    }
    /// the same for an afterstate: the new tile comes first, then d more moves
    fn after(&mut self, y: u64, d: u32) -> f32 {
        if d == 0 { return 1.0; }
        let e = count_empty(y);
        if e > d || max_exp(y) >= 15 { return 1.0; }
        let mut v = 0.0f64; let mut all = true;
        for i in 0..16 {
            if (y >> (4 * i)) & 0xF != 0 { continue; }
            let p2 = self.s(y | (1u64 << (4 * i)), d); let p4 = self.s(y | (2u64 << (4 * i)), d);
            if p2 < 1.0 || p4 < 1.0 { all = false; }
            v += 0.9 * p2 as f64 + 0.1 * p4 as f64;
        }
        if all { 1.0 } else { ((v / e as f64) as f32).min(0.999_999) }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6"); let t = Tables::new();
    let n: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(n).collect();
    let name = |s: &str| s.rsplit('/').next().unwrap().to_string();
    if a[6] == "curve" {
        let dmax: usize = a[7].parse().unwrap();
        // real games: the number of moves made before the death (u32::MAX for a game that makes the 32768)
        let real: Vec<u32> = (0..pool.len()).into_par_iter().map(|g| {
            let s = Search::new(&net, &t); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let mut b = pool[g]; let mut m = 0u32;
            loop {
                if max_exp(b) >= 15 { return u32::MAX; }
                let Some((x, _, _)) = s.choose(b, ply) else { return m };
                b = spawn(x, &mut rng); m += 1;
            }
        }).collect();
        let win = real.iter().filter(|&&m| m == u32::MAX).count();
        println!("survive curve | {} | {} | {} boards, seed {seed} | real games at {ply}-ply: 32768 {:.2}%", name(&a[1]), name(&a[2]), pool.len(), 100.0 * win as f64 / pool.len() as f64);
        for d in 1..=dmax {
            let t0 = std::time::Instant::now();
            let r: Vec<(f32, u64)> = pool.par_iter().map(|&b| { let mut sv = Surv::new(&t, dmax); (sv.s(b, d as u32), sv.nodes) }).collect();
            let mean = r.iter().map(|x| x.0 as f64).sum::<f64>() / r.len() as f64;
            let below = |c: f32| 100.0 * r.iter().filter(|x| x.0 < c).count() as f64 / r.len() as f64;
            let alive = 100.0 * real.iter().filter(|&&m| m >= d as u32).count() as f64 / real.len() as f64;
            println!("  D {d:2}: best play makes D moves {:7.3}% | real games {:7.3}% | boards with S < 1: {:6.2}%, S < 0.9: {:6.2}%, S < 0.5: {:6.2}% | {:.0} nodes per board | {:.0} s",
                100.0 * mean, alive, below(1.0), below(0.9), below(0.5), r.iter().map(|x| x.1).sum::<u64>() as f64 / r.len() as f64, t0.elapsed().as_secs_f64());
        }
        for d in [20u32, 30, 40, 60, 80, 120] { println!("  real games that make {d:3} moves or more: {:7.3}%", 100.0 * real.iter().filter(|&&m| m >= d).count() as f64 / real.len() as f64); }
        return;
    }
    if a[6] == "dump" {
        // one line per pool board: the exact bound S(b, D), the outcome of one real game, the network value
        let d: u32 = a[7].parse().unwrap();
        let tsum = |x: u64| -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() };
        let rows: Vec<String> = (0..pool.len()).into_par_iter().map(|g| {
            let s = Search::new(&net, &t); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15)); let b0 = pool[g]; let mut b = b0; let mut m = 0u32;
            let win = loop { if max_exp(b) >= 15 { break true; } let Some((x, _, _)) = s.choose(b, ply) else { break false }; b = spawn(x, &mut rng); m += 1; };
            let mut sv = Surv::new(&t, d as usize); let p = sv.s(b0, d);
            let v = s.scores(b0, 1).iter().flatten().fold(0.0f32, |a, &x| a.max(x));
            format!("{:016x},{},{},{:.6},{},{},{:.0}", b0, tsum(b0), 16 - count_empty(b0), p, win as u8, if win { 0 } else { m }, v)
        }).collect();
        println!("board,sum,tiles,s,win,moves_to_death,v"); for r in rows { println!("{r}"); }
        return;
    }
    let playd: u32 = a[7].parse().unwrap(); let tol: f32 = a[8].parse().unwrap();
    let t0 = std::time::Instant::now();
    let r: Vec<(bool, u64, u64, u64)> = (0..pool.len()).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut sv = Surv::new(&t, playd as usize); let mut rng = Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15));
        let mut b = pool[g]; let (mut moves, mut over, mut risky) = (0u64, 0u64, 0u64);
        loop {
            if max_exp(b) >= 15 { return (true, moves, over, risky); }
            let sc = s.scores(b, ply);
            let mut c: Vec<(usize, f32, f32)> = Vec::with_capacity(4);
            for d in 0..4 { if let Some(v) = sc[d] { let (y, _) = t.mv(b, d); c.push((d, if playd == 0 { 1.0 } else { sv.after(y, playd - 1) }, v)); } }
            if c.is_empty() { return (false, moves, over, risky); }
            let pmax = c.iter().map(|x| x.1).fold(0.0f32, f32::max);
            let netpick = c.iter().copied().max_by(|x, y| x.2.total_cmp(&y.2)).unwrap();
            let pw = |x: &(usize, f32, f32)| x.1.powf(-tol) * x.2.max(1.0);
            let pick = if tol < 0.0 { c.iter().copied().max_by(|x, y| pw(x).total_cmp(&pw(y))).unwrap() }
                else { c.iter().copied().filter(|x| x.1 >= pmax - tol).max_by(|x, y| x.2.total_cmp(&y.2)).unwrap() };
            if pick.0 != netpick.0 { over += 1; }
            if pmax < 1.0 { risky += 1; }
            b = spawn(t.mv(b, pick.0).0, &mut rng); moves += 1;
        }
    }).collect();
    let g = r.len() as f64; let p = r.iter().filter(|x| x.0).count() as f64 / g; let mv: u64 = r.iter().map(|x| x.1).sum();
    println!("survive play | {} | {} | {} games, seed {seed} | network {ply}-ply, survival depth {playd}, tolerance {tol} | 32768 {:.2}% +- {:.2} | {:.3}% of moves changed by the survival rule, {:.3}% of moves with S < 1 | {:.2} s per game per core",
        name(&a[1]), name(&a[2]), r.len(), 100.0 * p, 100.0 * (p * (1.0 - p) / g).sqrt(), 100.0 * r.iter().map(|x| x.2).sum::<u64>() as f64 / mv as f64, 100.0 * r.iter().map(|x| x.3).sum::<u64>() as f64 / mv as f64,
        t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / g);
}
