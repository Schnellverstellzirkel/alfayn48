//! Exact solver for WxH 2048 by age (sum of tiles), for measuring compressions.
//! Board: 4 bits per cell, cell (r,c) at index r*W+c, value = exponent (tile 2^e), 0 = empty.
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
    let symm = a.get(3).map_or(false, |s| s == "sym");
    let n = g.n();
    let canon = |b: u64| if symm { g.sym(b) } else { b };
    // forward pass: states per age
    let mut states: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut init: Vec<(u64, f64)> = vec![];
    for i in 0..n { for j in i + 1..n { for (vi, pi) in [(1u64, 0.9), (2, 0.1)] { for (vj, pj) in [(1u64, 0.9), (2, 0.1)] {
        let b = (vi << (4 * i)) | (vj << (4 * j));
        init.push((b, pi * pj / (n * (n - 1) / 2) as f64));
        states.entry(g.age(b)).or_default().push(canon(b));
    }}}}
    let mut ages: Vec<u64> = vec![]; let mut age = 4u64; let mut nstates = 0u64; let mut nafter = 0u64;
    let mut after: HashMap<u64, Vec<u64>> = HashMap::new();
    loop {
        let maxage = *states.keys().max().unwrap();
        if age > maxage { break; }
        if let Some(mut v) = states.remove(&age) {
            v.par_sort_unstable(); v.dedup();
            let mut aft: Vec<u64> = v.par_iter().flat_map_iter(|&s| (0..4).filter_map(move |d| { let (x, _) = g.mv(s, d); if x != s { Some(canon(x)) } else { None } })).collect();
            aft.par_sort_unstable(); aft.dedup();
            let next: Vec<(u64, u64)> = aft.par_iter().flat_map_iter(|&x| (0..n).filter(move |&i| G::get(x, i) == 0)
                .flat_map(move |i| [(age + 2, canon(x | (1u64 << (4 * i)))), (age + 4, canon(x | (2u64 << (4 * i))))])).collect();
            for (ag, s) in next { states.entry(ag).or_default().push(s); }
            nstates += v.len() as u64; nafter += aft.len() as u64;
            after.insert(age, aft); ages.push(age);
            let s2 = std::mem::take(&mut states); states = s2.into_iter().map(|(k, mut v)| { if v.len() > 50_000_000 { v.par_sort_unstable(); v.dedup(); } (k, v) }).collect();
            states.insert(age, v);
        }
        age += 2;
    }
    println!("{}x{} sym={symm}: states {nstates}, afterstates {nafter}, ages {}..{}", g.w, g.h, ages[0], ages.last().unwrap());
    // backward pass: values of states, by age descending
    let mut val: HashMap<u64, Vec<f64>> = HashMap::new();
    let look = |val: &HashMap<u64, Vec<f64>>, states: &HashMap<u64, Vec<u64>>, ag: u64, s: u64| -> f64 {
        let v = &states[&ag]; let i = v.binary_search(&s).expect("missing state"); val[&ag][i] };
    let aval = |val: &HashMap<u64, Vec<f64>>, states: &HashMap<u64, Vec<u64>>, ag: u64, x: u64| -> f64 {
        let e: Vec<usize> = (0..n).filter(|&i| G::get(x, i) == 0).collect();
        e.iter().map(|&i| 0.9 * look(val, states, ag + 2, canon(x | (1u64 << (4 * i)))) + 0.1 * look(val, states, ag + 4, canon(x | (2u64 << (4 * i))))).sum::<f64>() / e.len() as f64 };
    let mut forced = 0u64; let mut onelegal = 0u64; let mut terminal = 0u64;
    for &ag in ages.iter().rev() {
        let vs = &states[&ag];
        let res: Vec<(f64, u8)> = vs.par_iter().map(|&s| {
            let mut opts = vec![];
            for d in 0..4 { let (x, r) = g.mv(s, d); if x != s { opts.push(r as f64 + aval(&val, &states, ag, canon(x))); } }
            if opts.is_empty() { return (0.0, 0); }
            let best = opts.iter().cloned().fold(f64::MIN, f64::max);
            let alt = opts.iter().filter(|&&o| o >= best - 1e-9 * best.abs().max(1.0)).count() == opts.len();
            (best, if opts.len() == 1 { 1 } else if alt { 2 } else { 3 })
        }).collect();
        for &(_, k) in &res { match k { 0 => terminal += 1, 1 => onelegal += 1, 2 => forced += 1, _ => {} } }
        val.insert(ag, res.iter().map(|r| r.0).collect());
    }
    let ev: f64 = init.iter().map(|&(b, p)| p * look(&val, &states, g.age(b), canon(b))).sum();
    println!("expected score from the start (optimal play): {ev:.4}");
    println!("terminal {terminal}, one legal move {onelegal}, all legal moves equally good {forced}, real decisions {}", nstates - terminal - onelegal - forced);
    // ---- compression analysis ----
    let cells = n;
    // (a) frozen tiles: tiles with exponent >= k, all distinct, with k >= (cells - |B|) + 2, can never merge again
    let pc = |x: u64| x.count_ones() as usize;
    // largest small-tile half-sum reachable from hs when the small tiles have r cells:
    // a spawn needs an empty small cell, so the walk stops where popcount(h) >= r; it steps +1 or +2,
    // so it is stopped for good at the first two consecutive stop points p, p+1 (p+1 is still reachable)
    let hmax = |hs: u64, r: usize| -> u64 { let mut p = hs; loop { if pc(p) >= r && pc(p + 1) >= r { return p + 1; } if pc(p) >= r && p == hs { return p; } p += 1; } };
    let tight = a.get(4).map_or(false, |s| s == "tight");
    let frozen_key = |b: u64| -> (u64, usize) {
        for k in 1..16u64 {
            let big: Vec<u64> = (0..cells).map(|i| G::get(b, i)).filter(|&v| v >= k).collect();
            if big.is_empty() { break; }
            let mut sb = big.clone(); sb.sort(); sb.dedup();
            if sb.len() != big.len() { continue; }
            let r = cells - big.len();
            let ok = if tight {
                let hs: u64 = (0..cells).map(|i| G::get(b, i)).filter(|&v| v > 0 && v < k).map(|v| 1u64 << (v - 1)).sum();
                hmax(hs, r) < (1u64 << (k - 1))
            } else { k as usize >= r + 2 };
            if ok {
                let mut o = b; for i in 0..cells { if G::get(b, i) >= k { o |= 0xFu64 << (4 * i); } }
                return (canon(o), big.len());
            }
        }
        (b, 0)
    };
    let mut groups: HashMap<u64, (f64, f64, u64)> = HashMap::new(); let mut nfrozen = 0u64;
    for &ag in &ages { for (s, v) in states[&ag].iter().zip(&val[&ag]) {
        let (k, nb) = frozen_key(*s); if nb > 0 { nfrozen += 1; }
        let e = groups.entry(k).or_insert((f64::MAX, f64::MIN, 0)); e.0 = e.0.min(*v); e.1 = e.1.max(*v); e.2 += 1;
    }}
    let maxdev = groups.values().map(|g| g.1 - g.0).fold(0.0, f64::max);
    println!("(a) frozen-tile merge: {nfrozen} states have frozen tiles; classes {} vs states {nstates} ({:.2}% saved); max value spread inside a class {maxdev:.3e}",
        groups.len(), 100.0 * (1.0 - groups.len() as f64 / nstates as f64));
    // (b) states reachable under optimal play (first best move on ties)
    let best = |ag: u64, s: u64| -> Option<u64> {
        let mut bv = f64::MIN; let mut bx = None;
        for d in 0..4 { let (x, r) = g.mv(s, d); if x != s { let v = r as f64 + aval(&val, &states, ag, canon(x)); if v > bv + 1e-9 * bv.abs().max(1.0) { bv = v; bx = Some(canon(x)); } } }
        bx };
    let mut seen: HashMap<u64, std::collections::HashSet<u64>> = HashMap::new();
    for &(b, _) in &init { seen.entry(g.age(b)).or_default().insert(canon(b)); }
    let mut nopt = 0u64; let mut nopt_dec = 0u64;
    for &ag in &ages {
        let cur: Vec<u64> = seen.remove(&ag).map(|h| h.into_iter().collect()).unwrap_or_default();
        nopt += cur.len() as u64;
        let nx: Vec<(u64, u64)> = cur.par_iter().flat_map_iter(|&s| { let x = best(ag, s); x.into_iter().flat_map(move |x|
            (0..cells).filter(move |&i| G::get(x, i) == 0).flat_map(move |i| [(ag + 2, canon(x | (1u64 << (4 * i)))), (ag + 4, canon(x | (2u64 << (4 * i))))])) }).collect();
        for (a2, s2) in nx { seen.entry(a2).or_default().insert(s2); }
        nopt_dec += cur.len() as u64;
    }
    println!("(b) states reachable under optimal play: {nopt} of {nstates} ({:.2}%)", 100.0 * nopt as f64 / nstates as f64);
    // (d) distinct values (relative 1e-9): how much information the values really carry
    let mut dv: Vec<i64> = ages.iter().flat_map(|ag| val[ag].iter().map(|v| (v * 1e4).round() as i64)).collect();
    dv.sort_unstable(); dv.dedup();
    println!("(d) distinct state values (to 1e-4): {}", dv.len());
    let _ = nopt_dec;
    let out = format!("/mnt/steamlibrary/g2048math/solver/{}x{}{}.bin", g.w, g.h, if symm { "s" } else { "" });
    let mut buf: Vec<u8> = vec![];
    for &ag in &ages { for (s, v) in states[&ag].iter().zip(&val[&ag]) { buf.extend(s.to_le_bytes()); buf.extend(v.to_le_bytes()); } }
    std::fs::write(&out, buf).unwrap(); println!("wrote {out}");
}
