//! Exact final-stage analysis on a small board (Lean agent, 2026-11-21, analysis only).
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
    // forward enumeration, as in reach.rs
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
    let nst: usize = states.values().map(|v| v.len()).sum();
    let sp = Sp { g, states, ages, t };
    let p0 = |val: &HashMap<u64, Vec<f64>>| init.iter().map(|&(b, p)| p * val[&g.age(b)][sp.idx(g.age(b), b)]).sum::<f64>();
    let best = |s: u64, ag: u64, val: &HashMap<u64, Vec<f64>>| -> Option<f64> { sp.qs(val, ag, s).iter().flatten().cloned().fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))) };
    let vt = sp.pass(t, &best);
    let popt = p0(&vt);
    println!("{}x{} tile {}: {} states, optimal P = {:.8}", g.w, g.h, 1u64 << t, nst, popt);
    // (a) constrained optimum: no move that takes the unique largest tile out of the corners (unless every legal move does)
    for (name, only_final) in [("final stage only", true), ("everywhere", false)] {
        let cons = |s: u64, ag: u64, val: &HashMap<u64, Vec<f64>>| -> Option<f64> {
            let q = sp.qs(val, ag, s);
            let restrict = !only_final || g.maxe(s) == t - 1;
            let ok: Vec<f64> = (0..4).filter(|&d| q[d].is_some() && !(restrict && g.breaks(s, g.mv(s, d)))).map(|d| q[d].unwrap()).collect();
            if ok.is_empty() { q.iter().flatten().cloned().fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))) } else { Some(ok.iter().cloned().fold(f64::MIN, f64::max)) } };
        let vc = sp.pass(t, &cons);
        let pc = p0(&vc);
        println!("(a) corner kept ({name}): P = {:.8}, cost of the rule {:.6} points", pc, 100.0 * (popt - pc));
    }
    // stage goals
    let v1 = sp.pass(t - 1, &best);
    let v2 = sp.pass(t - 2, &best);
    // forward visit mass under the optimal policy (ties: keep the corner, then the best stage value, then the lowest d)
    let mut mass: HashMap<u64, HashMap<u64, f64>> = HashMap::new();
    for &(b, p) in &init { *mass.entry(g.age(b)).or_default().entry(b).or_default() += p; }
    let (mut dec_final, mut brk, mut forced, mut brk_loss, mut brk_max) = (0f64, 0f64, 0f64, 0f64, 0f64);
    let mut ex_brk: Vec<(f64, u64, f64)> = vec![];
    let mut sh = [(0f64, 0f64, 0f64, 0f64); 2]; // per stage: decision mass, shaping mass, sum of V_T gain, sum of stage sacrifice
    let mut ex_sh: Vec<(f64, u64, f64, f64, usize)> = vec![];
    for &ag in sp.ages.iter() {
        let Some(layer) = mass.remove(&ag) else { continue };
        for (s, m) in layer {
            if g.maxe(s) >= t { continue; }
            let q = sp.qs(&vt, ag, s);
            let Some(qb) = q.iter().flatten().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v)))) else { continue };
            let stage = g.maxe(s);
            let qst = if stage == t - 2 { Some(sp.qs(&v1, ag, s)) } else if stage == t - 3 { Some(sp.qs(&v2, ag, s)) } else { None };
            let tied: Vec<usize> = (0..4).filter(|&d| q[d].map_or(false, |v| v >= qb - TOL)).collect();
            let keep: Vec<usize> = tied.iter().cloned().filter(|&d| !g.breaks(s, g.mv(s, d))).collect();
            let pool = if keep.is_empty() { tied.clone() } else { keep };
            let d = *pool.iter().max_by(|&&x, &&y| { let k = |d: usize| qst.map_or(0.0, |qq| qq[d].unwrap_or(0.0)); k(x).partial_cmp(&k(y)).unwrap().then(y.cmp(&x)) }).unwrap();
            if stage == t - 1 && g.cornered(s) {
                dec_final += m;
                if g.breaks(s, g.mv(s, d)) {
                    let alt: Vec<f64> = (0..4).filter(|&e| q[e].is_some() && !g.breaks(s, g.mv(s, e))).map(|e| q[e].unwrap()).collect();
                    if alt.is_empty() { forced += m; } else {
                        let l = qb - alt.iter().cloned().fold(f64::MIN, f64::max);
                        brk += m; brk_loss += m * l; brk_max = brk_max.max(l); ex_brk.push((m, s, l)); }
                }
            }
            if let Some(qq) = qst {
                let k = if stage == t - 2 { 0 } else { 1 };
                let sb = qq.iter().flatten().cloned().fold(f64::MIN, f64::max);
                let dst: Vec<usize> = (0..4).filter(|&e| qq[e].map_or(false, |v| v >= sb - TOL)).collect();
                let bt = dst.iter().map(|&e| q[e].unwrap()).fold(f64::MIN, f64::max);
                sh[k].0 += m;
                if qb - bt > TOL { sh[k].1 += m; sh[k].2 += m * (qb - bt); sh[k].3 += m * (sb - qq[d].unwrap()); ex_sh.push((m, s, qb - bt, sb - qq[d].unwrap(), k)); }
            }
            let x = g.mv(s, d); let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
            for &i in &e {
                *mass.entry(ag + 2).or_default().entry(g.sym(x | (1u64 << (4 * i)))).or_default() += m * 0.9 / e.len() as f64;
                *mass.entry(ag + 4).or_default().entry(g.sym(x | (2u64 << (4 * i)))).or_default() += m * 0.1 / e.len() as f64;
            }
        }
    }
    println!("(a) final stage (largest tile {}), cornered decisions per game {:.4}: optimal leaves the corners by choice {:.5} per game ({:.3}% of them), forced {:.5}; mean Q loss of the best corner-keeping move there {:.6}, max {:.6}",
        1u64 << (t - 1), dec_final, brk, 100.0 * brk / dec_final.max(1e-300), forced, brk_loss / brk.max(1e-300), brk_max);
    ex_brk.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for (m, s, l) in ex_brk.iter().take(8) { println!("    mass {:.5}  loss {:.5}  {}", m, l, g.show(*s)); }
    for k in 0..2 {
        let (dm, smass, gain, sac) = sh[k];
        println!("(b) stage making {}: decisions per game {:.4}, optimal move not best for the stage goal {:.5} per game ({:.3}%), mean V_T gain {:.6}, mean stage sacrifice {:.6}",
            1u64 << (t - 1 - k as u64), dm, smass, 100.0 * smass / dm.max(1e-300), gain / smass.max(1e-300), sac / smass.max(1e-300));
    }
    ex_sh.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for (m, s, gn, sc, k) in ex_sh.iter().take(10) { println!("    stage {}  mass {:.5}  V_T gain {:.5}  stage sacrifice {:.5}  {}", 1u64 << (t - 1 - *k as u64), m, gn, sc, g.show(*s)); }
    // the stage-greedy policy: in the two stages, the best move for the stage goal (ties broken by V_T); elsewhere optimal
    let greedy = |s: u64, ag: u64, val: &HashMap<u64, Vec<f64>>| -> Option<f64> {
        let stage = g.maxe(s);
        let qst = if stage == t - 2 { Some(sp.qs(&v1, ag, s)) } else if stage == t - 3 { Some(sp.qs(&v2, ag, s)) } else { None };
        let qv = sp.qs(val, ag, s);
        match qst {
            None => qv.iter().flatten().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v)))),
            Some(qq) => { let sb = qq.iter().flatten().cloned().fold(f64::MIN, f64::max); if sb == f64::MIN { return None; }
                let qt = sp.qs(&vt, ag, s);
                let d = (0..4).filter(|&e| qq[e].map_or(false, |v| v >= sb - TOL)).max_by(|&x, &y| qt[x].unwrap().partial_cmp(&qt[y].unwrap()).unwrap()).unwrap();
                qv[d] } } };
    let vg = sp.pass(t, &greedy);
    let pg = p0(&vg);
    println!("(b) stage-greedy policy in the two stages: P = {:.8}, the arrival shaping is worth {:.6} points", pg, 100.0 * (popt - pg));
}
