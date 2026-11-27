//! Objective mismatch: the score-optimal policy vs the policy that maximizes P(reach 2^T), solved exactly.
//! Usage: objective W H T [sym]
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
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64;
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let next: Vec<(u64, u64)> = v.par_iter().flat_map_iter(|&s| (0..4).filter_map(move |d| { let (x, _) = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, canon(x | (1u64 << (4 * i)))), (age + 4, canon(x | (2u64 << (4 * i))))]))).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            ages.push(age);
            let s2 = std::mem::take(&mut states); states = s2.into_iter().map(|(k, mut v)| { if v.len() > 50_000_000 { v.par_sort_unstable(); v.dedup(); } (k, v) }).collect();
            states.insert(age, v);
        }
        age += 2;
    }
    // per state: [expected future score (optimal), P(2^T) under the score-optimal policy, optimal P(2^T)]
    let mut val: HashMap<u64, Vec<[f64; 3]>> = HashMap::new();
    let look = |val: &HashMap<u64, Vec<[f64; 3]>>, states: &HashMap<u64, Vec<u64>>, ag: u64, s: u64| -> [f64; 3] {
        let v = &states[&ag]; let i = v.binary_search(&s).expect("missing state"); val[&ag][i] };
    let mut disagree = 0u64; let mut decisions = 0u64;
    for &ag in ages.iter().rev() {
        let vs = &states[&ag];
        let res: Vec<([f64; 3], u8)> = vs.par_iter().map(|&s| {
            let w = won(s);
            let mut opts: Vec<[f64; 3]> = vec![];
            for d in 0..4 { let (x, r) = g.mv(s, d); if x == s { continue; }
                let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
                let mut acc = [r as f64; 3]; acc[1] = 0.0; acc[2] = 0.0;
                for &i in &e { let a2 = look(&val, &states, ag + 2, canon(x | (1u64 << (4 * i)))); let a4 = look(&val, &states, ag + 4, canon(x | (2u64 << (4 * i))));
                    for k in 0..3 { acc[k] += (0.9 * a2[k] + 0.1 * a4[k]) / e.len() as f64; } }
                opts.push(acc); }
            if opts.is_empty() { return ([0.0, if w { 1.0 } else { 0.0 }, if w { 1.0 } else { 0.0 }], 0); }
            let mut bi = 0; for (i, o) in opts.iter().enumerate() { if o[0] > opts[bi][0] { bi = i; } }
            let pstar = opts.iter().map(|o| o[2]).fold(0.0, f64::max);
            let flag = if w || opts.len() < 2 { 0 } else if opts[bi][2] < pstar - 1e-12 { 2 } else { 1 };
            ([opts[bi][0], if w { 1.0 } else { opts[bi][1] }, if w { 1.0 } else { pstar }], flag) }).collect();
        for r in &res { if r.1 > 0 { decisions += 1; } if r.1 == 2 { disagree += 1; } }
        val.insert(ag, res.into_iter().map(|r| r.0).collect());
    }
    let mut tot = [0.0; 3];
    for &(b, p) in &init { let v = look(&val, &states, g.age(b), canon(b)); for k in 0..3 { tot[k] += p * v[k]; } }
    println!("{}x{} tile {}: score-optimal policy: E[score] {:.2}, P = {:.6}  | P-optimal: P = {:.6}  | loss {:.2}% relative | states where the score move is worse for P: {disagree} of {decisions} decisions",
        g.w, g.h, 1u64 << t, tot[0], tot[1], tot[2], 100.0 * (1.0 - tot[1] / tot[2]));
}
