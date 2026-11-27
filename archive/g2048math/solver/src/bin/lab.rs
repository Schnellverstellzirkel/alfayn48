//! 3x3 lab: is the gap representation or learning? Exact optimum vs an n-tuple net fitted to the exact values
//! vs the same net trained by TD(0), each scored exactly (full policy evaluation).
//! Usage: lab NET MODE ... (see main)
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


struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
           fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 } }

struct Net { feats: Vec<Vec<usize>>, offs: Vec<usize>, w: Vec<f32>, base: usize }
impl Net {
    fn new(pats: &[&str]) -> Net {
        // 8 symmetries of the 3x3 square as cell permutations
        let mut perms: Vec<[usize; 9]> = vec![];
        for k in 0..8 { let mut p = [0usize; 9]; for r in 0..3 { for c in 0..3 {
            let (mut r2, mut c2) = (r, c); if k & 4 != 0 { std::mem::swap(&mut r2, &mut c2); } if k & 1 != 0 { c2 = 2 - c2; } if k & 2 != 0 { r2 = 2 - r2; }
            p[r * 3 + c] = r2 * 3 + c2; } } perms.push(p); }
        // LAB_BASE: symbols per cell (16 by default; 11 is exact on 3x3, where the largest tile is 1024)
        let base: usize = std::env::var("LAB_BASE").ok().map_or(16, |s| s.parse().unwrap());
        let mut feats = vec![]; let mut offs = vec![]; let mut off = 0usize;
        for p in pats { let cells: Vec<usize> = p.chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
            for q in &perms { feats.push(cells.iter().map(|&c| q[c]).collect::<Vec<usize>>()); offs.push(off); }
            off += base.pow(cells.len() as u32); }
        Net { feats, offs, w: vec![0.0; off], base }
    }
    #[inline] fn idx(&self, b: u64, f: usize) -> usize { let mut i = 0; for &c in &self.feats[f] { i = i * self.base + G::get(b, c) as usize; } self.offs[f] + i }
    fn v(&self, b: u64) -> f64 { (0..self.feats.len()).map(|f| self.w[self.idx(b, f)] as f64).sum() }
    fn upd(&mut self, b: u64, d: f64) { let d = (d / self.feats.len() as f64) as f32; for f in 0..self.feats.len() { let i = self.idx(b, f); self.w[i] += d; } }
}

fn spawn(g: &G, x: u64, rng: &mut Rng) -> u64 {
    let e: Vec<usize> = (0..9).filter(|&i| G::get(x, i) == 0).collect();
    let i = e[(rng.next() % e.len() as u64) as usize]; x | ((if rng.f() < 0.9 { 1u64 } else { 2 }) << (4 * i)) }
fn start(g: &G, rng: &mut Rng) -> u64 { let b = spawn(g, 0, rng); spawn(g, b, rng) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G { w: 3, h: 3 };
    let pats: Vec<&str> = a[1].split(',').collect();
    let mode = a[2].as_str();
    let n = 9;
    let canon = |b: u64| g.sym(b);
    // ---- exact solve (score) ----
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut init: Vec<(u64, f64)> = vec![];
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1u64, 0.9), (2, 0.1)] { for (vj, pj) in [(1u64, 0.9), (2, 0.1)] {
        let b = (vi << (4 * i)) | (vj << (4 * j)); init.push((b, pi * pj / 36.0)); states.entry(g.age(b)).or_default().push(canon(b)); }}}}
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64;
    loop {
        let maxage = match states.keys().max() { Some(&m) => m, None => break };
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let next: Vec<(u64, u64)> = v.par_iter().flat_map_iter(|&s| (0..4).filter_map(move |d| { let (x, _) = g.mv(s, d); if x != s { Some(x) } else { None } })
                .flat_map(move |x| (0..9).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, canon(x | (1u64 << (4 * i)))), (age + 4, canon(x | (2u64 << (4 * i))))]))).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            ages.push(age); states.insert(age, v);
        }
        age += 2;
    }
    let look = |val: &HashMap<u64, Vec<f64>>, ag: u64, s: u64| -> f64 { let v = &states[&ag]; val[&ag][v.binary_search(&s).unwrap()] };
    let aval = |val: &HashMap<u64, Vec<f64>>, ag: u64, x: u64| -> f64 {
        let e: Vec<usize> = (0..9).filter(|&i| G::get(x, i) == 0).collect();
        e.iter().map(|&i| 0.9 * look(val, ag + 2, canon(x | (1u64 << (4 * i)))) + 0.1 * look(val, ag + 4, canon(x | (2u64 << (4 * i))))).sum::<f64>() / e.len() as f64 };
    // policy evaluation: chooser(s, ag) -> move; returns (E[score], P(512)) from the start
    let evaluate = |choose: &(dyn Fn(u64) -> usize + Sync)| -> (f64, f64) {
        let mut vs: HashMap<u64, Vec<f64>> = HashMap::new(); let mut ps: HashMap<u64, Vec<f64>> = HashMap::new();
        for &ag in ages.iter().rev() {
            let r: Vec<(f64, f64)> = states[&ag].par_iter().map(|&s| {
                let won = (0..9).any(|i| G::get(s, i) >= 9);
                let legal = (0..4).any(|d| g.mv(s, d).0 != s);
                if !legal { return (0.0, if won { 1.0 } else { 0.0 }); }
                let d = choose(s); let (x, rew) = g.mv(s, d);
                (rew as f64 + aval(&vs, ag, x), if won { 1.0 } else { aval(&ps, ag, x) }) }).collect();
            vs.insert(ag, r.iter().map(|q| q.0).collect()); ps.insert(ag, r.iter().map(|q| q.1).collect());
        }
        let e = init.iter().map(|&(b, p)| p * look(&vs, g.age(b), canon(b))).sum();
        let q = init.iter().map(|&(b, p)| p * look(&ps, g.age(b), canon(b))).sum();
        (e, q) };
    // exact optimal values
    let mut val: HashMap<u64, Vec<f64>> = HashMap::new();
    for &ag in ages.iter().rev() {
        let r: Vec<f64> = states[&ag].par_iter().map(|&s| (0..4).filter_map(|d| { let (x, rew) = g.mv(s, d); if x != s { Some(rew as f64 + aval(&val, ag, x)) } else { None } }).fold(0.0, f64::max)).collect();
        val.insert(ag, r);
    }
    let opt_move = |s: u64| -> usize { let ag = g.age(s); let mut best = (f64::MIN, 0);
        for d in 0..4 { let (x, rew) = g.mv(s, d); if x != s { let v = rew as f64 + aval(&val, ag, x); if v > best.0 { best = (v, d); } } } best.1 };
    let (eo, po) = evaluate(&opt_move);
    println!("optimal: E[score] {eo:.2}  P(512) {po:.5}");
    let mut net = Net::new(&pats);
    // optimistic init (as main8): LAB_OI = initial value of every position, split over the features
    if let Ok(v) = std::env::var("LAB_OI") { let w0 = v.parse::<f32>().unwrap() / net.feats.len() as f32; net.w.iter_mut().for_each(|x| *x = w0); println!("optimistic init {v}"); }
    println!("net {:?}: {} weights, {} features", pats, net.w.len(), net.feats.len());
    // LAB_SEED: another training seed (for independent runs). LAB_SAVE: write the weights at the end.
    let mut rng = Rng(0x9E3779B97F4A7C15 ^ std::env::var("LAB_SEED").ok().map_or(0, |s| s.parse::<u64>().unwrap().wrapping_mul(0xD1B54A32D192ED03)));
    let report = |net: &Net, tag: &str| {
        let ch = |s: u64| -> usize { let mut best = (f64::MIN, 0); for d in 0..4 { let (x, rew) = g.mv(s, d); if x != s { let v = rew as f64 + net.v(x); if v > best.0 { best = (v, d); } } } best.1 };
        let (e, p) = evaluate(&ch); println!("{tag}: E[score] {e:.2} ({:.2}% of optimal)  P(512) {p:.5} ({:.2}% of optimal)", 100.0 * e / eo, 100.0 * p / po); };
    if mode == "avg" {
        // lab PATTERNS avg FILE...: the average of the weights of independent runs, reported after each file
        let mut sum = vec![0.0f64; net.w.len()];
        for (k, f) in a[3..].iter().enumerate() {
            let bytes = std::fs::read(f).unwrap(); assert_eq!(bytes.len(), 4 * net.w.len());
            let w: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            net.w.copy_from_slice(&w); report(&net, &format!("run {} alone", k + 1));
            for i in 0..w.len() { sum[i] += w[i] as f64; }
            for i in 0..w.len() { net.w[i] = (sum[i] / (k + 1) as f64) as f32; }
            report(&net, &format!("average of {} runs", k + 1));
        }
        return;
    }
    let games: u64 = a[3].parse().unwrap();
    let alpha: f64 = a[4].parse().unwrap();
    let rounds: usize = a.get(5).map_or(10, |s| s.parse().unwrap());
    let alpha_end: f64 = a.get(6).map_or(alpha, |s| s.parse().unwrap());
    for round in 0..rounds {
        let al = alpha * (alpha_end / alpha).powf(round as f64 / (rounds.max(2) - 1) as f64);
        for _ in 0..games {
            let mut s = start(&g, &mut rng); let mut prev: Option<u64> = None;
            loop {
                let ag = g.age(s);
                if mode == "fitown" {
                    // play the net's own greedy policy, regress each chosen afterstate onto its exact value (no distribution shift)
                    let mut best = (f64::MIN, 0u64);
                    for d in 0..4 { let (x, rew) = g.mv(s, d); if x != s { let v = rew as f64 + net.v(x); if v > best.0 { best = (v, x); } } }
                    if best.0 == f64::MIN { break; }
                    let x = best.1; let target = aval(&val, ag, canon(x)); let err = target - net.v(x); net.upd(x, al * err);
                    s = spawn(&g, x, &mut rng);
                } else if mode == "fit" {
                    // play the optimal policy, regress every afterstate onto its exact value
                    let d = (0..4).find(|&d| g.mv(s, d).0 != s); if d.is_none() { break; }
                    let d = opt_move(canon(s));
                    let cs = canon(s); let (x, _) = g.mv(cs, d);
                    let target = aval(&val, ag, x); let err = target - net.v(x); net.upd(x, al * err);
                    s = spawn(&g, x, &mut rng);
                } else {
                    // TD(0) on afterstates, greedy self-play (as in kernels/td.cu)
                    let mut best = (f64::MIN, 0u64, 0u64);
                    for d in 0..4 { let (x, rew) = g.mv(s, d); if x != s { let v = rew as f64 + net.v(x); if v > best.0 { best = (v, x, rew); } } }
                    if best.1 == 0 && (0..4).all(|d| g.mv(s, d).0 == s) { if let Some(p) = prev { let e = -net.v(p); net.upd(p, al * e); } break; }
                    if let Some(p) = prev { let e = best.0 - net.v(p); net.upd(p, al * e); }
                    prev = Some(best.1); s = spawn(&g, best.1, &mut rng);
                }
            }
        }
        report(&net, &format!("{mode} round {} ({} games, alpha {al:.2e})", round + 1, (round as u64 + 1) * games));
    }
    if let Ok(f) = std::env::var("LAB_SAVE") { let bytes: Vec<u8> = net.w.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(&f, bytes).unwrap(); println!("saved {f}"); }
}
