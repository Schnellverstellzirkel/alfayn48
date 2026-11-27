//! hazard2 (Lean agent, 2026-11-21, analysis only): hazard.rs with less memory and time. Same three players and output.
//! Per state it keeps the board (8 B), V_T (8 B), one stage value at a time (8 B) and one move byte per player.
//! Symmetries are precomputed permutations. Usage: hazard2 W H T
use rayon::prelude::*;
use std::collections::HashMap;
struct G { w: usize, h: usize, perms: Vec<Vec<usize>>, lines: [Vec<Vec<usize>>; 4] }
impl G {
    fn new(w: usize, h: usize) -> G {
        let mut maps: Vec<Box<dyn Fn(usize, usize) -> (usize, usize)>> = vec![
            Box::new(|r, c| (r, c)), Box::new(move |r, c| (r, w - 1 - c)),
            Box::new(move |r, c| (h - 1 - r, c)), Box::new(move |r, c| (h - 1 - r, w - 1 - c))];
        if w == h { maps.push(Box::new(|r, c| (c, r))); maps.push(Box::new(move |r, c| (c, w - 1 - r)));
                    maps.push(Box::new(move |r, c| (h - 1 - c, r))); maps.push(Box::new(move |r, c| (h - 1 - c, w - 1 - r))); }
        let perms = maps.iter().map(|m| { let mut p = vec![0; w * h]; for r in 0..h { for c in 0..w { let (r2, c2) = m(r, c); p[r * w + c] = r2 * w + c2; } } p }).collect();
        let line = |d: usize, k: usize| -> Vec<usize> { match d {
            0 => (0..w).map(|c| k * w + c).collect(), 1 => (0..w).rev().map(|c| k * w + c).collect(),
            2 => (0..h).map(|r| r * w + k).collect(), _ => (0..h).rev().map(|r| r * w + k).collect() } };
        let lines = [0, 1, 2, 3].map(|d| (0..if d < 2 { h } else { w }).map(|k| line(d, k)).collect());
        G { w, h, perms, lines }
    }
    fn n(&self) -> usize { self.w * self.h }
    #[inline] fn get(b: u64, i: usize) -> u64 { (b >> (4 * i)) & 0xF }
    fn mv(&self, b: u64, d: usize) -> u64 {
        let mut out = b;
        for cells in &self.lines[d] {
            let mut vals = [0u64; 16]; let mut nv = 0; for &i in cells { let v = G::get(b, i); if v != 0 { vals[nv] = v; nv += 1; } }
            let mut res = [0u64; 16]; let (mut i, mut nr) = (0, 0);
            while i < nv { if i + 1 < nv && vals[i] == vals[i + 1] { res[nr] = vals[i] + 1; i += 2; } else { res[nr] = vals[i]; i += 1; } nr += 1; }
            for (j, &c) in cells.iter().enumerate() { out = (out & !(0xFu64 << (4 * c))) | (res[j] << (4 * c)); }
        }
        out
    }
    fn age(&self, b: u64) -> u64 { (0..self.n()).map(|i| { let v = G::get(b, i); if v == 0 { 0 } else { 1u64 << v } }).sum() }
    fn sym(&self, b: u64) -> u64 { self.perms.iter().map(|p| { let mut o = 0u64; for i in 0..p.len() { o |= G::get(b, i) << (4 * p[i]); } o }).min().unwrap() }
    fn maxe(&self, b: u64) -> u64 { (0..self.n()).map(|i| G::get(b, i)).max().unwrap() }
    fn corners(&self) -> [usize; 4] { [0, self.w - 1, self.n() - self.w, self.n() - 1] }
    fn cornered(&self, b: u64) -> bool { let m = self.maxe(b); (0..self.n()).filter(|&i| G::get(b, i) == m).count() == 1 && self.corners().iter().any(|&i| G::get(b, i) == m) }
    fn breaks(&self, s: u64, x: u64) -> bool { let m = self.maxe(s); self.cornered(s) && !self.corners().iter().any(|&i| G::get(x, i) >= m) }
}
const TOL: f64 = 1e-12;
type Val = HashMap<u64, Vec<f64>>;
struct Sp { g: G, states: HashMap<u64, Vec<u64>>, ages: Vec<u64> }
impl Sp {
    fn idx(&self, ag: u64, s: u64) -> usize { self.states[&ag].binary_search(&s).expect("missing state") }
    fn after(&self, val: &Val, ag: u64, x: u64) -> f64 {
        let n = self.g.n(); let mut sum = 0.0; let mut ne = 0;
        for i in 0..n { if G::get(x, i) == 0 { ne += 1;
            sum += 0.9 * val[&(ag + 2)][self.idx(ag + 2, self.g.sym(x | (1u64 << (4 * i))))] + 0.1 * val[&(ag + 4)][self.idx(ag + 4, self.g.sym(x | (2u64 << (4 * i))))]; } }
        sum / ne as f64
    }
    fn qs(&self, val: &Val, ag: u64, s: u64) -> [Option<f64>; 4] {
        let mut q = [None; 4]; for d in 0..4 { let x = self.g.mv(s, d); if x != s { q[d] = Some(self.after(val, ag, x)); } } q }
    /// backward pass for the goal 2^goal. f(s, ag, val) returns the value of s and its move byte. Layers older than
    /// two steps are freed unless keep is set.
    fn pass(&self, goal: u64, keep: bool, f: &(dyn Fn(u64, u64, &Val) -> (f64, u8) + Sync)) -> (Val, HashMap<u64, Vec<u8>>) {
        let mut val: Val = HashMap::new(); let mut mvb: HashMap<u64, Vec<u8>> = HashMap::new();
        for &ag in self.ages.iter().rev() {
            let res: Vec<(f64, u8)> = self.states[&ag].par_iter().map(|&s| if self.g.maxe(s) >= goal { (1.0, 255) } else { f(s, ag, &val) }).collect();
            val.insert(ag, res.iter().map(|r| r.0).collect()); mvb.insert(ag, res.iter().map(|r| r.1).collect());
            if !keep { val.remove(&(ag + 4)); }
        }
        (val, mvb)
    }
}
fn best(q: &[Option<f64>; 4]) -> Option<f64> { q.iter().flatten().cloned().fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v)))) }
fn argbest(q: &[Option<f64>; 4], allow: &dyn Fn(usize) -> bool) -> Option<usize> {
    let mut bd: Option<usize> = None; for d in 0..4 { if let Some(x) = q[d] { if allow(d) && bd.map_or(true, |b| x > q[b].unwrap() + TOL) { bd = Some(d); } } } bd }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G::new(a[1].parse().unwrap(), a[2].parse().unwrap());
    let t: u64 = a[3].parse().unwrap();
    let n = g.n(); let t0 = std::time::Instant::now();
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut init: Vec<(u64, f64)> = vec![];
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1u64, 0.9), (2, 0.1)] { for (vj, pj) in [(1u64, 0.9), (2, 0.1)] {
        let b = (vi << (4 * i)) | (vj << (4 * j)); init.push((g.sym(b), pi * pj / (n * (n - 1) / 2) as f64)); states.entry(g.age(b)).or_default().push(g.sym(b)); }}}}
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64;
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let next: Vec<(u64, u64)> = v.par_iter().filter(|&&s| g.maxe(s) < t).flat_map_iter(|&s| { let g = &g; (0..4).filter_map(move |d| { let x = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, g.sym(x | (1u64 << (4 * i)))), (age + 4, g.sym(x | (2u64 << (4 * i))))])) }).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            for k in [age + 2, age + 4] { if let Some(l) = states.get_mut(&k) { l.par_sort_unstable(); l.dedup(); } }
            ages.push(age); states.insert(age, v);
        }
        age += 2;
    }
    let nst: usize = states.values().map(|v| v.len()).sum();
    eprintln!("{} states, enumeration {:.1} s", nst, t0.elapsed().as_secs_f64());
    let sp = Sp { g, states, ages }; let g = &sp.g;
    // V_T in full, and the optimal player's move (ties: keep the corner, then lowest d)
    let (vt, opt) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(val, ag, s); let Some(qb) = best(&q) else { return (0.0, 255) };
        let tied: Vec<usize> = (0..4).filter(|&d| q[d].map_or(false, |x| x >= qb - TOL)).collect();
        (qb, *tied.iter().find(|&&d| !g.breaks(s, g.mv(s, d))).unwrap_or(&tied[0]) as u8) });
    eprintln!("V_T {:.1} s", t0.elapsed().as_secs_f64());
    // stage-greedy: in stage m the best move for making 2^(m+1), ties by V_T then lowest d
    let mut gr: HashMap<u64, Vec<u8>> = sp.ages.iter().map(|&ag| (ag, vec![255u8; sp.states[&ag].len()])).collect();
    for k in 2..=t {
        let (_, mb) = sp.pass(k, false, &|s, ag, val| { let qq = sp.qs(val, ag, s); let Some(sb) = best(&qq) else { return (0.0, 255) };
            if g.maxe(s) + 1 != k { return (sb, 255); }
            let qt = sp.qs(&vt, ag, s); let tied: Vec<usize> = (0..4).filter(|&d| qq[d].map_or(false, |x| x >= sb - TOL)).collect();
            let mut bd = tied[0]; for &d in &tied { if qt[d].unwrap() > qt[bd].unwrap() + TOL { bd = d; } } (sb, bd as u8) });
        for (ag, v) in mb { let gl = gr.get_mut(&ag).unwrap(); for (i, d) in v.into_iter().enumerate() { if d != 255 { gl[i] = d; } } }
        eprintln!("stage goal {} {:.1} s", 1u64 << k, t0.elapsed().as_secs_f64());
    }
    // corner-locked optimum
    let (_, cl) = sp.pass(t, false, &|s, ag, val| { let q = sp.qs(val, ag, s);
        match argbest(&q, &|d| !g.breaks(s, g.mv(s, d))).or_else(|| argbest(&q, &|_| true)) { None => (0.0, 255), Some(d) => (q[d].unwrap(), d as u8) } });
    eprintln!("corner-locked {:.1} s", t0.elapsed().as_secs_f64());
    let seg = |s: u64, ag: u64| -> u64 { let m = g.maxe(s); if m < t - 1 { return 100 + m; }
        let top = 1u64 << t; if ag >= top - 2 { return 0; } (1..=t - 2).rev().find(|&k| ag >= top - (2u64 << k) && ag < top - (1u64 << k)).unwrap() };
    let names = ["optimal", "stage-greedy", "corner-locked"];
    for (p, mvb) in [&opt, &gr, &cl].iter().enumerate() {
        let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
        for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
        let mut death: HashMap<u64, f64> = HashMap::new(); let mut entry: HashMap<u64, f64> = HashMap::new(); let (mut win, mut reach) = (0f64, 0f64);
        for &ag in sp.ages.iter() {
            let Some(layer) = mass.remove(&ag) else { continue };
            let st = &sp.states[&ag]; let mb = &mvb[&ag];
            for (i, &m) in layer.iter().enumerate() { if m == 0.0 { continue; }
                let s = st[i];
                if g.maxe(s) >= t { win += m; continue; }
                let sg = seg(s, ag);
                if mb[i] == 255 { *death.entry(sg).or_default() += m; continue; }
                let x = g.mv(s, mb[i] as usize); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * c))); let w = m * pt / ne as f64; let a2 = ag + da;
                    if g.maxe(s2) == t - 1 { let b = seg(s2, a2); if b != sg { *entry.entry(b).or_default() += w; } if sg >= 100 { reach += w; } }
                    let j = sp.idx(a2, s2); mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += w; } }
            }
        }
        let tot: f64 = death.values().sum(); let pre: f64 = death.iter().filter(|(k, _)| **k >= 100).map(|(_, v)| *v).sum();
        println!("{}x{} to {} {}: P = {:.8} (win mass {:.8}), loss {:.5}%; before the {} {:.5}%, reach the {} {:.5}%",
            g.w, g.h, 1u64 << t, names[p], 1.0 - tot, win, 100.0 * tot, 1u64 << (t - 1), 100.0 * pre, 1u64 << (t - 1), 100.0 * reach);
        for m in 1..t - 1 { if let Some(dm) = death.get(&(100 + m)) { println!("    stage {:>4} (building the {}): deaths per game {:.6}%", 1u64 << m, 1u64 << (m + 1), 100.0 * dm); } }
        for k in (0..=t - 2).rev() {
            let (dm, en) = (death.get(&k).cloned().unwrap_or(0.0), entry.get(&k).cloned().unwrap_or(0.0));
            let lab = if k == 0 { "end (all chain tiles held)".to_string() } else { format!("build {:>3} (sum {}..{})", 1u64 << k, (1u64 << t) - (2u64 << k), (1u64 << t) - (1u64 << k)) };
            println!("    {lab}: entered {:.6}, deaths per game {:.6}%, hazard {:.6}%", en, 100.0 * dm, 100.0 * dm / en.max(1e-300));
        }
    }
    let p0: f64 = init.iter().map(|&(b, p)| p * vt[&g.age(b)][sp.idx(g.age(b), b)]).sum();
    println!("check: optimal P by the backward pass {:.8}; {} states, {:.1} s", p0, nst, t0.elapsed().as_secs_f64());
}
