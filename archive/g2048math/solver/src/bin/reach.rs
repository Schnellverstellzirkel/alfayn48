//! Exact optimal P(reach tile 2^T) on a WxH board, and the walk-only upper bound (geometry ignored).
//! Usage: reach W H T [sym]
use rayon::prelude::*;
use std::collections::HashMap;
#[derive(Clone, Copy)]
struct G { w: usize, h: usize }
impl G {
    fn n(&self) -> usize { self.w * self.h }
    fn get(b: u64, i: usize) -> u64 { (b >> (4 * i)) & 0xF }
    fn line(&self, d: usize, k: usize) -> Vec<usize> {
        // cells of line k in the order tiles slide toward (index 0 = the wall)
        match d {
            0 => (0..self.w).map(|c| k * self.w + c).collect(),               // left
            1 => (0..self.w).rev().map(|c| k * self.w + c).collect(),         // right
            2 => (0..self.h).map(|r| r * self.w + k).collect(),               // up
            _ => (0..self.h).rev().map(|r| r * self.w + k).collect(),         // down
        }
    }
    fn mv(&self, b: u64, d: usize) -> (u64, u64) {
        let nl = if d < 2 { self.h } else { self.w };
        let mut out = b; let mut rew = 0u64;
        for k in 0..nl {
            let cells = self.line(d, k);
            let vals: Vec<u64> = cells.iter().map(|&i| G::get(b, i)).filter(|&v| v != 0).collect();
            let mut res = Vec::with_capacity(cells.len()); let mut i = 0;
            while i < vals.len() {
                if i + 1 < vals.len() && vals[i] == vals[i + 1] { res.push(vals[i] + 1); rew += 1u64 << (vals[i] + 1); i += 2; }
                else { res.push(vals[i]); i += 1; }
            }
            for (j, &c) in cells.iter().enumerate() {
                let v = if j < res.len() { res[j] } else { 0 };
                out = (out & !(0xFu64 << (4 * c))) | (v << (4 * c));
            }
        }
        (out, rew)
    }
    fn age(&self, b: u64) -> u64 { (0..self.n()).map(|i| { let v = G::get(b, i); if v == 0 { 0 } else { 1u64 << v } }).sum() }
    fn sym(&self, b: u64) -> u64 {
        // canonical form under the board symmetries (8 for square, 4 for rectangle)
        let (w, h) = (self.w, self.h);
        let mut maps: Vec<Box<dyn Fn(usize, usize) -> (usize, usize)>> = vec![
            Box::new(|r, c| (r, c)), Box::new(move |r, c| (r, w - 1 - c)),
            Box::new(move |r, c| (h - 1 - r, c)), Box::new(move |r, c| (h - 1 - r, w - 1 - c))];
        if w == h { maps.push(Box::new(|r, c| (c, r))); maps.push(Box::new(move |r, c| (c, w - 1 - r)));
                    maps.push(Box::new(move |r, c| (h - 1 - c, r))); maps.push(Box::new(move |r, c| (h - 1 - c, w - 1 - r))); }
        maps.iter().map(|m| { let mut o = 0u64; for r in 0..h { for c in 0..w {
            let (r2, c2) = m(r, c); o |= G::get(b, r * w + c) << (4 * (r2 * w + c2)); } } o }).min().unwrap()
    }
}

fn pc(x: u64) -> u32 { x.count_ones() }
// walk bound: h = S/2 starts at 2,3,4 (p .81,.18,.01), steps +1 (.9) or +2 (.1); a spawn needs pc(h) + 1 <= c
// (lemma 1: the board after the move holds >= pc(h) tiles). Success = h reaches 2^(T-1) (a 2^T tile needs S >= 2^T).
fn walk_bound(c: u32, t: u32) -> f64 {
    let goal = 1u64 << (t - 1);
    let mut p = vec![0f64; goal as usize + 3];
    p[2] = 0.81; p[3] = 0.18; p[4] = 0.01;
    let mut win = 0.0;
    for h in 2..(goal as usize).max(2) { let q = p[h]; if q == 0.0 { continue; }
        if pc(h as u64) + 1 > c { continue; } // board full of distinct-by-count tiles: no room to spawn
        for (d, pr) in [(1usize, 0.9), (2, 0.1)] { let k = h + d; if k as u64 >= goal { win += q * pr } else { p[k] += q * pr } } }
    win + (2..=4usize).filter(|&h| h as u64 >= goal).map(|h| p[h]).sum::<f64>()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G { w: a[1].parse().unwrap(), h: a[2].parse().unwrap() };
    let t: u64 = a[3].parse().unwrap();
    let symm = a.get(4).map_or(false, |s| s == "sym");
    let n = g.n();
    let canon = |b: u64| if symm { g.sym(b) } else { b };
    let won = |b: u64| (0..n).any(|i| G::get(b, i) >= t);
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut init: Vec<(u64, f64)> = vec![];
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1u64, 0.9), (2, 0.1)] { for (vj, pj) in [(1u64, 0.9), (2, 0.1)] {
        let b = (vi << (4 * i)) | (vj << (4 * j));
        init.push((b, pi * pj / (n * (n - 1) / 2) as f64));
        states.entry(g.age(b)).or_default().push(canon(b));
    }}}}
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64; let mut nstates = 0u64;
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let next: Vec<(u64, u64)> = v.par_iter().filter(|&&s| !won(s)).flat_map_iter(|&s| (0..4).filter_map(move |d| { let (x, _) = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, canon(x | (1u64 << (4 * i)))), (age + 4, canon(x | (2u64 << (4 * i))))]))).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            nstates += v.len() as u64; ages.push(age);
            let s2 = std::mem::take(&mut states); states = s2.into_iter().map(|(k, mut v)| { if v.len() > 50_000_000 { v.par_sort_unstable(); v.dedup(); } (k, v) }).collect();
            states.insert(age, v);
        }
        age += 2;
    }
    let mut val: HashMap<u64, Vec<f64>> = HashMap::new();
    let look = |val: &HashMap<u64, Vec<f64>>, states: &HashMap<u64, Vec<u64>>, ag: u64, s: u64| -> f64 {
        let v = &states[&ag]; let i = v.binary_search(&s).expect("missing state"); val[&ag][i] };
    for &ag in ages.iter().rev() {
        let vs = &states[&ag];
        let res: Vec<f64> = vs.par_iter().map(|&s| {
            if won(s) { return 1.0; }
            let mut best = 0.0f64;
            for d in 0..4 { let (x, _) = g.mv(s, d); if x == s { continue; }
                let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
                let v = e.iter().map(|&i| 0.9 * look(&val, &states, ag + 2, canon(x | (1u64 << (4 * i)))) + 0.1 * look(&val, &states, ag + 4, canon(x | (2u64 << (4 * i))))).sum::<f64>() / e.len() as f64;
                best = best.max(v); }
            best }).collect();
        val.insert(ag, res);
    }
    let p: f64 = init.iter().map(|&(b, p)| p * look(&val, &states, g.age(b), canon(b))).sum();
    let wb = walk_bound(n as u32, t as u32);
    println!("{}x{} tile {}: states {nstates}  optimal P = {p:.6e}  walk bound = {wb:.6e}  ratio = {:.4}", g.w, g.h, 1u64 << t, if wb > 0.0 { p / wb } else { f64::NAN });
}
