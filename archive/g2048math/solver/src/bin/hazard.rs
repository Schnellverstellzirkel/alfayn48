//! hazard (Lean agent, 2026-11-21, analysis only): deaths by build step on a small board for three players. Shared code with squeeze.rs.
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

const TOL: f64 = 1e-12;

struct Sp { g: G, states: HashMap<u64, Vec<u64>>, ages: Vec<u64>, t: u64 }
impl Sp {
    fn idx(&self, ag: u64, s: u64) -> usize { self.states[&ag].binary_search(&s).expect("missing state") }
    /// mean over the spawns of val after the afterstate x of age ag
    fn after(&self, val: &HashMap<u64, Vec<f64>>, ag: u64, x: u64) -> f64 {
        let n = self.g.n(); let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
        e.iter().map(|&i| 0.9 * val[&(ag + 2)][self.idx(ag + 2, self.g.sym(x | (1u64 << (4 * i))))]
            + 0.1 * val[&(ag + 4)][self.idx(ag + 4, self.g.sym(x | (2u64 << (4 * i))))]).sum::<f64>() / e.len() as f64
    }
    fn qs(&self, val: &HashMap<u64, Vec<f64>>, ag: u64, s: u64) -> [Option<f64>; 4] {
        let mut q = [None; 4];
        for d in 0..4 { let x = self.g.mv(s, d); if x != s { q[d] = Some(self.after(val, ag, x)); } }
        q
    }
    /// backward pass: value 1 once a tile >= 2^goal is on the board; `pick` chooses the move from the board and the
    /// values of the successor layer (None: dead board)
    fn pass(&self, goal: u64, pick: &(dyn Fn(u64, u64, &HashMap<u64, Vec<f64>>) -> Option<f64> + Sync)) -> HashMap<u64, Vec<f64>> {
        let mut val: HashMap<u64, Vec<f64>> = HashMap::new();
        for &ag in self.ages.iter().rev() {
            let vs = &self.states[&ag];
            let res: Vec<f64> = vs.par_iter().map(|&s| {
                if self.g.maxe(s) >= goal { return 1.0; }
                pick(s, ag, &val).unwrap_or(0.0) }).collect();
            val.insert(ag, res);
        }
        val
    }
}


fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G { w: a[1].parse().unwrap(), h: a[2].parse().unwrap() };
    let t: u64 = a[3].parse().unwrap();
    let n = g.n();
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut init: Vec<(u64, f64)> = vec![];
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1u64, 0.9), (2, 0.1)] { for (vj, pj) in [(1u64, 0.9), (2, 0.1)] {
        let b = (vi << (4 * i)) | (vj << (4 * j));
        init.push((g.sym(b), pi * pj / (n * (n - 1) / 2) as f64));
        states.entry(g.age(b)).or_default().push(g.sym(b));
    }}}}
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64;
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let next: Vec<(u64, u64)> = v.par_iter().filter(|&&s| g.maxe(s) < t).flat_map_iter(|&s| (0..4).filter_map(move |d| { let x = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, g.sym(x | (1u64 << (4 * i)))), (age + 4, g.sym(x | (2u64 << (4 * i))))]))).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            ages.push(age);
            states.insert(age, v);
        }
        age += 2;
    }
    let sp = Sp { g, states, ages, t };
    let best = |s: u64, ag: u64, val: &HashMap<u64, Vec<f64>>| -> Option<f64> { sp.qs(val, ag, s).iter().flatten().cloned().fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))) };
    // stage goals: v[k] = P(make 2^k) under best play for that goal, k = 2..t
    let mut v: HashMap<u64, HashMap<u64, Vec<f64>>> = HashMap::new();
    for k in 2..=t { v.insert(k, sp.pass(k, &best)); }
    let cons = |s: u64, ag: u64, val: &HashMap<u64, Vec<f64>>| -> Option<f64> {
        let q = sp.qs(val, ag, s);
        let ok: Vec<f64> = (0..4).filter(|&d| q[d].is_some() && !g.breaks(s, g.mv(s, d))).map(|d| q[d].unwrap()).collect();
        if ok.is_empty() { q.iter().flatten().cloned().fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))) } else { Some(ok.iter().cloned().fold(f64::MIN, f64::max)) } };
    let vc = sp.pass(t, &cons);
    let vt = &v[&t];
    let argmax = |q: &[Option<f64>; 4], allow: &dyn Fn(usize) -> bool| -> Option<usize> {
        let mut bd: Option<usize> = None;
        for d in 0..4 { if let Some(x) = q[d] { if allow(d) && bd.map_or(true, |b| x > q[b].unwrap() + TOL) { bd = Some(d); } } } bd };
    // the three players: 0 optimal (ties: keep the corner, then lowest d), 1 stage-greedy (best for making the next tile
    // above the largest; ties by V_T, then lowest d), 2 corner-locked optimum (never takes the unique largest tile out of the corners
    // unless every legal move does; ties lowest d)
    let choose = |p: usize, s: u64, ag: u64| -> Option<usize> {
        match p {
            0 => { let q = sp.qs(vt, ag, s); let qb = q.iter().flatten().cloned().fold(f64::MIN, f64::max); if qb == f64::MIN { return None; }
                   let tied: Vec<usize> = (0..4).filter(|&d| q[d].map_or(false, |x| x >= qb - TOL)).collect();
                   Some(*tied.iter().find(|&&d| !g.breaks(s, g.mv(s, d))).unwrap_or(&tied[0])) }
            1 => { let m = g.maxe(s); let qq = sp.qs(&v[&(m + 1).min(t)], ag, s); let sb = qq.iter().flatten().cloned().fold(f64::MIN, f64::max); if sb == f64::MIN { return None; }
                   let qt = sp.qs(vt, ag, s); let tied: Vec<usize> = (0..4).filter(|&d| qq[d].map_or(false, |x| x >= sb - TOL)).collect();
                   let mut bd = tied[0]; for &d in &tied { if qt[d].unwrap() > qt[bd].unwrap() + TOL { bd = d; } } Some(bd) }
            _ => { let q = sp.qs(&vc, ag, s); argmax(&q, &|d| !g.breaks(s, g.mv(s, d))).or_else(|| argmax(&q, &|_| true)) }
        } };
    // segment of a state: stage m < t-1 -> 100 + m; final stage -> k with 2^t - 2^(k+1) <= sum < 2^t - 2^k (k = t-2 .. 1), 0 = sum >= 2^t - 2
    let seg = |s: u64, ag: u64| -> u64 { let m = g.maxe(s); if m < t - 1 { return 100 + m; }
        let top = 1u64 << t; if ag >= top - 2 { return 0; } (1..=t - 2).rev().find(|&k| ag >= top - (2u64 << k) && ag < top - (1u64 << k)).unwrap() };
    let names = ["optimal", "stage-greedy", "corner-locked"];
    for p in 0..3 {
        let mut mass: HashMap<u64, HashMap<u64, f64>> = HashMap::new();
        for &(b, pr) in &init { *mass.entry(g.age(b)).or_default().entry(b).or_default() += pr; }
        let mut death: HashMap<u64, f64> = HashMap::new(); let mut entry: HashMap<u64, f64> = HashMap::new(); let mut win = 0f64; let mut reach = 0f64;
        for &ag in sp.ages.iter() {
            let Some(layer) = mass.remove(&ag) else { continue };
            for (s, m) in layer {
                if g.maxe(s) >= t { win += m; continue; }
                let sg = seg(s, ag);
                let Some(d) = choose(p, s, ag) else { *death.entry(sg).or_default() += m; continue };
                let x = g.mv(s, d); let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
                for &i in &e { for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * i))); let w = m * pt / e.len() as f64;
                    if g.maxe(s2) == t - 1 { let b = seg(s2, ag + da); if b != sg { *entry.entry(b).or_default() += w; } if sg >= 100 { reach += w; } }
                    *mass.entry(ag + da).or_default().entry(s2).or_default() += w; } }
            }
        }
        let tot: f64 = death.values().sum(); let fin: f64 = entry.iter().filter(|(k, _)| **k < 100).map(|(_, v)| *v).sum::<f64>();
        let _ = fin;
        let pre: f64 = death.iter().filter(|(k, _)| **k >= 100).map(|(_, v)| *v).sum();
        println!("{}x{} to {} {}: P = {:.8} (win mass {:.8}), loss {:.5}%; before the {} {:.5}%, reach the {} {:.5}%",
            g.w, g.h, 1u64 << t, names[p], 1.0 - tot, win, 100.0 * tot, 1u64 << (t - 1), 100.0 * pre, 1u64 << (t - 1), 100.0 * reach);
        for m in 1..t - 1 { if let Some(dm) = death.get(&(100 + m)) { println!("    stage {:>4} (building the {}): deaths per game {:.6}%", 1u64 << m, 1u64 << (m + 1), 100.0 * dm); } }
        for k in (0..=t - 2).rev() {
            let (dm, en) = (death.get(&k).cloned().unwrap_or(0.0), entry.get(&k).cloned().unwrap_or(0.0));
            let lab = if k == 0 { "end (all chain tiles held)".to_string() } else { format!("build {:>3} (sum {}..{})", 1u64 << k, (1u64 << t) - (2u64 << k), (1u64 << t) - (1u64 << k)) };
            println!("    {lab}: entered {:.6}, deaths per game {:.6}%, hazard {:.6}%", en, 100.0 * dm, 100.0 * dm / en.max(1e-300));
        }
    }
    let p0 = |val: &HashMap<u64, Vec<f64>>| init.iter().map(|&(b, p)| p * val[&g.age(b)][sp.idx(g.age(b), b)]).sum::<f64>();
    println!("check: optimal P by the backward pass {:.8}, corner-locked {:.8}", p0(vt), p0(&vc));
}
