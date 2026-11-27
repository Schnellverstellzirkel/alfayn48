//! tunnel (Lean agent, 2026-11-21, analysis only): the decisions where the corner-locked player loses to the optimum,
//! by the exact identity P_opt - P_cl = sum over states of mu_cl(s) (V*(s) - Q*(s, cl move)). Usage: tunnel W H T SEG [TOP]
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


fn show(g: &G, b: u64) -> String { (0..g.h).map(|r| (0..g.w).map(|c| { let v = G::get(b, r * g.w + c); if v == 0 { ".".to_string() } else { (1u64 << v).to_string() } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn merges(g: &G, s: u64, x: u64) -> usize { let c = |b: u64| (0..g.n()).filter(|&i| G::get(b, i) != 0).count(); c(s) - c(x) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G::new(a[1].parse().unwrap(), a[2].parse().unwrap());
    let t: u64 = a[3].parse().unwrap(); let want: u64 = a[4].parse().unwrap(); let top: usize = a.get(5).map_or(40, |x| x.parse().unwrap());
    let n = g.n();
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
    let sp = Sp { g, states, ages }; let g = &sp.g;
    let (vt, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(val, ag, s); match best(&q) { None => (0.0, 255), Some(x) => (x, 0) } });
    let (_, cl) = sp.pass(t, false, &|s, ag, val| { let q = sp.qs(val, ag, s);
        match argbest(&q, &|d| !g.breaks(s, g.mv(s, d))).or_else(|| argbest(&q, &|_| true)) { None => (0.0, 255), Some(d) => (q[d].unwrap(), d as u8) } });
    let seg = |s: u64, ag: u64| -> u64 { let m = g.maxe(s); if m < t - 1 { return 100 + m; }
        let tp = 1u64 << t; if ag >= tp - 2 { return 0; } (1..=t - 2).rev().find(|&k| ag >= tp - (2u64 << k) && ag < tp - (1u64 << k)).unwrap() };
    let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
    for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
    let mut adv: HashMap<u64, f64> = HashMap::new(); let mut ex: Vec<(f64, f64, f64, u64, usize, usize, [Option<f64>; 4])> = vec![];
    let dn = ["left", "right", "up", "down"];
    for &ag in sp.ages.iter() {
        let Some(layer) = mass.remove(&ag) else { continue };
        let st = &sp.states[&ag]; let mb = &cl[&ag];
        for (i, &m) in layer.iter().enumerate() { if m == 0.0 { continue; }
            let s = st[i]; if g.maxe(s) >= t || mb[i] == 255 { continue; }
            let d = mb[i] as usize; let q = sp.qs(&vt, ag, s); let qb = best(&q).unwrap(); let gap = qb - q[d].unwrap();
            let sg = seg(s, ag); *adv.entry(sg).or_default() += m * gap;
            if sg == want && gap > 1e-12 { let dopt = argbest(&q, &|_| true).unwrap(); ex.push((m * gap, m, gap, s, dopt, d, q)); }
            let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
            for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } }
        }
    }
    let tot: f64 = adv.values().sum();
    let p0: f64 = init.iter().map(|&(b, p)| p * vt[&g.age(b)][sp.idx(g.age(b), b)]).sum();
    println!("{}x{} to {}: P_opt {:.8}, P_opt - P_cl by the identity {:.6} points", g.w, g.h, 1u64 << t, p0, 100.0 * tot);
    let mut ks: Vec<_> = adv.iter().collect(); ks.sort_by_key(|(k, _)| std::cmp::Reverse(if **k >= 100 { 1000 + **k } else { **k }));
    for (k, v) in ks { let lab = if *k >= 100 { format!("stage {}", 1u64 << (*k - 100)) } else if *k == 0 { "end".to_string() } else { format!("build {}", 1u64 << *k) }; println!("  {lab}: {:.6} points", 100.0 * v); }
    ex.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let sum: f64 = ex.iter().map(|e| e.0).sum();
    println!("segment {}: {} decisions differ, {:.6} points; top {}:", want, ex.len(), 100.0 * sum, top);
    let mut cum = 0.0;
    for (c, m, gap, s, dopt, dcl, q) in ex.iter().take(top) { cum += c;
        let (xo, xc) = (g.mv(*s, *dopt), g.mv(*s, *dcl));
        println!("  {:.5} pts (cum {:.1}%) mass {:.5} gap {:.4} | {} | opt {} -> {} (merges {}) Q {:.4} | lock {} -> {} (merges {}) Q {:.4}",
            100.0 * c, 100.0 * cum / sum, m, gap, show(g, *s), dn[*dopt], show(g, xo), merges(g, *s, xo), q[*dopt].unwrap(), dn[*dcl], show(g, xc), merges(g, *s, xc), q[*dcl].unwrap()); }
    // dump all for classification
    let f = format!("{}/tunnel_seg{}.tsv", std::env::var("OUT").unwrap_or(".".into()), want); let mut o = String::new();
    for (c, m, gap, s, dopt, dcl, _) in &ex { o += &format!("{}\t{}\t{}\t{:x}\t{}\t{}\n", c, m, gap, s, dopt, dcl); } std::fs::write(&f, o).unwrap();
}
