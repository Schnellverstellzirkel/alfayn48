//! depth (Lean agent, 2026-11-21, analysis only): depth-k expectimax players with a fixed evaluation (empty cells +
//! LAMBDA x monotone lines; win +1000, dead -1000), k in KS. Hazard by build step and the decision identity against the
//! optimum by segment. The depth-j values are kept for every state (memoised expectimax). Usage: depth W H T LAMBDA K1,K2,...
//! Per state it keeps the board (8 B), V_T (8 B), one stage value at a time (8 B) and one move byte per player.
//! Symmetries are precomputed permutations. Usage: hazard2 W H T
use rayon::prelude::*;
use std::collections::HashMap;
static NOISE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
// complementary error function, Numerical Recipes erfcc (fractional error below 1.2e-7)
fn erfc_(x: f64) -> f64 { let z = x.abs(); let u = 1.0 / (1.0 + 0.5 * z); let r = u * (-z * z - 1.26551223 + u * (1.00002368 + u * (0.37409196 + u * (0.09678418 + u * (-0.18628806 + u * (0.27886807 + u * (-1.13520398 + u * (1.48851587 + u * (-0.82215223 + u * 0.17087277))))))))).exp(); if x >= 0.0 { r } else { 2.0 - r } }
static SHRINK_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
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
/// memoised depth-d expectimax with the evaluation at the leaves (a real player's search); counts distinct nodes
fn memo(g: &G, t: u64, ev: &dyn Fn(u64) -> f64, s: u64, d: usize, tab: &mut HashMap<(u64, usize), f64>) -> f64 {
    let e = ev(s); if d == 0 || e.abs() >= 1000.0 || g.maxe(s) >= t { return e; }
    if let Some(&v) = tab.get(&(s, d)) { return v; }
    let mut bv = f64::MIN; let n = g.n();
    for m in 0..4 { let x = g.mv(s, m); if x == s { continue; } let (mut sum, mut ne) = (0.0, 0);
        for i in 0..n { if G::get(x, i) != 0 { continue; } ne += 1;
            sum += 0.9 * memo(g, t, ev, g.sym(x | (1u64 << (4 * i))), d - 1, tab) + 0.1 * memo(g, t, ev, g.sym(x | (2u64 << (4 * i))), d - 1, tab); }
        bv = bv.max(sum / ne as f64); }
    tab.insert((s, d), bv); bv
}
fn memo_move(g: &G, t: u64, ev: &dyn Fn(u64) -> f64, s: u64, d: usize) -> (Option<usize>, usize) {
    let mut tab = HashMap::new(); let n = g.n(); let mut best: Option<(usize, f64)> = None;
    for m in 0..4 { let x = g.mv(s, m); if x == s { continue; } let (mut sum, mut ne) = (0.0, 0);
        for i in 0..n { if G::get(x, i) != 0 { continue; } ne += 1;
            sum += 0.9 * memo(g, t, ev, g.sym(x | (1u64 << (4 * i))), d - 1, &mut tab) + 0.1 * memo(g, t, ev, g.sym(x | (2u64 << (4 * i))), d - 1, &mut tab); }
        let q = sum / ne as f64; if best.map_or(true, |b| q > b.1 + TOL) { best = Some((m, q)); } }
    (best.map(|b| b.0), tab.len())
}
fn argbest(q: &[Option<f64>; 4], allow: &dyn Fn(usize) -> bool) -> Option<usize> {
    let mut bd: Option<usize> = None; for d in 0..4 { if let Some(x) = q[d] { if allow(d) && bd.map_or(true, |b| x > q[b].unwrap() + TOL) { bd = Some(d); } } } bd }



fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = G::new(a[1].parse().unwrap(), a[2].parse().unwrap());
    let t: u64 = a[3].parse().unwrap(); let lam: f64 = a[4].parse().unwrap(); let mu: f64 = a.get(6).map_or(0.0, |x| x.parse().unwrap());
    let ks: Vec<usize> = a[5].split(',').map(|x| x.parse().unwrap()).collect(); let kmax = *ks.iter().max().unwrap();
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
    let sp = Sp { g, states, ages }; let g = &sp.g;
    let (vt, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(val, ag, s); match best(&q) { None => (0.0, 255), Some(x) => (x, 0) } });
    eprintln!("V* {:.1} s", t0.elapsed().as_secs_f64());
    // the snake path: rows left to right, then right to left, alternating
    let snake: Vec<usize> = (0..g.h).flat_map(|r| { let w = g.w; let v: Vec<usize> = if r % 2 == 0 { (0..w).map(|c| r * w + c).collect() } else { (0..w).rev().map(|c| r * w + c).collect() }; v }).collect();
    // evaluation
    let eval = |s: u64| -> f64 {
        if g.maxe(s) >= t { return 1000.0; }
        if (0..4).all(|d| g.mv(s, d) == s) { return -1000.0; }
        let emp = (0..n).filter(|&i| G::get(s, i) == 0).count() as f64;
        let mut mono = 0.0;
        for d in [0usize, 2] { for cells in &g.lines[d] { let e: Vec<f64> = cells.iter().map(|&i| G::get(s, i) as f64).collect();
            let (mut inc, mut dec) = (0.0, 0.0); for w in e.windows(2) { if w[1] > w[0] { inc += w[1] - w[0]; } else { dec += w[0] - w[1]; } } mono -= inc.min(dec); } }
        // snake gradient from a corner: exponents weighted by their place on the snake path, best of the symmetries
        let mut sn = f64::MIN;
        for pm in &g.perms { let mut v = 0.0; for (k, &c) in snake.iter().enumerate() { let cell = pm.iter().position(|&x| x == c).unwrap(); v += G::get(s, cell) as f64 * (n - k) as f64; } sn = sn.max(v); }
        emp + lam * mono + mu * sn / n as f64 };
    // timing mode (env MEMO = games): real memoised players. Plays MEMO games of the depth-8 player, times every move, and
    // from its states in SEGS (sum 384 to 479) times depth-2/4/8 searches and depth-2 rollouts to the end
    if let Ok(ng) = std::env::var("MEMO") { let ng: u64 = ng.parse().unwrap(); let tp = 1u64 << t;
        let mix = |mut z: u64| -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let mut st = 12345u64; let mut rnd = || -> f64 { st = mix(st); (st >> 11) as f64 / (1u64 << 53) as f64 };
        let ptot: f64 = init.iter().map(|x| x.1).sum();
        let (mut tgame, mut moves, mut wins) = (0.0, 0usize, 0usize); let mut seg_states: Vec<(u64, f64)> = vec![]; // state, time of the game left after it
        for _ in 0..ng { let mut u = rnd() * ptot; let mut b = init[0].0; for &(bb, p) in &init { if u < p { b = bb; break; } u -= p; }
            let mut s = b; let mut ag = g.age(s); let mut times: Vec<(u64, u64, f64)> = vec![];
            loop { if g.maxe(s) >= t { wins += 1; break; } let c0 = std::time::Instant::now(); let (d, _) = memo_move(g, t, &eval, s, 8); let dt = c0.elapsed().as_secs_f64();
                tgame += dt; moves += 1; let Some(d) = d else { break }; times.push((s, ag, dt));
                let x = g.mv(s, d); let em: Vec<usize> = (0..n).filter(|&c| G::get(x, c) == 0).collect();
                let c = em[((rnd() * em.len() as f64) as usize).min(em.len() - 1)]; let (tv, da) = if rnd() < 0.9 { (1u64, 2u64) } else { (2, 4) };
                s = g.sym(x | (tv << (4 * c))); ag += da; }
            eprintln!("memo game: {} moves, {:.2} s so far", times.len(), tgame);
            let mut left = 0.0; for &(s, ag, dt) in times.iter().rev() { left += dt; if g.maxe(s) == t - 1 && ag >= tp - 128 && ag < tp - 32 { seg_states.push((s, left)); } } }
        println!("memo: {} games of the depth-8 player, {} wins, {:.1} moves per game, {:.4} s per game, {:.3} ms per move", ng, wins, moves as f64 / ng as f64, tgame / ng as f64, 1e3 * tgame / moves as f64);
        let ns = seg_states.len(); let roll8 = seg_states.iter().map(|x| x.1).sum::<f64>() / ns as f64;
        let mut tk = [0.0f64; 9]; let mut nodes = [0usize; 9];
        for &(s, _) in &seg_states { for k in [2usize, 4, 8] { let c0 = std::time::Instant::now(); let (_, nn) = memo_move(g, t, &eval, s, k); tk[k] += c0.elapsed().as_secs_f64(); nodes[k] += nn; } }
        let nr = ns.min(3000); let mut troll2 = 0.0; let mut w2 = 0usize;
        for &(s0, _) in seg_states.iter().take(nr) { let mut s = s0; let c0 = std::time::Instant::now();
            loop { if g.maxe(s) >= t { w2 += 1; break; } let (d, _) = memo_move(g, t, &eval, s, 2); let Some(d) = d else { break };
                let x = g.mv(s, d); let em: Vec<usize> = (0..n).filter(|&c| G::get(x, c) == 0).collect();
                let c = em[((rnd() * em.len() as f64) as usize).min(em.len() - 1)]; let tv = if rnd() < 0.9 { 1u64 } else { 2 }; s = g.sym(x | (tv << (4 * c))); }
            troll2 += c0.elapsed().as_secs_f64(); }
        println!("memo: {} states in the builds of the 64 and 32; one depth-8 rollout from them {:.4} s; one depth-2 rollout {:.6} s (wins {:.3})", ns, roll8, troll2 / nr as f64, w2 as f64 / nr as f64);
        for k in [2usize, 4, 8] { println!("memo: depth-{} search value {:.6} s per label, {:.0} distinct nodes", k, tk[k] / ns as f64, nodes[k] as f64 / ns as f64); }
        return; }
    // V_j for j = 0 .. kmax-1: V_0 = eval, V_j(s) = max_d mean_spawn V_{j-1}; terminal states keep their eval value
    let seg = |s: u64, ag: u64| -> u64 { let m = g.maxe(s); if m < t - 1 { return 100 + m; }
        let tp = 1u64 << t; if ag >= tp - 2 { return 0; } (1..=t - 2).rev().find(|&k| ag >= tp - (2u64 << k) && ag < tp - (1u64 << k)).unwrap() };
    // arms (env ARM = a or b, SEGS = list): a uses 1000 (2 V* - 1) at leaves in SEGS, b at leaves outside SEGS
    let arm = std::env::var("ARM").unwrap_or_default();
    let segs: Vec<u64> = std::env::var("SEGS").map(|x| x.split(',').map(|y| y.parse().unwrap()).collect()).unwrap_or_default();
    let fit: Option<Vec<f64>> = std::env::var("FIT").ok().map(|f| std::fs::read(f).unwrap().chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect());
    // FIT2 with FIT2SEGS: a second fit used on the boards of those segments
    let fit2: Option<Vec<f64>> = std::env::var("FIT2").ok().map(|f| std::fs::read(f).unwrap().chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect());
    let f2segs: Vec<u64> = std::env::var("FIT2SEGS").map(|x| x.split(',').map(|y| y.parse().unwrap()).collect()).unwrap_or_default();
    let fitv = |s: u64| -> f64 { let w = if fit2.is_some() && f2segs.contains(&seg(s, g.age(s))) { fit2.as_ref().unwrap() } else { fit.as_ref().unwrap() }; let mut v = w[0];
        for pm in &g.perms { let mut b = 0u64; for i in 0..n { b |= G::get(s, i) << (4 * pm[i]); }
            let c = |i: usize| G::get(b, i) as usize;
            v += w[1 + c(0) * 100 + c(1) * 10 + c(2)] + w[1001 + c(3) * 100 + c(4) * 10 + c(5)] + w[2001 + c(0) * 1000 + c(1) * 100 + c(3) * 10 + c(4)]; }
        v.clamp(0.0, 1.0) };
    let fitraw = std::env::var("FITRAW").is_ok();
    let fitr = |s: u64| -> f64 { let w = fit.as_ref().unwrap(); let mut v = w[0];
        for pm in &g.perms { let mut b = 0u64; for i in 0..n { b |= G::get(s, i) << (4 * pm[i]); }
            let c = |i: usize| G::get(b, i) as usize;
            v += w[1 + c(0) * 100 + c(1) * 10 + c(2)] + w[1001 + c(3) * 100 + c(4) * 10 + c(5)] + w[2001 + c(0) * 1000 + c(1) * 100 + c(3) * 10 + c(4)]; }
        v };
    // control (env LEAFH = k): the exact depth-k heuristic search value at the leaves in SEGS (arm a), no fit
    let leafh: usize = std::env::var("LEAFH").map_or(0, |x| x.parse().unwrap());
    let hk: Option<Val> = if leafh > 0 { let mut cur: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| eval(s)).collect())).collect();
        for _ in 0..leafh { cur = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| { let e = eval(s); if e.abs() >= 1000.0 { e } else { best(&sp.qs(&cur, ag, s)).unwrap() } }).collect())).collect(); }
        eprintln!("exact depth-{} values {:.1} s", leafh, t0.elapsed().as_secs_f64()); Some(cur) } else { None };
    // level jump (env JUMP, win-probability units) added in arm a to every live board that holds the 2^(t-1) tile
    let jump: f64 = std::env::var("JUMP").map_or(0.0, |x| x.parse().unwrap());
    // JUMPWIN: the won boards get the jump too, so the only step left is at the arrival (no drop at the exit)
    let jumpwin = std::env::var("JUMPWIN").is_ok();
    // JUMPALL: the jump goes on every live board (all stages), so only the gaps to the dead and won anchors change
    let jumpall = std::env::var("JUMPALL").is_ok();
    // JUMPSUM = S: the jump goes on live boards with tile sum >= S (a step keyed on the tile sum, like the 4x4 stage tables) instead of the 2^(t-1) tile
    let jumpsum: u64 = std::env::var("JUMPSUM").map_or(0, |x| x.parse().unwrap());
    // NOISE = sigma: V* plus fixed Gaussian-like noise per state (hash of the board) at the live leaves, to model a fit's error
    let noise: f64 = std::env::var("NOISE").map_or(0.0, |x| x.parse().unwrap());
    let nseed: u64 = std::env::var("NSEED").map_or(0, |x| x.parse().unwrap());
    let biase: f64 = std::env::var("BIASE").map_or(0.0, |x| x.parse().unwrap()); let biasp: f64 = std::env::var("BIASP").map_or(0.0, |x| x.parse().unwrap());
    let nz = |s: u64| -> f64 { let mut x = s ^ 0x9E3779B97F4A7C15 ^ nseed.wrapping_mul(0xD1B54A32D192ED03); let mut u = 0.0; for _ in 0..4 { x = x.wrapping_add(0x9E3779B97F4A7C15); let mut z = x; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^= z >> 31; u += (z >> 11) as f64 / (1u64 << 53) as f64; } (u - 2.0) / (1.0f64 / 3.0).sqrt() };
    // DEADC = c_pre,c_post: a dead board is worth v = -c (c_pre before the 2^(t-1) tile, c_post with it); c,c is the same policy as JUMPALL+JUMPWIN with jump c
    // SHRINK = lambda: in the backup, a board's search value is best - lambda (best - mean of its legal moves' values), a James-Stein style pull of the max toward the mean (optimizer's curse); the move choice at each node is unchanged
    let shrink: f64 = std::env::var("SHRINK").map_or(0.0, |x| x.parse().unwrap());
    // POWMEAN = p: backed-up value = power mean of the legal moves' win probabilities (p = 1 mean, large p max); SOFTT = tau: softmax-weighted mean of the moves' win probabilities with temperature tau (win-probability units)
    let powm: f64 = std::env::var("POWMEAN").map_or(0.0, |x| x.parse().unwrap());
    let softt: f64 = std::env::var("SOFTT").map_or(0.0, |x| x.parse().unwrap());
    // SHRINKSEGS = segment codes: apply SHRINK only on boards in those segments (empty: everywhere)
    // SHRINKLM = legal-move counts: apply SHRINK only on boards with that many legal moves (empty: all)
    let shlm: Vec<usize> = std::env::var("SHRINKLM").map_or(vec![], |x| x.split(',').map(|y| y.parse().unwrap()).collect());
    // SHRINKMODE = 2: pull toward the second-best move instead of the mean of the legal moves
    let shmode: u32 = std::env::var("SHRINKMODE").map_or(1, |x| x.parse().unwrap());
    let shlam: Vec<(usize, f64)> = std::env::var("SHRINKLAM").map_or(vec![], |x| x.split(',').map(|y| { let mut it = y.split(':'); (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) }).collect());
    let curse: f64 = std::env::var("CURSE").map_or(0.0, |x| x.parse().unwrap());
    let fitsegs: Vec<u64> = std::env::var("FITSEGS").map_or(vec![], |x| x.split(',').map(|y| y.parse().unwrap()).collect());
    let calshift: f64 = std::env::var("CALSHIFT").map_or(0.0, |x| x.parse().unwrap());
    let shmin: f64 = std::env::var("SHRINKMIN").map_or(f64::MIN, |x| x.parse().unwrap());
    let shmax: f64 = std::env::var("SHRINKMAX").map_or(f64::MAX, |x| x.parse().unwrap());
    let shdead: f64 = std::env::var("SHRINKDEAD").map_or(f64::MAX, |x| x.parse().unwrap());
    let shdeadlo: f64 = std::env::var("SHRINKDEADLO").map_or(f64::MIN, |x| x.parse().unwrap());
    let leafx: f64 = std::env::var("LEAFX").map_or(0.0, |x| x.parse().unwrap());
    let shclamp: bool = std::env::var("SHCLAMP").is_ok();
    let shq: f64 = std::env::var("SHRINKQ").map_or(0.0, |x| x.parse().unwrap());
    let shsegs: Vec<u64> = std::env::var("SHRINKSEGS").map_or(vec![], |x| x.split(',').map(|y| y.parse().unwrap()).collect());
    let deadc: Option<(f64, f64)> = std::env::var("DEADC").ok().map(|x| { let v: Vec<f64> = x.split(',').map(|y| y.parse().unwrap()).collect(); (v[0], v[1]) });
    // frame mode (env FRAME = list of k, Lean agent 2026-11-23): V* restricted to moves that keep the chain frame. The frame is
    // a snake path from a corner holding the largest tile; its chain is the longest strictly decreasing nonzero prefix, capped at k.
    // A move keeps the frame if every chain tile ends on the path at an index no larger than its own (it stays, merges or slides
    // toward the corner). If the largest tile is not in a corner there is no frame. With no keeping move the player breaks the
    // frame (any move; counted). For k <= w the chain lies in the corner's row or column (a row frame); k > w bends into a snake.
    // The restriction applies in all segments, then in each segment alone with V* play outside it.
    if let Ok(fk) = std::env::var("FRAME") {
        let ftie = std::env::var("FRAMETIE").is_ok();
        let kl: Vec<usize> = fk.split(',').map(|x| x.parse().unwrap()).collect(); let (w, h) = (g.w, g.h);
        let fl = |r: usize, c: usize, fr: bool, fc: bool| -> usize { (if fr { h - 1 - r } else { r }) * w + if fc { w - 1 - c } else { c } };
        let mut paths: Vec<Vec<usize>> = vec![];
        for (fr, fc) in [(false, false), (false, true), (true, false), (true, true)] {
            paths.push((0..h).flat_map(|r| { let cs: Vec<usize> = if r % 2 == 0 { (0..w).collect() } else { (0..w).rev().collect() }; cs.into_iter().map(move |c| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect());
            paths.push((0..w).flat_map(|c| { let rs: Vec<usize> = if c % 2 == 0 { (0..h).collect() } else { (0..h).rev().collect() }; rs.into_iter().map(move |r| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect()); }
        let dst = |s: u64, d: usize| -> [usize; 16] { let mut o = [usize::MAX; 16];
            for cells in &g.lines[d] { let src: Vec<usize> = cells.iter().cloned().filter(|&i| G::get(s, i) != 0).collect(); let (mut i, mut j) = (0, 0);
                while i < src.len() { if i + 1 < src.len() && G::get(s, src[i]) == G::get(s, src[i + 1]) { o[src[i]] = cells[j]; o[src[i + 1]] = cells[j]; i += 2; } else { o[src[i]] = cells[j]; i += 1; } j += 1; } } o };
        // the frame is a path with the longest chain (capped at k); the move must keep one such path
        let keep = |s: u64, d: usize, k: usize| -> bool { let m = g.maxe(s); let ds = dst(s, d);
            let ch: Vec<(usize, &Vec<usize>)> = paths.iter().filter(|p| G::get(s, p[0]) == m).map(|p| { let mut l = 1;
                while l < k && l < p.len() && G::get(s, p[l]) != 0 && G::get(s, p[l]) < G::get(s, p[l - 1]) { l += 1; } (l, p) }).collect();
            let Some(lm) = ch.iter().map(|x| x.0).max() else { return true };
            let cv = |p: &Vec<usize>| -> Vec<u64> { (0..lm).map(|a| G::get(s, p[a])).collect() };
            let vm = ch.iter().filter(|x| x.0 == lm).map(|x| cv(x.1)).max().unwrap();
            ch.iter().filter(|x| x.0 == lm && (!ftie || cv(x.1) == vm)).any(|&(l, p)| (0..l).all(|a| p.iter().position(|&c| c == ds[p[a]]).map_or(false, |b| b <= a))) };
        // forward pass of a policy: per segment, arrival mass (entering from another segment) with sums of two value tables,
        // visit mass, and forced-break mass
        let fwdp = |pol: &(dyn Fn(u64, u64, &[Option<f64>; 4]) -> (Option<usize>, bool) + Sync), vq: &Val, va: &Val, vb: &Val| -> HashMap<u64, [f64; 5]> {
            let mut acc: HashMap<u64, [f64; 5]> = HashMap::new(); let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr;
                let e = acc.entry(seg(b, ag)).or_default(); e[0] += pr; e[1] += pr * va[&ag][i]; e[2] += pr * vb[&ag][i]; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<(Option<usize>, bool)> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { pol(st[i], ag, &sp.qs(vq, ag, st[i])) } else { (None, false) }).collect();
                for (i, &m) in layer.iter().enumerate() { let (Some(d), br) = mvs[i] else { continue }; let s = st[i]; let k0 = seg(s, ag);
                    { let e = acc.entry(k0).or_default(); e[3] += m; if br { e[4] += m; } }
                    let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                    for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2); let pm = m * pt / ne as f64;
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += pm;
                        let k2 = seg(s2, a2); if k2 != k0 { let e = acc.entry(k2).or_default(); e[0] += pm; e[1] += pm * va[&a2][j]; e[2] += pm * vb[&a2][j]; } } } } }
            acc };
        let mut sl: Vec<u64> = (1..t - 1).map(|m| 100 + m).collect(); sl.extend((0..=t - 2).rev());
        let lab = |k: u64| -> String { if k >= 100 { format!("stage {}", 1u64 << (k - 100)) } else if k == 0 { "end".to_string() } else { format!("build {}", 1u64 << k) } };
        let pst: f64 = init.iter().map(|&(b, p)| p * vt[&g.age(b)][sp.idx(g.age(b), b)]).sum();
        let optp = |_s: u64, _ag: u64, q: &[Option<f64>; 4]| -> (Option<usize>, bool) { (argbest(q, &|_| true), false) };
        println!("frame: V* P {:.4}", 100.0 * pst);
        for &k in &kl {
            let rp = |inr: &(dyn Fn(u64) -> bool + Sync)| -> Val { sp.pass(t, true, &|s, ag, val| { let q = sp.qs(val, ag, s); let Some(b) = best(&q) else { return (0.0, 255) };
                if !inr(seg(s, ag)) { return (b, 0); } let mut r: Option<f64> = None; for d in 0..4 { if let Some(v) = q[d] { if keep(s, d, k) { r = Some(r.map_or(v, |x: f64| x.max(v))); } } }
                match r { Some(v) => (v, 1), None => (b, 2) } }).0 };
            let va = rp(&|_| true); let pa: f64 = init.iter().map(|&(b, p)| p * va[&g.age(b)][sp.idx(g.age(b), b)]).sum();
            // the restricted player's own path: arrivals, V* and V_F there, forced breaks
            let rpol = |s: u64, ag: u64, q: &[Option<f64>; 4]| -> (Option<usize>, bool) { let _ = ag; match argbest(q, &|d| keep(s, d, k)) { Some(d) => (Some(d), false), None => (argbest(q, &|_| true), true) } };
            let own = fwdp(&rpol, &va, &vt, &va);
            println!("frame k {}: restricted everywhere P {:.4} (loss {:.4} points)", k, 100.0 * pa, 100.0 * (pst - pa));
            for &sg in &sl { let e = own.get(&sg).cloned().unwrap_or_default(); if e[0] < 1e-9 { continue; }
                println!("frame k {} own {:9}: arrivals {:.4}, V* there {:.4}, V_F there {:.4}, gap {:.2} points per arrival; visits {:.3}, forced breaks {:.4} ({:.2}%)",
                    k, lab(sg), e[0], e[1] / e[0], e[2] / e[0], 100.0 * (e[1] - e[2]) / e[0], e[3], e[4], 100.0 * e[4] / e[3].max(1e-12)); }
            for &sg in &sl { let vs = rp(&|x| x == sg); let ps: f64 = init.iter().map(|&(b, p)| p * vs[&g.age(b)][sp.idx(g.age(b), b)]).sum();
                let optk = |s: u64, _ag: u64, q: &[Option<f64>; 4]| -> (Option<usize>, bool) { let d = argbest(q, &|_| true); (d, d.map_or(false, |d| !keep(s, d, k))) };
                let e = fwdp(&optk, &vt, &vt, &vs); let a = e.get(&sg).cloned().unwrap_or_default();
                println!("frame k {} only {:9}: P {:.4} (loss {:.4} points from the start); at V*'s arrivals (mass {:.4}): V* {:.4}, restricted {:.4}, gap {:.2} points per arrival; V* visits {:.3}, V* moves that break the frame {:.2}%",
                    k, lab(sg), 100.0 * ps, 100.0 * (pst - ps), a[0], a[1] / a[0].max(1e-12), a[2] / a[0].max(1e-12), 100.0 * (a[1] - a[2]) / a[0].max(1e-12), a[3], 100.0 * a[4] / a[3].max(1e-12)); }
        }
        return; }
    let deadv = |s: u64| -> f64 { let (a, b) = deadc.unwrap(); let c = if g.maxe(s) < t - 1 { a } else { b }; 1000.0 * (-2.0 * c - 1.0) };
    let leaf = |s: u64, ag: u64| -> f64 { let ins = segs.contains(&seg(s, ag));
        if arm == "a" && ins && deadc.is_some() && g.maxe(s) < t && (0..4).all(|d| g.mv(s, d) == s) { return deadv(s); }
        if arm == "a" && ins && hk.is_some() { let e = eval(s); if e.abs() >= 1000.0 { return e; } return hk.as_ref().unwrap()[&ag][sp.idx(ag, s)]; }
        if (arm == "a" && ins) || (arm == "b" && !ins && g.maxe(s) < t) {
            if fitraw && fit.is_some() && g.maxe(s) < t && !(0..4).all(|d| g.mv(s, d) == s) { return fitr(s); }
            let live = g.maxe(s) < t && !(0..4).all(|d| g.mv(s, d) == s);
            let fl = fit.is_some() && live && (fitsegs.is_empty() || fitsegs.contains(&seg(s, ag)));
            let mut v = if fl { fitv(s) } else { vt[&ag][sp.idx(ag, s)] };
            if noise > 0.0 && NOISE_ON.load(std::sync::atomic::Ordering::Relaxed) && live && fit.is_none() { v += noise * nz(s); }
            if (biase != 0.0 || biasp != 0.0) && live && fit.is_none() { let ne = (0..n).filter(|&c| G::get(s, c) == 0).count() as f64;
                let np = (0..n).filter(|&c| { let v0 = G::get(s, c); v0 != 0 && ((c % g.w + 1 < g.w && G::get(s, c + 1) == v0) || (c + g.w < n && G::get(s, c + g.w) == v0)) }).count() as f64;
                v += biase * (ne - 2.0) / 9.0 + biasp * (np - 2.0) / 6.0; }
            if calshift != 0.0 && fl { v = (v + calshift).clamp(0.0, 1.0); }
            if leafx != 0.0 && fl && SHRINK_ON.load(std::sync::atomic::Ordering::Relaxed) { v = ((leafx * v).exp() - 1.0) / (leafx.exp() - 1.0); }
            if (live && (jumpall || (if jumpsum > 0 { ag >= jumpsum } else { g.maxe(s) == t - 1 }))) || (jumpwin && g.maxe(s) >= t) { v += jump; }
            1000.0 * (2.0 * v - 1.0) } else { eval(s) } };
    // test mode (LAMBDA < 0): the exact V* as the evaluation, so depth 1 must be optimal
    let chain = || -> Vec<Val> {
    let mut vj: Vec<Val> = if lam < 0.0 { vec![vt.clone()] } else { vec![sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| leaf(s, ag)).collect())).collect()] };
    // leaf extension (env LEAFEXT = E, Lean agent 2026-11-23): a live leaf with at most E empty cells is searched one more move and
    // chance node before its value (once only)
    if let Ok(le) = std::env::var("LEAFEXT") { let le: usize = le.parse().unwrap(); let l0 = &vj[0];
        let l1: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().enumerate().map(|(i, &s)| {
            let live = g.maxe(s) < t && !(0..4).all(|d| g.mv(s, d) == s); let e = (0..n).filter(|&c| G::get(s, c) == 0).count();
            if live && e <= le { best(&sp.qs(l0, ag, s)).unwrap() } else { l0[&ag][i] } }).collect())).collect();
        vj[0] = l1; }
    for j in 1..kmax { let prev = &vj[j - 1];
        let nv: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| { if jumpwin && g.maxe(s) >= t { return 1000.0 * (1.0 + 2.0 * jump); } let e = if lam < 0.0 { if g.maxe(s) >= t { 1.0 } else if (0..4).all(|d| g.mv(s, d) == s) { 0.0 } else { 0.5 } } else { eval(s) }; if lam < 0.0 { if g.maxe(s) >= t || (0..4).all(|d| g.mv(s, d) == s) { return e; } } else if e.abs() >= 1000.0 { if e < 0.0 && deadc.is_some() { return deadv(s); } return e; }
            let q = sp.qs(prev, ag, s); let b = best(&q).unwrap(); if powm > 0.0 || softt > 0.0 { let lv: Vec<f64> = q.iter().flatten().map(|&x| ((x / 1000.0 + 1.0) / 2.0).clamp(0.0, 1.0)).collect(); let v = if powm > 0.0 { (lv.iter().map(|&y| y.powf(powm)).sum::<f64>() / lv.len() as f64).powf(1.0 / powm) } else { let mx = lv.iter().cloned().fold(f64::MIN, f64::max); let ws: Vec<f64> = lv.iter().map(|&y| ((y - mx) / softt).exp()).collect(); lv.iter().zip(&ws).map(|(y, w)| y * w).sum::<f64>() / ws.iter().sum::<f64>() }; 1000.0 * (2.0 * v - 1.0) } else if (shrink != 0.0 || !shlam.is_empty() || curse > 0.0 || shq > 0.0) && SHRINK_ON.load(std::sync::atomic::Ordering::Relaxed) && (shsegs.is_empty() || shsegs.contains(&seg(s, ag))) && (shlm.is_empty() || shlm.contains(&q.iter().flatten().count())) { let mut lv: Vec<f64> = q.iter().flatten().copied().collect(); let nl = lv.len(); lv.sort_by(|a, c| c.partial_cmp(a).unwrap()); let m = if shmode == 2 && nl >= 2 { lv[1] } else { lv.iter().sum::<f64>() / nl as f64 }; let gp = (b - m) / 2000.0; let lo = (lv[nl - 1] / 1000.0 + 1.0) / 2.0; let lam = if gp < shmin || gp >= shmax || lo > shdead || lo < shdeadlo { 0.0 } else { shlam.iter().find(|x| x.0 == nl).map_or(shrink, |x| x.1) }; let mut v = b - lam * (b - m); if shq > 0.0 { v -= 2000.0 * shq * ((b - m) / 2000.0).powi(2); } if curse > 0.0 { let th = curse * 2000.0 * std::f64::consts::SQRT_2; for &x in &lv[1..] { let z = (b - x) / th; v -= th * (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt() - (b - x) * 0.5 * erfc_(z / std::f64::consts::SQRT_2); } } if (curse > 0.0 || shq > 0.0) && shclamp { v = v.max(lv[nl - 1]); } v } else { b } }).collect())).collect();
        vj.push(nv); eprintln!("V_{} {:.1} s", j, t0.elapsed().as_secs_f64()); }
    vj };
    let vj = chain();
    // gate mode (env GATE, Lean agent 2026-11-23): depth by the root's empty cells at equal total nodes. Depth-k player =
    // argbest of qs over vj[k-1]; nodes = leaves of the unpruned depth-k tree from the root (N_k). A targeted gate plays depth hi
    // where the root has the gated empty count and lo elsewhere; its control plays hi on a hashed share q of roots, with q set
    // by bisection so the total nodes match. Cost is against V*, by the root's empty cells (0, 1, 2, 3+).
    if std::env::var("GATE").is_ok() {
        let kmx = vj.len(); let emp = |s: u64| (0..n).filter(|&i| G::get(s, i) == 0).count();
        let term = |s: u64| g.maxe(s) >= t || (0..4).all(|d| g.mv(s, d) == s);
        let mut nks: Vec<Val> = vec![sp.ages.iter().map(|&ag| (ag, vec![1.0; sp.states[&ag].len()])).collect()];
        for _ in 1..=kmx { let prev = nks.last().unwrap();
            let cur: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| { if term(s) { return 1.0; } let mut c = 0.0;
                for d in 0..4 { let x = g.mv(s, d); if x == s { continue; } for i in 0..n { if G::get(x, i) != 0 { continue; }
                    let (a2, a4) = (ag + 2, ag + 4); let s2 = g.sym(x | (1u64 << (4 * i))); let s4 = g.sym(x | (2u64 << (4 * i)));
                    c += prev.get(&a2).map_or(1.0, |v| v[sp.idx(a2, s2)]) + prev.get(&a4).map_or(1.0, |v| v[sp.idx(a4, s4)]); } } c }).collect())).collect();
            nks.push(cur); }
        if let Ok(le) = std::env::var("LEAFEXT") { let le: usize = le.parse().unwrap();
            let base: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].iter().enumerate().map(|(i, &s)| if !term(s) && emp(s) <= le { nks[1][&ag][i] } else { 1.0 }).collect())).collect();
            nks = vec![base];
            for _ in 1..=kmx { let prev = nks.last().unwrap();
                let cur: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| { if term(s) { return 1.0; } let mut c = 0.0;
                    for d in 0..4 { let x = g.mv(s, d); if x == s { continue; } for i in 0..n { if G::get(x, i) != 0 { continue; }
                        let (a2, a4) = (ag + 2, ag + 4); let s2 = g.sym(x | (1u64 << (4 * i))); let s4 = g.sym(x | (2u64 << (4 * i)));
                        c += prev.get(&a2).map_or(1.0, |v| v[sp.idx(a2, s2)]) + prev.get(&a4).map_or(1.0, |v| v[sp.idx(a4, s4)]); } } c }).collect())).collect();
                nks.push(cur); } }
        eprintln!("leaf counts {:.1} s", t0.elapsed().as_secs_f64());
        let mix = |mut z: u64| -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let hsh = |s: u64| (mix(s) >> 11) as f64 / (1u64 << 53) as f64;
        // returns P, total nodes, per empty bin [visits, cost, nodes, visits at hi depth]
        let run = |kof: &(dyn Fn(u64) -> usize + Sync)| -> (f64, f64, [[f64; 4]; 4]) {
            let mut mass: HashMap<u64, Vec<f64>> = HashMap::new(); let (mut pw, mut nod) = (0.0, 0.0); let mut bins = [[0.0f64; 4]; 4];
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<(Option<usize>, usize)> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { let k = kof(st[i]); (argbest(&sp.qs(&vj[k - 1], ag, st[i]), &|_| true), k) } else { (None, 0) }).collect();
                for (i, &m) in layer.iter().enumerate() { if m <= 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { pw += m; continue; }
                    let (Some(d), k) = mvs[i] else { continue }; let e = emp(s).min(3); let qs = sp.qs(&vt, ag, s); let c = best(&qs).unwrap() - qs[d].unwrap();
                    let nn = nks[k][&ag][i]; nod += m * nn; let bb = &mut bins[e]; bb[0] += m; bb[1] += m * c; bb[2] += m * nn; if k > 0 { bb[3] += m * k as f64; }
                    let x = g.mv(s, d); let ne = emp(x);
                    for c2 in 0..n { if G::get(x, c2) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c2))); let a2 = ag + da; let j = sp.idx(a2, s2);
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
            (pw, nod, bins) };
        let fmt = |b: &[[f64; 4]; 4]| -> String { (0..4).map(|e| format!("{}{}: visits {:.2} cost {:.2} pts mean depth {:.2} nodes {:.3e}", e, if e == 3 { "+" } else { "" }, b[e][0], 100.0 * b[e][1], b[e][3] / b[e][0].max(1e-12), b[e][2])).collect::<Vec<_>>().join(" | ") };
        for k in 1..=kmx { let (p, nd, b) = run(&|_| k); println!("gate uniform depth {}: P {:.4} nodes {:.4e} | {}", k, 100.0 * p, nd, fmt(&b)); }
        let pairs: Vec<(usize, usize)> = std::env::var("GPAIRS").ok().filter(|x| x != "none").map(|x| x.split(',').map(|y| { let mut it = y.split(':'); (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) }).collect()).unwrap_or(vec![(4, 6), (4, 8), (6, 8), (6, 10), (8, 10)]); let pairs: Vec<(usize, usize)> = if std::env::var("GPAIRS").map_or(false, |x| x == "none") { vec![] } else { pairs };
        let gsel: Vec<String> = std::env::var("GATES").map(|x| x.split(',').map(|y| y.to_string()).collect()).unwrap_or(vec!["0".into(), "1".into(), "0-1".into(), "0-2".into()]);
        let gnames: Vec<String> = gsel.iter().map(|x| format!("empty {}", x)).collect();
        let gates: Vec<(&str, usize, usize)> = gsel.iter().zip(&gnames).map(|(x, nm)| { let mut it = x.split('-'); let a: usize = it.next().unwrap().parse().unwrap(); let b: usize = it.next().map_or(a, |y| y.parse().unwrap()); (nm.as_str(), a, b) }).collect();
        let noctl = std::env::var("NOCTL").is_ok(); let gpre: u32 = std::env::var("GATEPRE").map_or(0, |x| x.parse().unwrap());
        for &(lo, hi) in &pairs { if hi > kmx { continue; }
            for &(gn, e0, e1) in &gates {
                let (p, nd, b) = run(&|s| { let e = emp(s); if e >= e0 && e <= e1 && (gpre == 0 || (gpre == 1 && g.maxe(s) < t - 1) || (gpre == 2 && g.maxe(s) >= t - 1)) { hi } else { lo } });
                let (mut qa, mut qb) = (0.0f64, 1.0f64); let mut ctl = (0.0, 0.0, [[0.0f64; 4]; 4]);
                for _ in 0..(if noctl { 0 } else { 9 }) { let q = 0.5 * (qa + qb); ctl = run(&|s| if hsh(s) < q { hi } else { lo }); if ctl.1 < nd { qa = q; } else { qb = q; } }
                println!("gate {}:{} {}: P {:.4} nodes {:.4e} | control (hashed share {:.3}): P {:.4} nodes {:.4e} | gain {:+.4} points", lo, hi, gn, 100.0 * p, nd, 0.5 * (qa + qb), 100.0 * ctl.0, ctl.1, 100.0 * (p - ctl.0));
                println!("gate {}:{} {} bins: {}", lo, hi, gn, fmt(&b)); println!("gate {}:{} {} control bins: {}", lo, hi, gn, fmt(&ctl.2)); } }
        return; }
    // full-board mode (env FULL, Lean agent 2026-11-23): for V* and the depth-k players in KS, the visit mass by empty cells,
    // deaths per full-board visit, and on live full boards (0 empty cells after the spawn) the one-move death risk h1 of the
    // chosen move, V*, the player's own value and its decision cost, binned by board features. Groups: before the 256, after it.
    if std::env::var("FULL").is_ok() {
        let (w, h) = (g.w, g.h);
        let fl = |r: usize, c: usize, fr: bool, fc: bool| -> usize { (if fr { h - 1 - r } else { r }) * w + if fc { w - 1 - c } else { c } };
        let mut paths: Vec<Vec<usize>> = vec![];
        for (fr, fc) in [(false, false), (false, true), (true, false), (true, true)] {
            paths.push((0..h).flat_map(|r| { let cs: Vec<usize> = if r % 2 == 0 { (0..w).collect() } else { (0..w).rev().collect() }; cs.into_iter().map(move |c| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect());
            paths.push((0..w).flat_map(|c| { let rs: Vec<usize> = if c % 2 == 0 { (0..h).collect() } else { (0..h).rev().collect() }; rs.into_iter().map(move |r| (r, c)) }).map(|(r, c)| fl(r, c, fr, fc)).collect()); }
        let chainlen = |s: u64| -> usize { let m = g.maxe(s); paths.iter().filter(|p| G::get(s, p[0]) == m).map(|p| { let mut l = 1;
            while l < p.len() && G::get(s, p[l]) != 0 && G::get(s, p[l]) < G::get(s, p[l - 1]) { l += 1; } l }).max().unwrap_or(0) };
        let dead = |s: u64| (0..4).all(|d| g.mv(s, d) == s);
        let emp = |s: u64| (0..n).filter(|&i| G::get(s, i) == 0).count();
        let pairs = |s: u64| -> (usize, usize) { let (mut a, mut b) = (0, 0); for r in 0..h { for c in 0..w { let v = G::get(s, r * w + c); if v == 0 { continue; }
            if c + 1 < w && G::get(s, r * w + c + 1) == v { a += 1; if v <= 2 { b += 1; } } if r + 1 < h && G::get(s, (r + 1) * w + c) == v { a += 1; if v <= 2 { b += 1; } } } } (a, b) };
        let h1 = |s: u64, d: usize| -> f64 { let x = g.mv(s, d); if g.maxe(x) >= t { return 0.0; } let ne = emp(x); let mut z = 0.0;
            for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt) in [(1u64, 0.9), (2, 0.1)] { if dead(x | (tv << (4 * c))) { z += pt; } } } z / ne as f64 };
        let fnames = ["legal moves", "equal pairs", "pairs of 2s and 4s", "chain length", "largest tile cornered", "repeated values", "merges of the chosen move"];
        let mut players: Vec<(String, &Val)> = vec![("V*".to_string(), &vt)]; for &k in &ks { players.push((format!("depth {}", k), &vj[k - 1])); }
        for (name, vq) in &players {
            let (vpi, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(vq, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } });
            let p0: f64 = init.iter().map(|&(b, p)| p * vpi[&g.age(b)][sp.idx(g.age(b), b)]).sum();
            // H_j(s), j = 1..4: probability that under this player the first full board comes exactly j moves after s (s not full)
            let mut hv: HashMap<u64, Vec<[f64; 4]>> = HashMap::new();
            for &ag in sp.ages.iter().rev() { let st = &sp.states[&ag];
                let res: Vec<[f64; 4]> = st.par_iter().map(|&s| { let mut o = [0.0f64; 4]; if g.maxe(s) >= t || emp(s) == 0 { return o; }
                    let Some(d) = argbest(&sp.qs(vq, ag, s), &|_| true) else { return o }; let x = g.mv(s, d); let ne = emp(x);
                    for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] { let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let p = pt / ne as f64;
                        if g.maxe(s2) >= t { continue; } if emp(s2) == 0 { o[0] += p; } else { let hh = &hv[&a2][sp.idx(a2, s2)]; for j in 1..4 { o[j] += p * hh[j - 1]; } } } }
                    o }).collect();
                hv.insert(ag, res); }
            let mut pre = [[[0.0f64; 2]; 5]; 2];
            // per group: empties histogram, deaths, full live [mass, h1, V*, own, cost], cost elsewhere [mass, cost]; feature bins [mass, h1, V*, own, h1^2]
            let mut eh = [[0.0f64; 10]; 2]; let mut de = [0.0f64; 2]; let mut fu = [[0.0f64; 5]; 2]; let mut ot = [[0.0f64; 2]; 2]; let mut xr = [[0.0f64; 7]; 2];
            let mut fb = vec![vec![[0.0f64; 5]; 16]; 7 * 2];
            let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<Option<usize>> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { argbest(&sp.qs(vq, ag, st[i]), &|_| true) } else { None }).collect();
                for (i, &m) in layer.iter().enumerate() { if m <= 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { continue; } let gr = if g.maxe(s) < t - 1 { 0 } else { 1 };
                    let e = emp(s); eh[gr][e] += m;
                    let Some(d) = mvs[i] else { de[gr] += m; continue };
                    let qs = sp.qs(&vt, ag, s); let cost = best(&qs).unwrap() - qs[d].unwrap();
                    if e == 0 { let r = h1(s, d); let v = vt[&ag][i]; let o = vpi[&ag][i]; let f = &mut fu[gr]; f[0] += m; f[1] += m * r; f[2] += m * v; f[3] += m * o; f[4] += m * cost;
                        { let ds = argbest(&qs, &|_| true).unwrap(); let rmin = (0..4).filter(|&dd| g.mv(s, dd) != s).map(|dd| h1(s, dd)).fold(f64::MAX, f64::min);
                          let x = &mut xr[gr]; x[0] += m * h1(s, ds); x[1] += m * rmin; if pairs(s).0 == 1 { x[2] += m; x[3] += m * r; x[4] += m * h1(s, ds); x[5] += m * rmin; x[6] += m * v; } }
                        let (pa, pb) = pairs(s); let ml = g.maxe(s); let corn = g.cornered(s) as usize; let nd = { let mut v: Vec<u64> = (0..n).map(|c| G::get(s, c)).collect(); v.sort(); v.dedup(); n - v.len() };
                        let mg = n - (0..n).filter(|&c| G::get(g.mv(s, d), c) != 0).count(); let _ = ml;
                        let fv = [(0..4).filter(|&dd| g.mv(s, dd) != s).count(), pa, pb, chainlen(s), corn, nd, mg];
                        for (fi, &x) in fv.iter().enumerate() { let bb = &mut fb[fi * 2 + gr][x.min(15)]; bb[0] += m; bb[1] += m * r; bb[2] += m * v; bb[3] += m * o; bb[4] += m * r * r; }
                    } else { ot[gr][0] += m; ot[gr][1] += m * cost; let hh = hv[&ag][i]; let mut rest = 1.0;
                        for j in 0..4 { pre[gr][j][0] += m * hh[j]; pre[gr][j][1] += m * cost * hh[j]; rest -= hh[j]; } pre[gr][4][0] += m * rest; pre[gr][4][1] += m * cost * rest; }
                    let x = g.mv(s, d); let ne = emp(x);
                    for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
            for gr in 0..2 { let gl = if gr == 0 { "before the 256" } else { "after the 256" }; let tot: f64 = eh[gr].iter().sum();
                let f = fu[gr]; let fm = f[0].max(1e-12);
                println!("full {} P {:.4} | {}: visits {:.3}, share by empty cells 0..8: {}; deaths {:.4} = {:.3e} per full-board visit; on live full boards: one-move death risk {:.5}, V* {:.4}, own value {:.4}, decision cost {:.3} points per visit ({:.3} points in all); elsewhere {:.4} points per visit ({:.3} in all)",
                    name, 100.0 * p0, gl, tot, eh[gr].iter().take(n).map(|x| format!("{:.3}", x / tot)).collect::<Vec<_>>().join(" "), de[gr], de[gr] / (f[0] + de[gr]).max(1e-12),
                    f[1] / fm, f[2] / fm, f[3] / fm, 100.0 * f[4] / fm, 100.0 * f[4], 100.0 * ot[gr][1] / ot[gr][0].max(1e-12), 100.0 * ot[gr][1]);
                println!("full {} | {} | decision cost by moves to the next full board: on full boards visits {:.3}, cost {:.3} points ({:.4} per visit); {}", name, gl, f[0], 100.0 * f[4], 100.0 * f[4] / fm,
                    (0..5).map(|j| format!("{}: visits {:.3}, cost {:.3} points ({:.4} per visit)", if j < 4 { format!("{}", j + 1) } else { "5+ or never".to_string() }, pre[gr][j][0], 100.0 * pre[gr][j][1], 100.0 * pre[gr][j][1] / pre[gr][j][0].max(1e-12))).collect::<Vec<_>>().join("; "));
                { let x = xr[gr]; println!("full {} | {} | on its live full boards: death risk of its move {:.5}, of V*'s move {:.5}, of the safest move {:.5}; one-pair boards (mass {:.3}, {:.3} of full): its move {:.5}, V*'s move {:.5}, safest {:.5}, V* there {:.4}",
                    name, gl, f[1] / fm, x[0] / fm, x[1] / fm, x[2], x[2] / fm, x[3] / x[2].max(1e-12), x[4] / x[2].max(1e-12), x[5] / x[2].max(1e-12), x[6] / x[2].max(1e-12)); }
                for fi in 0..7 { let bins = &fb[fi * 2 + gr]; let (m0, r0): (f64, f64) = bins.iter().fold((0.0, 0.0), |a, b| (a.0 + b[0], a.1 + b[1])); let mr = r0 / m0.max(1e-12);
                    let tv: f64 = bins.iter().map(|b| b[4]).sum::<f64>() / m0.max(1e-12) - mr * mr; let bv: f64 = bins.iter().filter(|b| b[0] > 0.0).map(|b| b[0] * (b[1] / b[0] - mr).powi(2)).sum::<f64>() / m0.max(1e-12);
                    println!("full {} | {} | {}: share of the death-risk variance {:.3}; bins: {}", name, gl, fnames[fi], bv / tv.max(1e-18),
                        bins.iter().enumerate().filter(|b| b.1[0] > 1e-6 * m0).map(|(x, b)| format!("{}: {:.3} risk {:.4} V* {:.3} own {:.3}", x, b[0] / m0, b[1] / b[0], b[2] / b[0], b[3] / b[0])).collect::<Vec<_>>().join(" | ")); } }
        }
        return; }
    let lab = |k: u64| -> String { if k >= 100 { format!("stage {} (building the {})", 1u64 << (k - 100), 1u64 << (k - 99)) } else if k == 0 { "end".to_string() } else { format!("build {}", 1u64 << k) } };
    let mut keys: Vec<u64> = (1..t - 1).map(|m| 100 + m).collect(); keys.extend((0..=t - 2).rev()); let keys: Vec<u64> = { let mut k2 = keys.clone(); k2.sort_by_key(|&k| if k >= 100 { k - 100 } else { 1000 - k }); k2 };
    let p0: f64 = init.iter().map(|&(b, p)| p * vt[&g.age(b)][sp.idx(g.age(b), b)]).sum();
    println!("{}x{} to {}: optimal P {:.8}; evaluation empty + {} x monotone + {} x snake; arm {:?} segments {:?}", g.w, g.h, 1u64 << t, p0, lam, mu, arm, segs);
    let dump: usize = std::env::var("DUMP").map(|x| x.parse().unwrap()).unwrap_or(0);
    let dumpfit: usize = std::env::var("DUMPFIT").map(|x| x.parse().unwrap()).unwrap_or(0);
    let vpi: Option<Val> = if dumpfit > 0 { let vk = &vj[dumpfit - 1];
        let (v, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(vk, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } }); Some(v) } else { None };
    // leaf counts of the unpruned depth-j expectimax tree: N_0 = 1, N_j = sum over legal moves and spawns (2 and 4) of N_{j-1}
    let term = |s: u64| g.maxe(s) >= t || (0..4).all(|d| g.mv(s, d) == s);
    let cnt = |prev: &Val, ag: u64, s: u64| -> f64 { if term(s) { return 1.0; } let mut c = 0.0;
        for d in 0..4 { let x = g.mv(s, d); if x == s { continue; } for i in 0..n { if G::get(x, i) != 0 { continue; }
            c += prev[&(ag + 2)][sp.idx(ag + 2, g.sym(x | (1u64 << (4 * i))))] + prev[&(ag + 4)][sp.idx(ag + 4, g.sym(x | (2u64 << (4 * i))))]; } } c };
    let mut nk: HashMap<usize, Val> = HashMap::new();
    if dumpfit > 0 { let mut prev: Val = sp.ages.iter().map(|&ag| (ag, vec![1.0; sp.states[&ag].len()])).collect();
        for j in 1..=8 { let cur: Val = sp.ages.iter().map(|&ag| (ag, sp.states[&ag].par_iter().map(|&s| cnt(&prev, ag, s)).collect())).collect();
            if j == 2 || j == 4 || j == 8 { nk.insert(j, cur.clone()); } prev = cur; } eprintln!("leaf counts {:.1} s", t0.elapsed().as_secs_f64()); }
    // rollout cost R(s): leaves spent by the player's depth-8 searches over its remaining game from s
    let rc: Option<Val> = if dumpfit > 0 { let vk = &vj[dumpfit - 1]; let n8 = &nk[&8]; let mut val: Val = HashMap::new();
        for &ag in sp.ages.iter().rev() { let res: Vec<f64> = sp.states[&ag].par_iter().enumerate().map(|(i, &s)| { if term(s) { return 0.0; }
                let d = argbest(&sp.qs(vk, ag, s), &|_| true).unwrap(); n8[&ag][i] + sp.after(&val, ag, g.mv(s, d)) }).collect(); val.insert(ag, res); } Some(val) } else { None };
    // the depth-2 player's value and its rollout cost (leaves of its depth-2 searches over the rest of the game)
    let vpi2: Option<Val> = if dumpfit > 0 { let v1 = &vj[1];
        let (v, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(v1, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } }); Some(v) } else { None };
    let rc2: Option<Val> = if dumpfit > 0 { let v1 = &vj[1]; let n2 = &nk[&2]; let mut val: Val = HashMap::new();
        for &ag in sp.ages.iter().rev() { let res: Vec<f64> = sp.states[&ag].par_iter().enumerate().map(|(i, &s)| { if term(s) { return 0.0; }
                let d = argbest(&sp.qs(v1, ag, s), &|_| true).unwrap(); n2[&ag][i] + sp.after(&val, ag, g.mv(s, d)) }).collect(); val.insert(ag, res); } Some(val) } else { None };
    // whole games of the dumped player (env GAMES = count, SEED): each line is game, step, state, outcome, game cost, cost from the first state in SEGS
    // GPOL = list of players (opt = the V* policy, k = the depth-k heuristic player); default: the dumped player. Files games_P.tsv
    // (games.tsv for the default). Costs are written only when leaf counts exist (DUMPFIT).
    // the block-keeping test of the k rule: after move d the largest tile is in a corner with a second-largest tile next to it
    let keepmv = |s: u64, d: usize| -> bool { let x = g.mv(s, d); let lpos = (0..n).max_by_key(|&i| G::get(x, i)).unwrap(); let (r, c) = (lpos / g.w, lpos % g.w);
        if !((r == 0 || r == g.h - 1) && (c == 0 || c == g.w - 1)) { return false; }
        let v2 = (0..n).filter(|&i| i != lpos).map(|i| G::get(x, i)).max().unwrap(); if v2 == 0 { return true; }
        [(r as i64 - 1, c as i64), (r as i64 + 1, c as i64), (r as i64, c as i64 - 1), (r as i64, c as i64 + 1)].iter()
            .filter(|&&(a, b)| a >= 0 && b >= 0 && (a as usize) < g.h && (b as usize) < g.w).any(|&(a, b)| G::get(x, a as usize * g.w + b as usize) == v2) };
    if let Ok(ng) = std::env::var("GAMES") { let ng: u64 = ng.parse().unwrap(); let seed: u64 = std::env::var("SEED").map_or(1, |x| x.parse().unwrap());
      let pols: Vec<String> = std::env::var("GPOL").map(|x| x.split(',').map(|y| y.to_string()).collect()).unwrap_or_else(|_| vec![String::new()]);
      for pol in &pols {
        // kK@a|b: the depth-K player with the k rule on segments a, b
        let kpol: Option<(usize, Vec<u64>)> = if pol.starts_with('k') && pol.contains('@') { let (x, y) = pol[1..].split_once('@').unwrap(); Some((x.parse().unwrap(), y.split('|').map(|z| z.parse().unwrap()).collect())) } else { None };
        let vk: &Val = if kpol.is_some() || pol == "opt" { &vt } else if pol.is_empty() { &vj[dumpfit - 1] } else { &vj[pol.parse::<usize>().unwrap() - 1] };
        let zero: Val = HashMap::new(); let n8: &Val = nk.get(&8).unwrap_or(&zero); let hasc = !n8.is_empty();
        let mix = |mut z: u64| -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let ptot: f64 = init.iter().map(|x| x.1).sum();
        let out: Vec<String> = (0..ng).into_par_iter().map(|gi| { let mut st = mix(seed.wrapping_mul(1_000_003) ^ gi.wrapping_mul(0x2545F4914F6CDD1D)) | 1;
            let mut rnd = || -> f64 { st = mix(st); (st >> 11) as f64 / (1u64 << 53) as f64 };
            let mut u = rnd() * ptot; let mut b = init[0].0; for &(bb, p) in &init { if u < p { b = bb; break; } u -= p; }
            let mut s = b; let mut ag = g.age(s); let mut rows: Vec<u64> = vec![]; let (mut cost, mut cin) = (0.0, 0.0); let win;
            loop { if g.maxe(s) >= t { win = 1; break; }
                let i = sp.idx(ag, s);
                let pick = if let Some((kk, cls)) = &kpol { let q = sp.qs(&vj[kk - 1], ag, s); if cls.contains(&seg(s, ag)) { argbest(&q, &|d| keepmv(s, d)).or_else(|| argbest(&q, &|_| true)) } else { argbest(&q, &|_| true) } } else { argbest(&sp.qs(vk, ag, s), &|_| true) };
                let Some(d) = pick else { win = 0; break };
                let ci = if hasc { n8[&ag][i] } else { 0.0 }; cost += ci; if segs.contains(&seg(s, ag)) { rows.push(s); } if !rows.is_empty() { cin += ci; }
                let x = g.mv(s, d); let em: Vec<usize> = (0..n).filter(|&c| G::get(x, c) == 0).collect();
                let c = em[((rnd() * em.len() as f64) as usize).min(em.len() - 1)]; let (tv, da) = if rnd() < 0.9 { (1u64, 2u64) } else { (2, 4) };
                s = g.sym(x | (tv << (4 * c))); ag += da; }
            rows.iter().enumerate().map(|(j, &r)| format!("{}\t{}\t{:x}\t{}\t{}\t{}\n", gi, j, r, win, cost, cin)).collect::<String>() + &if rows.is_empty() { format!("{}\t-1\t0\t{}\t{}\t0\n", gi, win, cost) } else { String::new() } }).collect();
        let fname = if pol.is_empty() { "games.tsv".to_string() } else { format!("games_{}.tsv", pol.replace('|', "_").replace('@', "_")) };
        std::fs::write(format!("{}/{}", std::env::var("OUT").unwrap_or(".".into()), fname), out.concat()).unwrap(); eprintln!("games {} {:.1} s", pol, t0.elapsed().as_secs_f64()); } }
    if dumpfit > 0 { let mut bl = String::new(); let vk = &vj[dumpfit - 1];
        for &ag in &sp.ages { for (i, &s) in sp.states[&ag].iter().enumerate() { if g.maxe(s) < t && seg(s, ag) == 4 {
            bl.push_str(&format!("{:x}\t{}\t{}\n", s, vpi.as_ref().unwrap()[&ag][i], rc.as_ref().unwrap()[&ag][i])); } } }
        let _ = vk; std::fs::write(format!("{}/fit_bound.tsv", std::env::var("OUT").unwrap_or(".".into())), &bl).unwrap(); }
    // plan-switch measure (env MASTER): visit mass in SEGS of a policy, by forward pass; compared with the V* policy's
    let fwd = |vk: &Val| -> HashMap<(u64, usize), f64> { let mut out = HashMap::new(); let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
        for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
        for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
            let mvs: Vec<Option<usize>> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { argbest(&sp.qs(vk, ag, st[i]), &|_| true) } else { None }).collect();
            for (i, &m) in layer.iter().enumerate() { let Some(d) = mvs[i] else { continue }; let s = st[i];
                if segs.contains(&seg(s, ag)) { out.insert((ag, i), m); }
                let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                    mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
        out };
    // MIXP = k: exact value of a mixed depth-k player. On roots in ROOTSEGS (empty = all) it uses the modified chain (SHRINK, LEAFX and the other
    // modifiers on) and, with WORKROW = 1 or 2, a root filter (best move whose afterstate keeps the work-row order); elsewhere the plain chain.
    // Prints P and, per segment, visit mass, decision cost against V* (P = V*(start) - sum of costs), deaths, and the mass where the filter changed the move.
    if let Ok(mk) = std::env::var("MIXP") { let k: usize = mk.parse().unwrap();
        let rsegs: Vec<u64> = std::env::var("ROOTSEGS").map_or(vec![], |x| x.split(',').map(|y| y.parse().unwrap()).collect());
        let wtol: f64 = std::env::var("WORKTOL").map_or(-1.0, |x| x.parse().unwrap());
        let wr: u32 = std::env::var("WORKROW").map_or(0, |x| x.parse().unwrap());
        SHRINK_ON.store(false, std::sync::atomic::Ordering::Relaxed); let vb = chain(); SHRINK_ON.store(true, std::sync::atomic::Ordering::Relaxed);
        let (vkb, vkm) = (&vb[k - 1], &vj[k - 1]);
        // work-row order: the largest tile in a corner, and for some orientation each line farther from the corner line holds tiles at least one rank
        // below the nearer line (WORKROW 1: below its largest tile; 2: below its smallest tile)
        let wok = |x: u64| -> bool { let (w, h) = (g.w, g.h); let e = |r: usize, c: usize| G::get(x, r * w + c); let mx = g.maxe(x);
            for &(r0, c0) in &[(0usize, 0usize), (0, w - 1), (h - 1, 0), (h - 1, w - 1)] { if e(r0, c0) != mx { continue; }
                for orient in 0..2 { let nl = if orient == 0 { h } else { w };
                    let line = |dd: usize| -> Vec<u64> { if orient == 0 { let r = if r0 == 0 { dd } else { h - 1 - dd }; (0..w).map(|c| e(r, c)).collect() } else { let c = if c0 == 0 { dd } else { w - 1 - dd }; (0..h).map(|r| e(r, c)).collect() } };
                    let mut ok = true;
                    for dd in 0..nl - 1 { let a = line(dd); let b = line(dd + 1); let bm = *b.iter().max().unwrap(); if bm == 0 { continue; }
                        let lim = if wr == 1 { *a.iter().max().unwrap() } else { a.iter().copied().filter(|&v| v > 0).min().unwrap_or(0) };
                        if lim == 0 || bm + 1 > lim { ok = false; break; } }
                    if ok { return true; } } }
            false };
        let choose = |s: u64, ag: u64| -> (Option<usize>, bool) { let on = rsegs.is_empty() || rsegs.contains(&seg(s, ag)); let q = sp.qs(if on { vkm } else { vkb }, ag, s);
            let d0 = argbest(&q, &|_| true);
            if on && wr > 0 { if let Some(d) = argbest(&q, &|d| q[d].is_some() && wok(g.mv(s, d))) { if wtol < 0.0 || q[d].unwrap() >= q[d0.unwrap()].unwrap() - 2000.0 * wtol { return (Some(d), Some(d) != d0); } } } (d0, false) };
        let selfm = std::env::var("MIXSELF").is_ok() && vj.len() >= k + 2;
        let vpi: Option<Val> = if selfm { let (v, _) = sp.pass(t, true, &|s, ag, val| match choose(s, ag).0 { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) }); Some(v) } else { None };
        let ginv = |x: f64| -> f64 { let p = ((x / 1000.0 + 1.0) / 2.0).clamp(0.0, 1.0); if leafx == 0.0 { p } else { (1.0 + p * (leafx.exp() - 1.0)).ln() / leafx } };
        let pru = |x: f64| -> f64 { (x / 1000.0 + 1.0) / 2.0 };
        // per segment: w, du, du2, u, u2, dv, dv2, v, v2, bias (v - vpi), bias2
        let mut sacc: HashMap<u64, [f64; 16]> = HashMap::new();
        let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
        for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
        let mut acc: HashMap<u64, [f64; 4]> = HashMap::new(); let mut win = 0.0;
        for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
            let mvs: Vec<(Option<usize>, bool)> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { choose(st[i], ag) } else { (None, false) }).collect();
            for (i, &m) in layer.iter().enumerate() { if m <= 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { win += m; continue; }
                let e = acc.entry(seg(s, ag)).or_insert([0.0; 4]); e[0] += m;
                if selfm && (rsegs.is_empty() || rsegs.contains(&seg(s, ag))) && mvs[i].0.is_some() { let (x8, x10) = (vj[k - 1][&ag][i], vj[k + 1][&ag][i]);
                    let (u8_, u10) = (pru(x8), pru(x10)); let (v8, v10) = (ginv(x8), ginv(x10)); let bi = v8 - vpi.as_ref().unwrap()[&ag][i];
                    let z = sacc.entry(seg(s, ag)).or_insert([0.0; 16]); let du = u8_ - u10; let dv = v8 - v10;
                    for (j, x) in [m, m * du, m * du * du, m * u8_, m * u8_ * u8_, m * dv, m * dv * dv, m * v8, m * v8 * v8, m * bi, m * bi * bi].iter().enumerate() { z[j] += x; }
                    let live = g.maxe(s) < t && !(0..4).all(|d| g.mv(s, d) == s);
                    if fit.is_some() && live && (fitsegs.is_empty() || fitsegs.contains(&seg(s, ag))) { let f = fitv(s); let e1 = f - vt[&ag][i]; let e2 = f - vpi.as_ref().unwrap()[&ag][i];
                        z[11] += m; z[12] += m * e1; z[13] += m * e1 * e1; z[14] += m * e2; z[15] += m * e2 * e2; } }
                let (Some(d), ch) = mvs[i] else { e[2] += m; continue }; if ch { e[3] += m; }
                let qv = sp.qs(&vt, ag, s); e[1] += m * (best(&qv).unwrap() - qv[d].unwrap());
                let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                    mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
        let dc: f64 = acc.values().map(|e| e[1]).sum(); let dd: f64 = acc.values().map(|e| e[2]).sum();
        println!("mixp {k}: P {:.4}% (1 - deaths {:.4}%), decision cost {:.4} pts, V* start {:.4}%", 100.0 * win, 100.0 * (1.0 - dd), 100.0 * dc, 100.0 * p0);
        if selfm { let mut tz = [0.0f64; 16]; for z in sacc.values() { for j in 0..16 { tz[j] += z[j]; } }
            let st = |z: &[f64; 16]| -> String { let w = z[0]; let wf = z[11].max(1e-300);
                let fe = format!("; fit leaf at the root: against V* bias {:+.5} sd {:.5}, against own outcome bias {:+.5} sd {:.5}", z[12] / wf, (z[13] / wf - (z[12] / wf).powi(2)).max(0.0).sqrt(), z[14] / wf, (z[15] / wf - (z[14] / wf).powi(2)).max(0.0).sqrt()); let sdu = (z[4] / w - (z[3] / w).powi(2)).max(0.0).sqrt(); let sdv = (z[8] / w - (z[7] / w).powi(2)).max(0.0).sqrt();
                format!("mass {:.3}, transformed: rms {:.5} sd {:.5} ratio {:.4}; mapped back: mean {:+.5} rms {:.5} sd {:.5} ratio {:.4}; against own outcome: bias {:+.5} rms {:.5}",
                    w, (z[2] / w).sqrt(), sdu, (z[2] / w).sqrt() / sdu, z[5] / w, (z[6] / w).sqrt(), sdv, (z[6] / w).sqrt() / sdv, z[9] / w, (z[10] / w).sqrt()) + &fe };
            println!("mixself {k}+2 all gated roots: {}", st(&tz));
            let mut sk: Vec<_> = sacc.keys().copied().collect(); sk.sort_by(|a, b| (b >= &100, *b).cmp(&(a >= &100, *a)));
            for kk in sk { if sacc[&kk][0] > 0.5 { println!("mixself {k}+2 {:<28} {}", lab(kk), st(&sacc[&kk])); } } }
        let mut sk: Vec<_> = acc.keys().copied().collect(); sk.sort_by(|a, b| (b >= &100, *b).cmp(&(a >= &100, *a)));
        for kk in sk { let e = acc[&kk]; if e[1] < 1e-6 && e[2] < 1e-6 { continue; } println!("mixp {k} {:<28} visits {:.3}, decision cost {:.4} pts, deaths {:.4} pts, filter changed {:.4}", lab(kk), e[0], 100.0 * e[1], 100.0 * e[2], e[3]); }
        return; }
    // SHRCMP = k: the shrink player (current settings) against the same leaves without shrink, at depth k. Exact identity over the shrink player's visits:
    // P_new - P_base = sum mu_new(s) [Q^base(s, new move) - Q^base(s, base move)], split by the legal-move count of the decision board, with the V* advantage of the changed moves
    if let Ok(kc) = std::env::var("SHRCMP") { let k: usize = kc.parse().unwrap();
        SHRINK_ON.store(false, std::sync::atomic::Ordering::Relaxed); let vb = chain(); SHRINK_ON.store(true, std::sync::atomic::Ordering::Relaxed);
        let (vkb, vkn) = (&vb[k - 1], &vj[k - 1]);
        let pol = |vk: &Val| -> Val { let (v, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(vk, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } }); v };
        let vpb = pol(vkb); let vpn = pol(vkn);
        let pp = |v: &Val| -> f64 { init.iter().map(|&(b, p)| p * v[&g.age(b)][sp.idx(g.age(b), b)]).sum::<f64>() / init.iter().map(|x| x.1).sum::<f64>() };
        let mun = fwd(vkn); let mut acc: HashMap<usize, [f64; 6]> = HashMap::new(); let mut sacc: HashMap<(u64, usize), [f64; 3]> = HashMap::new();
        for (&(ag, i), &m) in &mun { let s = sp.states[&ag][i]; if g.maxe(s) >= t { continue; }
            let qn = sp.qs(vkn, ag, s); let qb = sp.qs(vkb, ag, s); let (dn, db) = match (argbest(&qn, &|_| true), argbest(&qb, &|_| true)) { (Some(a), Some(b)) => (a, b), _ => continue };
            let n = qn.iter().flatten().count(); let a = acc.entry(n).or_insert([0.0; 6]); a[0] += m;
            if dn != db { let api = sp.after(&vpb, ag, g.mv(s, dn)) - sp.after(&vpb, ag, g.mv(s, db)); let qv = sp.qs(&vt, ag, s); let ast = qv[dn].unwrap() - qv[db].unwrap();
                a[1] += m; a[2] += m * api; a[3] += m * ast; if api > 0.0 { a[4] += m * api; } else { a[5] += m * api; }
                let e = sacc.entry((seg(s, ag), n)).or_insert([0.0; 3]); e[0] += m * api; e[1] += m * ast; e[2] += m; } }
        let tot: f64 = acc.values().map(|a| a[0]).sum(); let idsum: f64 = acc.values().map(|a| a[2]).sum();
        println!("shrcmp {k}: P base {:.4}%, P shrink {:.4}%, change {:+.4} pts, identity sum {:+.4} pts", 100.0 * pp(&vpb), 100.0 * pp(&vpn), 100.0 * (pp(&vpn) - pp(&vpb)), 100.0 * idsum);
        let mut ns: Vec<_> = acc.keys().copied().collect(); ns.sort();
        for n in ns { let a = acc[&n]; println!("shrcmp {k} moves {n}: visit share {:.3}, changed decisions {:.4} of visits, identity {:+.4} pts (gains {:+.4}, losses {:+.4}), V* advantage of the changes {:+.4} pts", a[0] / tot, a[1] / a[0], 100.0 * a[2], 100.0 * a[4], 100.0 * a[5], 100.0 * a[3]); }
        let mut sk: Vec<_> = sacc.keys().copied().collect(); sk.sort_by(|a, b| (b.0 >= 100, b.0, a.1).cmp(&(a.0 >= 100, a.0, b.1)));
        for key in sk { let e = sacc[&key]; println!("shrcmp {k} segment {} moves {}: changed mass {:.4}, identity {:+.4} pts, V* advantage {:+.4} pts", key.0, key.1, e[2], 100.0 * e[0], 100.0 * e[1]); }
        return; }
    // arrival statistics of a policy (env MSTAT): mass at boards of stage 2^(t-2) where a move makes the 2^(t-1) tile, the
    // share where the policy makes it at once, and the mean tile sum at the arrival
    let mstat = |vk: &Val, lv: u64| -> (f64, f64, f64, f64) { let (mut av, mut tk, mut am, mut asum) = (0.0, 0.0, 0.0, 0.0); let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
        for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
        for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
            let mvs: Vec<Option<usize>> = layer.par_iter().enumerate().map(|(i, &m)| if m > 0.0 && g.maxe(st[i]) < t { argbest(&sp.qs(vk, ag, st[i]), &|_| true) } else { None }).collect();
            for (i, &m) in layer.iter().enumerate() { let Some(d) = mvs[i] else { continue }; let s = st[i];
                if g.maxe(s) == lv - 1 { if (0..4).any(|dd| { let x = g.mv(s, dd); x != s && g.maxe(x) == lv }) { av += m; if g.maxe(g.mv(s, d)) == lv { tk += m; } } }
                let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                if g.maxe(s) == lv - 1 && g.maxe(x) == lv { am += m; asum += m * (ag as f64 + 2.2); }
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da; let j = sp.idx(a2, s2);
                    mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
        (av, tk, am, asum / am.max(1e-300)) };
    if std::env::var("MSTAT").is_ok() { for lv in [t - 1, t] { let (av, tk, am, ms) = mstat(&vt, lv);
        println!("arrival of 2^{lv} V* player: merge available at mass {:.4}, taken at once {:.4}; arrival mass {:.4}, mean tile sum at arrival {:.1}", av, tk / av, am, ms); } }
    // boundary TD statistics (env GSTAT = games): games of the depth-8 player with this evaluation; mean change of the leaf
    // value (win-probability units) across the arrival of the 2^(t-1) tile and inside the stages before and after it
    if let Ok(ng) = std::env::var("GSTAT") { let ng: u64 = ng.parse().unwrap(); let vk = &vj[7];
        let mix = |mut z: u64| -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let ptot: f64 = init.iter().map(|x| x.1).sum();
        let pv = |s: u64, ag: u64| -> Option<f64> { if g.maxe(s) >= t { return Some(1.0); } if !segs.contains(&seg(s, ag)) { return None; } Some((leaf(s, ag) / 1000.0 + 1.0) / 2.0) };
        let r: Vec<[f64; 6]> = (0..ng).into_par_iter().map(|gi| { let mut st = mix(777 ^ gi.wrapping_mul(0x2545F4914F6CDD1D)) | 1;
            let mut rnd = || -> f64 { st = mix(st); (st >> 11) as f64 / (1u64 << 53) as f64 };
            let mut u = rnd() * ptot; let mut b = init[0].0; for &(bb, p) in &init { if u < p { b = bb; break; } u -= p; }
            let mut s = b; let mut ag = g.age(s); let mut acc = [0.0f64; 6];
            loop { if g.maxe(s) >= t { break; } let Some(d) = argbest(&sp.qs(vk, ag, s), &|_| true) else { break };
                let x = g.mv(s, d); let em: Vec<usize> = (0..n).filter(|&c| G::get(x, c) == 0).collect();
                let c = em[((rnd() * em.len() as f64) as usize).min(em.len() - 1)]; let (tv, da) = if rnd() < 0.9 { (1u64, 2u64) } else { (2, 4) };
                let s2 = g.sym(x | (tv << (4 * c))); let a2 = ag + da;
                if let (Some(v1), Some(v2)) = (pv(s, ag), pv(s2, a2)) { let k = if g.maxe(s) == t - 2 && g.maxe(s2) == t - 1 { 0 } else if g.maxe(s) == t - 2 { 1 } else { 2 }; acc[2 * k] += v2 - v1; acc[2 * k + 1] += 1.0; }
                s = s2; ag = a2; }
            acc }).collect();
        let mut tot = [0.0f64; 6]; for a in &r { for i in 0..6 { tot[i] += a[i]; } }
        let (mb, mi1, mi2) = (tot[0] / tot[1], tot[2] / tot[3], tot[4] / tot[5]);
        println!("boundary: mean TD change across the arrival {:+.4} ({} steps), inside the stage before {:+.4}, inside the stage after {:+.4}; estimated jump {:+.4}", mb, tot[1], mi1, mi2, mb - (mi1 + mi2) / 2.0); }
    // conditional changes (env COND = k): base = the depth-k player. For each class c (segment codes, "corner", "loose"),
    // opt: the V*-optimal move on c, imp: the move best under Q^pi on c. Prints P, the change, the exact identity
    // sum over the new player's visits of mu'(s) A^pi(s, move), and the change split by segment.
    // DUMPQ = ka,kb with DQSEGS = segment codes: per board in those segments (visited by the depth-ka or depth-kb player),
    // the masses under both players and per move: Q*, Q at ka and kb with the current leaves, the same with noise off, and
    // the mean number of legal moves after the spawn. Writes dumpq.tsv.
    if let Ok(dq) = std::env::var("DUMPQ") { let kk: Vec<usize> = dq.split(',').map(|x| x.parse().unwrap()).collect();
        let dsegs: Vec<u64> = std::env::var("DQSEGS").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
        let vjx_store: Vec<Val>; let vjx: &Vec<Val> = if noise > 0.0 { NOISE_ON.store(false, std::sync::atomic::Ordering::Relaxed); vjx_store = chain(); NOISE_ON.store(true, std::sync::atomic::Ordering::Relaxed); &vjx_store } else { &vj };
        let ma = fwd(&vj[kk[0] - 1]); let mb = fwd(&vj[kk[1] - 1]); let mo = fwd(&vt);
        let mut keys: Vec<(u64, usize)> = ma.keys().chain(mb.keys()).chain(mo.keys()).copied().collect(); keys.sort(); keys.dedup();
        let mut out = String::new();
        for (ag, i) in keys { let s = sp.states[&ag][i]; let sg = seg(s, ag); if !dsegs.contains(&sg) { continue; }
            out += &format!("{:x}\t{}\t{}\t{:.6e}\t{:.6e}", s, sg, ag, ma.get(&(ag, i)).copied().unwrap_or(0.0), mb.get(&(ag, i)).copied().unwrap_or(0.0)); out += &format!("\t{:.6e}", mo.get(&(ag, i)).copied().unwrap_or(0.0));
            let qv = [sp.qs(&vt, ag, s), sp.qs(&vj[kk[0] - 1], ag, s), sp.qs(&vj[kk[1] - 1], ag, s), sp.qs(&vjx[kk[0] - 1], ag, s), sp.qs(&vjx[kk[1] - 1], ag, s)];
            for d in 0..4 { let x = g.mv(s, d); if x == s { out += "\tNA\tNA\tNA\tNA\tNA\tNA"; continue; }
                let ne = (0..n).filter(|&c| G::get(x, c) == 0).count(); let mut mob = 0.0;
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt) in [(1u64, 0.9), (2u64, 0.1)] { let y = x | (tv << (4 * c)); mob += pt / ne as f64 * (0..4).filter(|&e| g.mv(y, e) != y).count() as f64; } }
                for q in &qv { out += &format!("\t{:.6}", q[d].unwrap()); } out += &format!("\t{:.4}", mob); }
            out += "\n"; }
        std::fs::write("dumpq.tsv", out).unwrap(); eprintln!("dumpq written"); return; }
    if let Ok(ck) = std::env::var("COND") { let ck: usize = ck.parse().unwrap(); let vk = &vj[ck - 1];
        let (vb, _) = sp.pass(t, true, &|s, ag, val| { match argbest(&sp.qs(vk, ag, s), &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } });
        let classes: Vec<String> = std::env::var("CLASSES").map(|x| x.split(',').map(|y| y.to_string()).collect()).unwrap_or_default();
        // a class is parts joined by '+', all of which must hold: corner, loose, all, lmN (N legal moves), or a segment code
        let inc = |c: &str, s: u64, ag: u64| -> bool { c.split('|').any(|alt| alt.split('+').all(|p| match p { "corner" => g.cornered(s), "loose" => !g.cornered(s), "all" => true,
            _ if p.starts_with("lm") => (0..4).filter(|&d| g.mv(s, d) != s).count() == p[2..].parse::<usize>().unwrap(), _ => seg(s, ag) == p.parse::<u64>().unwrap() })) };
        // CKINDS: opt, imp, or dK (the depth-K player's move on the class)
        let kinds: Vec<String> = std::env::var("CKINDS").map(|x| x.split(',').map(|y| y.to_string()).collect()).unwrap_or(vec!["opt".to_string(), "imp".to_string()]);
        let p0: f64 = init.iter().map(|&(b, p)| p * vb[&g.age(b)][sp.idx(g.age(b), b)]).sum();
        println!("cond base depth {ck}: P {:.6}%", 100.0 * p0);
        for c in &classes { for kind in kinds.iter().map(|x| x.as_str()) {
            let pol = |ag: u64, s: u64| -> Option<usize> { if inc(c, s, ag) { if kind == "opt" { argbest(&sp.qs(&vt, ag, s), &|_| true) } else if kind == "imp" { argbest(&sp.qs(&vb, ag, s), &|_| true) } else if kind.starts_with('k') { let kk: usize = kind[1..].parse().unwrap(); let q = sp.qs(&vj[kk - 1], ag, s);
                // kK: the depth-K move among the moves after which the largest tile sits in a corner and a tile of the
                // second-largest value sits next to it along an edge; any move when none does
                let keep = |d: usize| -> bool { let x = g.mv(s, d); let lpos = (0..n).max_by_key(|&i| G::get(x, i)).unwrap(); let (r, c) = (lpos / g.w, lpos % g.w);
                    if !((r == 0 || r == g.h - 1) && (c == 0 || c == g.w - 1)) { return false; }
                    let v2 = (0..n).filter(|&i| i != lpos).map(|i| G::get(x, i)).max().unwrap(); if v2 == 0 { return true; }
                    let nb: Vec<usize> = [(r as i64 - 1, c as i64), (r as i64 + 1, c as i64), (r as i64, c as i64 - 1), (r as i64, c as i64 + 1)].iter()
                        .filter(|&&(a, b)| a >= 0 && b >= 0 && (a as usize) < g.h && (b as usize) < g.w).map(|&(a, b)| a as usize * g.w + b as usize).collect();
                    nb.iter().any(|&i| G::get(x, i) == v2) };
                argbest(&q, &|d| keep(d)).or_else(|| argbest(&q, &|_| true))
            } else if kind.starts_with('r') { let kk: usize = kind[1..].parse().unwrap(); let q = sp.qs(&vj[kk - 1], ag, s);
                // rK: the depth-K move among the moves that push toward the corner of the largest tile, when it sits in a corner
                let lpos = (0..n).max_by_key(|&i| G::get(s, i)).unwrap(); let (r, c) = (lpos / g.w, lpos % g.w);
                if (r == 0 || r == g.h - 1) && (c == 0 || c == g.w - 1) { let into = |d: usize| -> bool { match d { 0 => c == 0, 1 => c == g.w - 1, 2 => r == 0, _ => r == g.h - 1 } };
                    argbest(&q, &|d| into(d)).or_else(|| argbest(&q, &|_| true)) } else { argbest(&q, &|_| true) }
            } else { let kk: usize = kind[1..].parse().unwrap(); argbest(&sp.qs(&vj[kk - 1], ag, s), &|_| true) } } else { argbest(&sp.qs(vk, ag, s), &|_| true) } };
            let mut mass: HashMap<u64, Vec<f64>> = HashMap::new(); let mut win = 0.0; let mut adv: HashMap<u64, f64> = HashMap::new(); let mut cmass = 0.0;
            for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
            for &ag in sp.ages.iter() { let Some(layer) = mass.remove(&ag) else { continue }; let st = &sp.states[&ag];
                let mvs: Vec<(Option<usize>, f64)> = layer.par_iter().enumerate().map(|(i, &m)| { let s = st[i]; if m == 0.0 || g.maxe(s) >= t { return (None, 0.0); }
                    let d = pol(ag, s); let a = d.map_or(0.0, |d| sp.after(&vb, ag, g.mv(s, d)) - vb[&ag][i]); (d, a) }).collect();
                for (i, &m) in layer.iter().enumerate() { if m == 0.0 { continue; } let s = st[i]; if g.maxe(s) >= t { win += m; continue; }
                    let (Some(d), a) = mvs[i] else { continue }; *adv.entry(seg(s, ag)).or_default() += m * a; if inc(c, s, ag) { cmass += m; }
                    let x = g.mv(s, d); let ne = (0..n).filter(|&q| G::get(x, q) == 0).count();
                    for q in 0..n { if G::get(x, q) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                        let s2 = g.sym(x | (tv << (4 * q))); let a2 = ag + da; let j = sp.idx(a2, s2);
                        mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += m * pt / ne as f64; } } } }
            let tot: f64 = adv.values().sum(); let mut ks: Vec<_> = adv.iter().filter(|(_, &v)| v.abs() > 1e-6).collect(); ks.sort_by_key(|(k, _)| **k);
            let br: Vec<String> = ks.iter().map(|(k, v)| format!("{}:{:+.4}", k, 100.0 * **v)).collect();
            println!("cond {c} {kind}: P {:.6}%, change {:+.4} pts, identity {:+.4} pts, visits in the class {:.3}; by segment {}", 100.0 * win, 100.0 * (win - p0), 100.0 * tot, cmass, br.join(" ")); } }
        return; }
    let qm: Option<HashMap<(u64, usize), f64>> = if std::env::var("MASTER").is_ok() { Some(fwd(&vt)) } else { None };
    let mut fl = String::new();
    for &k in &ks {
        if let Some(qm) = &qm { let pm = fwd(&vj[k - 1]); let (tp, tq): (f64, f64) = (pm.values().sum(), qm.values().sum());
            let ov: f64 = pm.iter().map(|(key, &a)| (a / tp).min(qm.get(key).map_or(0.0, |&b| b / tq))).sum();
            let sup: f64 = pm.iter().filter(|(key, _)| qm.contains_key(key)).map(|(_, &a)| a / tp).sum();
            if std::env::var("MSTAT").is_ok() { for lv in [t - 1, t] { let (av, tk, am, ms) = mstat(&vj[k - 1], lv);
                println!("arrival of 2^{lv} {k}: merge available at mass {:.4}, taken at once {:.4}; arrival mass {:.4}, mean tile sum at arrival {:.1}", av, tk / av, am, ms); } }
            println!("plan {k}: overlap with the V* player's visits in SEGS {:.4}, share on its support {:.4}; visit mass in SEGS {:.3} (V* player {:.3}); states {} ({})", ov, sup, tp, tq, pm.len(), qm.len()); }
        // GAPSTAT: over the visits of the depth-k player, per legal-move count: visit share, mean V*, mean penalty (best - mean of the depth-k move values, win-probability units), and the correlation of penalty with V* and with the V* gap (best - mean of V* move values)
        if let (Ok(_), Some(_)) = (std::env::var("GAPSTAT"), &qm) { let pm = fwd(&vj[k - 1]);
            let pr = |x: f64| -> f64 { if lam < 0.0 { x } else { (x / 1000.0 + 1.0) / 2.0 } };
            let mut acc: HashMap<usize, [f64; 9]> = HashMap::new(); let mut rgacc: HashMap<usize, [f64; 2]> = HashMap::new(); let mut fl: HashMap<usize, [f64; 4]> = HashMap::new();
            let vk2 = &vj[k - 1]; let (vpk, _) = sp.pass(t, true, &|s, ag, val| { let q = sp.qs(vk2, ag, s); match argbest(&q, &|_| true) { None => (0.0, 255), Some(d) => (sp.after(val, ag, g.mv(s, d)), d as u8) } });
            for (&(ag, i), &m) in &pm { let s = sp.states[&ag][i]; if g.maxe(s) >= t { continue; } let q = sp.qs(&vj[k - 1], ag, s); let lv: Vec<f64> = q.iter().flatten().map(|&x| pr(x)).collect(); let n = lv.len(); if n == 0 { continue; }
                let pen = lv.iter().cloned().fold(f64::MIN, f64::max) - lv.iter().sum::<f64>() / n as f64;
                let qt = sp.qs(&vt, ag, s); let lt: Vec<f64> = qt.iter().flatten().copied().collect(); let tg = lt.iter().cloned().fold(f64::MIN, f64::max) - lt.iter().sum::<f64>() / n as f64;
                let dch = (0..4).filter(|&d| q[d].is_some()).max_by(|&x, &y| q[x].unwrap().partial_cmp(&q[y].unwrap()).unwrap()).unwrap(); let rg = lt.iter().cloned().fold(f64::MIN, f64::max) - qt[dch].unwrap();
                let rr = rgacc.entry(n).or_insert([0.0; 2]); rr[0] += m * rg; rr[1] += m * if rg > 1e-9 { 1.0 } else { 0.0 };
                let fu = vt[&ag][i] - vpk[&ag][i]; let ff = fl.entry(n).or_insert([0.0; 4]); ff[0] += m * fu; ff[1] += m * fu * fu; ff[2] += m * fu * pen; ff[3] += m;
                let v = vt[&ag][i]; let a = acc.entry(n).or_insert([0.0; 9]);
                a[0] += m; a[1] += m * v; a[2] += m * pen; a[3] += m * pen * pen; a[4] += m * v * v; a[5] += m * pen * v; a[6] += m * tg; a[7] += m * tg * tg; a[8] += m * pen * tg; }
            let tot: f64 = acc.values().map(|a| a[0]).sum(); let mut ns: Vec<_> = acc.keys().copied().collect(); ns.sort();
            for n in ns { let a = acc[&n]; let w = a[0]; let (mv, mp, mt) = (a[1] / w, a[2] / w, a[6] / w); let vv = a[4] / w - mv * mv; let vp = a[3] / w - mp * mp; let vtg = a[7] / w - mt * mt;
                println!("gapstat {k} moves {n}: share {:.3}, mean V* {:.4}, mean penalty {:.4}, corr(penalty, V*) {:+.3}, mean V* gap {:.4}, corr(penalty, V* gap) {:+.3}; mean regret of the chosen move {:.5}, error rate {:.4}, regret / penalty {:.4}", w / tot, mv, mp, (a[5] / w - mp * mv) / (vp * vv).sqrt(), mt, (a[8] / w - mp * mt) / (vp * vtg).sqrt(), rgacc[&n][0] / w, rgacc[&n][1] / w, rgacc[&n][0] / w / mp);
                let f = fl[&n]; let mf = f[0] / f[3]; let vf = f[1] / f[3] - mf * mf; println!("gapstat {k} moves {n}: mean future loss V* - V^pi {:.4}, corr(penalty, future loss) {:+.3}, future loss / penalty {:.3}", mf, (f[2] / f[3] - mf * mp) / (vf * vp).sqrt(), mf / mp); } }
        // SELFC = d: over the visits of the depth-k player, the mean and rms of V_k - V_(k+d) (self-consistency, needs no exact values) and of V_k - V* (true error), in win-probability units
        if let (Ok(dd), Some(_)) = (std::env::var("SELFC"), &qm) { let d: usize = dd.parse().unwrap(); if k - 1 + d < vj.len() { let pm = fwd(&vj[k - 1]);
            let pr = |x: f64| -> f64 { if lam < 0.0 { x } else { (x / 1000.0 + 1.0) / 2.0 } };
            let (mut s1, mut s2, mut s3, mut s4, mut w) = (0.0, 0.0, 0.0, 0.0, 0.0);
            let mut bs: HashMap<u64, [f64; 3]> = HashMap::new();
            for (&(ag, i), &m) in &pm { let a = pr(vj[k - 1][&ag][i]); let b = pr(vj[k - 1 + d][&ag][i]); let c = vt[&ag][i]; s1 += m * (a - b); s2 += m * (a - b) * (a - b); s3 += m * (a - c); s4 += m * (a - c) * (a - c); w += m;
                let e = bs.entry(seg(sp.states[&ag][i], ag)).or_insert([0.0; 3]); e[0] += m; e[1] += m * (a - b); e[2] += m * (a - b) * (a - b); }
            let within: f64 = bs.values().map(|e| e[2] - e[1] * e[1] / e[0]).sum::<f64>() / w;
            let mut sk: Vec<_> = bs.keys().copied().collect(); sk.sort(); let parts: Vec<String> = sk.iter().filter(|x| bs[x][0] / w > 0.01).map(|x| { let e = bs[x]; format!("{}:{:.3}/{:+.5}/{:.5}", x, e[0] / w, e[1] / e[0], (e[2] / e[0] - (e[1] / e[0]).powi(2)).max(0.0).sqrt()) }).collect();
            println!("selfc {k}+{d} bands: rms within segments {:.5}, sd overall {:.5}; segment:share/mean/sd {}", within.max(0.0).sqrt(), (s2 / w - (s1 / w).powi(2)).max(0.0).sqrt(), parts.join(" "));
            println!("selfc {k}+{d}: mean V_k - V_k+d {:+.5}, rms {:.5}; mean V_k - V* {:+.5}, rms {:.5}", s1 / w, (s2 / w).sqrt(), s3 / w, (s4 / w).sqrt()); } }
        let vk = &vj[k - 1]; let mut dl = String::new();
        let mut mass: HashMap<u64, Vec<f64>> = HashMap::new();
        for &(b, pr) in &init { let ag = g.age(b); let i = sp.idx(ag, b); mass.entry(ag).or_insert_with(|| vec![0.0; sp.states[&ag].len()])[i] += pr; }
        let (mut death, mut entry, mut adv): (HashMap<u64, f64>, HashMap<u64, f64>, HashMap<u64, f64>) = (HashMap::new(), HashMap::new(), HashMap::new());
        let (mut win, mut nvis) = (0f64, 0usize);
        for &ag in sp.ages.iter() {
            let Some(layer) = mass.remove(&ag) else { continue };
            let st = &sp.states[&ag];
            let rows: Vec<(usize, f64, u64, Option<usize>, f64)> = layer.par_iter().enumerate().filter(|(_, &m)| m > 0.0).map(|(i, &m)| { let s = st[i];
                if g.maxe(s) >= t { return (i, m, s, None, -1.0); }
                let q = sp.qs(vk, ag, s); let d = argbest(&q, &|_| true);
                let gap = match d { None => 0.0, Some(d) => { let qs = sp.qs(&vt, ag, s); best(&qs).unwrap() - qs[d].unwrap() } };
                (i, m, s, d, gap) }).collect();
            if dump == k { for &(_, m, s, d, gap) in &rows { if let Some(d) = d { let sg = seg(s, ag); if segs.contains(&sg) && gap > 1e-12 {
                let qs = sp.qs(&vt, ag, s); let dopt = argbest(&qs, &|_| true).unwrap(); dl.push_str(&format!("{}\t{}\t{}\t{:x}\t{}\t{}\t{}\n", m * gap, m, gap, s, dopt, d, sg)); } } } }
            if dumpfit == k { for &(_, m, s, _, _) in &rows { if g.maxe(s) < t && segs.contains(&seg(s, ag)) { let i = sp.idx(ag, s);
                let d = argbest(&sp.qs(vk, ag, s), &|_| true).map_or(255, |d| d);
                let h = |j: usize| if j <= vj.len() { best(&sp.qs(&vj[j - 1], ag, s)).unwrap_or(f64::NAN) } else { f64::NAN };
                fl.push_str(&format!("{:x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", s, ag, vt[&ag][i], vpi.as_ref().unwrap()[&ag][i], m, d,
                    h(2), h(4), h(8), nk[&2][&ag][i], nk[&4][&ag][i], nk[&8][&ag][i], rc.as_ref().unwrap()[&ag][i]));
                fl.push_str(&format!("\t{}\t{}\n", vpi2.as_ref().unwrap()[&ag][i], rc2.as_ref().unwrap()[&ag][i])); } } }
            for (_, m, s, d, gap) in rows { nvis += 1;
                if g.maxe(s) >= t { win += m; continue; }
                let sg = seg(s, ag);
                let Some(d) = d else { *death.entry(sg).or_default() += m; continue };
                *adv.entry(sg).or_default() += m * gap;
                let x = g.mv(s, d); let ne = (0..n).filter(|&c| G::get(x, c) == 0).count();
                for c in 0..n { if G::get(x, c) != 0 { continue; } for (tv, pt, da) in [(1u64, 0.9, 2u64), (2, 0.1, 4)] {
                    let s2 = g.sym(x | (tv << (4 * c))); let w = m * pt / ne as f64; let a2 = ag + da;
                    if g.maxe(s2) == t - 1 { let b = seg(s2, a2); if b != sg { *entry.entry(b).or_default() += w; } }
                    let j = sp.idx(a2, s2); mass.entry(a2).or_insert_with(|| vec![0.0; sp.states[&a2].len()])[j] += w; } }
            }
        }
        if dump == k { std::fs::write(format!("{}/depth_dump_k{}.tsv", std::env::var("OUT").unwrap_or(".".into()), k), &dl).unwrap(); }
        let tot: f64 = death.values().sum(); let at: f64 = adv.values().sum();
        println!("depth {k}: P = {:.6}% (win mass {:.6}), loss {:.4} points, identity sum {:.4} points, {} states visited", 100.0 * (1.0 - tot), win, 100.0 * tot, 100.0 * at, nvis);
        for &kk in &keys { let (dm, en, ad) = (death.get(&kk).cloned().unwrap_or(0.0), entry.get(&kk).cloned().unwrap_or(0.0), adv.get(&kk).cloned().unwrap_or(0.0));
            if dm == 0.0 && ad < 1e-9 { continue; }
            let hz = if kk < 100 { format!(", hazard {:.4}%", 100.0 * dm / en.max(1e-300)) } else { String::new() };
            println!("    {:<28} deaths {:.4} pts{hz}; decisions cost {:.4} pts", lab(kk), 100.0 * dm, 100.0 * ad); }
    }
    if dumpfit > 0 { std::fs::write(format!("{}/fit_states.tsv", std::env::var("OUT").unwrap_or(".".into())), &fl).unwrap(); }
    eprintln!("done {:.1} s", t0.elapsed().as_secs_f64());
}
