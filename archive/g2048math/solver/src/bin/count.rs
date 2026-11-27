//! count (Lean agent, 2026-11-21): reachable states (symmetry-reduced) of W x H to 2^T, by layer; stops past CAP states.
//! Usage: squeeze W H T
//! (a) how often the optimal policy for P(tile 2^T) moves the largest tile out of the corners in the final stage
//!     (largest tile 2^(T-1)), and the price of forbidding that (constrained optimum);
//! (b) arrival shaping: in the stages that make 2^(T-1) and 2^(T-2), how often the optimal move is not the best move
//!     for the stage's own goal (making the next tile), and what a stage-greedy policy loses.
use rayon::prelude::*;
use std::collections::HashMap;
#[derive(Clone, Copy)]
struct G { w: usize, h: usize }
impl G {
    fn n(&self) -> usize { self.w * self.h }
    fn get(b: u64, i: usize) -> u64 { (b >> (4 * i)) & 0xF }
    fn line(&self, d: usize, k: usize) -> Vec<usize> {
        match d {
            0 => (0..self.w).map(|c| k * self.w + c).collect(),
            1 => (0..self.w).rev().map(|c| k * self.w + c).collect(),
            2 => (0..self.h).map(|r| r * self.w + k).collect(),
            _ => (0..self.h).rev().map(|r| r * self.w + k).collect(),
        }
    }
    fn mv(&self, b: u64, d: usize) -> u64 {
        let nl = if d < 2 { self.h } else { self.w };
        let mut out = b;
        for k in 0..nl {
            let cells = self.line(d, k);
            let vals: Vec<u64> = cells.iter().map(|&i| G::get(b, i)).filter(|&v| v != 0).collect();
            let mut res = Vec::with_capacity(cells.len()); let mut i = 0;
            while i < vals.len() {
                if i + 1 < vals.len() && vals[i] == vals[i + 1] { res.push(vals[i] + 1); i += 2; } else { res.push(vals[i]); i += 1; }
            }
            for (j, &c) in cells.iter().enumerate() {
                let v = if j < res.len() { res[j] } else { 0 };
                out = (out & !(0xFu64 << (4 * c))) | (v << (4 * c));
            }
        }
        out
    }
    fn age(&self, b: u64) -> u64 { (0..self.n()).map(|i| { let v = G::get(b, i); if v == 0 { 0 } else { 1u64 << v } }).sum() }
    fn sym(&self, b: u64) -> u64 {
        let (w, h) = (self.w, self.h);
        let mut maps: Vec<Box<dyn Fn(usize, usize) -> (usize, usize)>> = vec![
            Box::new(|r, c| (r, c)), Box::new(move |r, c| (r, w - 1 - c)),
            Box::new(move |r, c| (h - 1 - r, c)), Box::new(move |r, c| (h - 1 - r, w - 1 - c))];
        if w == h { maps.push(Box::new(|r, c| (c, r))); maps.push(Box::new(move |r, c| (c, w - 1 - r)));
                    maps.push(Box::new(move |r, c| (h - 1 - c, r))); maps.push(Box::new(move |r, c| (h - 1 - c, w - 1 - r))); }
        maps.iter().map(|m| { let mut o = 0u64; for r in 0..h { for c in 0..w {
            let (r2, c2) = m(r, c); o |= G::get(b, r * w + c) << (4 * (r2 * w + c2)); } } o }).min().unwrap()
    }
    fn maxe(&self, b: u64) -> u64 { (0..self.n()).map(|i| G::get(b, i)).max().unwrap() }
    fn corners(&self) -> [usize; 4] { [0, self.w - 1, self.n() - self.w, self.n() - 1] }
    /// the largest tile is unique and in a corner
    fn cornered(&self, b: u64) -> bool {
        let m = self.maxe(b); let cnt = (0..self.n()).filter(|&i| G::get(b, i) == m).count();
        cnt == 1 && self.corners().iter().any(|&i| G::get(b, i) == m)
    }
    /// the move from a cornered board leaves no tile of the largest value in a corner
    fn breaks(&self, s: u64, x: u64) -> bool {
        let m = self.maxe(s); self.cornered(s) && !self.corners().iter().any(|&i| G::get(x, i) >= m)
    }
    fn show(&self, b: u64) -> String {
        (0..self.h).map(|r| (0..self.w).map(|c| { let v = G::get(b, r * self.w + c); if v == 0 { ".".to_string() } else { (1u64 << v).to_string() } })
            .collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ")
    }
}


fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G { w: a[1].parse().unwrap(), h: a[2].parse().unwrap() };
    let t: u64 = a[3].parse().unwrap(); let cap: usize = a.get(4).map_or(200_000_000, |x| x.parse().unwrap());
    let n = g.n();
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    for i in 0..n { for j in i + 1..n { for vi in [1u64, 2] { for vj in [1u64, 2] {
        let b = (vi << (4 * i)) | (vj << (4 * j)); states.entry(g.age(b)).or_default().push(g.sym(b)); }}}}
    let (mut age, mut tot, mut peak, mut fin) = (4u64, 0usize, 0usize, 0usize);
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup(); tot += v.len(); peak = peak.max(v.len());
            fin += v.iter().filter(|&&s| g.maxe(s) == t - 1).count();
            if tot > cap { println!("{}x{} to {}: over {} states at sum {}", g.w, g.h, 1u64 << t, cap, age); return; }
            let next: Vec<(u64, u64)> = v.par_iter().filter(|&&s| g.maxe(s) < t).flat_map_iter(|&s| (0..4).filter_map(move |d| { let x = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, g.sym(x | (1u64 << (4 * i)))), (age + 4, g.sym(x | (2u64 << (4 * i))))]))).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            if let Some(l) = states.get_mut(&(age + 2)) { l.par_sort_unstable(); l.dedup(); }
        }
        age += 2;
    }
    println!("{}x{} to {}: {} states, {} in the final stage, largest layer {}", g.w, g.h, 1u64 << t, tot, fin, peak);
}
