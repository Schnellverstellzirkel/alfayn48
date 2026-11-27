// repr_solve (data agent, 2026-11-23, coordinator's play-time solve sizing): how big is an exact solve of the last stage
// from a real board, in the anonymous large-tile model, and how much of it a bounded search must touch.
//
// Model (the record's free tables, made a play-time computation): tiles of 2048 and above are anonymous blocks that slide
// but never merge; small tiles merge as usual; the stage is won when a 2048 is made from small tiles (the cascade into
// the blocks follows), and lost when no move is legal. Blocks get the codes 12, 13, ... in cell order, so distinct codes
// never merge and an anonymous board has one code. Canonical form: the smallest of the 8 symmetric images, each relabelled.
// The tile sum rises by 2 or 4 a move, so states are layered by the sum and a layer only feeds the next two.
//
//   repr_solve reach POOL N CAP      boards 0..N of POOL: reachable canonical boards to move, layer by layer of the sum,
//                                    until the win (no layer left) or a layer above CAP states; per board the layers
//                                    done, the total, the peak layer and the growth of the last layers
//   repr_solve certify POOL N STEP   boards 0, STEP, 2 STEP, ...: the exact value by a full solve over the reachable set,
//                                    then bounded RTDP (McMahan, Likhachev, Gordon 2005: lower and upper bounds, trials
//                                    that follow the upper bound and sample spawns by p times the bound gap) until the
//                                    root's best move is certified; the states each one touches
use g2048::board::Tables;
use g2048::net::syms;
use std::collections::{HashMap, HashSet};

fn tiles(b: u64) -> [u8; 16] { let mut t = [0u8; 16]; for i in 0..16 { t[i] = ((b >> (4 * i)) & 15) as u8; } t }
fn tsum(b: u64) -> u64 { tiles(b).iter().map(|&e| if e == 0 { 0 } else if e >= 12 { 0 } else { 1u64 << e }).sum() }
/// blocks relabelled 12, 13, ... in cell order
fn relabel(b: u64) -> u64 { let mut o = 0u64; let mut k = 12u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; let e2 = if e >= 12 { let x = k; k += 1; x } else { e }; o |= e2 << (4 * i); } o }
fn canon(b: u64) -> u64 { syms(b).iter().map(|&x| relabel(x)).min().unwrap() }
/// a real board into the model: every tile of 2048 and above a block
fn model(b: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e >= 11 { 12 } else { e }) << (4 * i); } canon(o) }
fn won(a: u64) -> bool { tiles(a).iter().any(|&e| e == 11) }

struct M { t: Tables }
impl M {
    /// legal afterstates of a board to move: (afterstate, won)
    fn afters(&self, b: u64) -> Vec<(u64, bool)> { let mut v = vec![]; for d in 0..4 { let (a, _) = self.t.mv(b, d); if a != b { v.push((a, won(a))); } } v }
    /// spawns of an afterstate: (canonical board to move, probability)
    fn spawns(&self, a: u64) -> Vec<(u64, f64)> { let e: Vec<usize> = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).collect(); let n = e.len() as f64;
        let mut v = vec![]; for &i in &e { v.push((canon(a | 1 << (4 * i)), 0.9 / n)); v.push((canon(a | 2 << (4 * i)), 0.1 / n)); } v }
}

fn reach(m: &M, b0: u64, cap: usize) -> (usize, usize, usize, Vec<usize>, bool) {
    // layers by the small-tile sum: cur (sum s), and the next two
    let s0 = tsum(b0); let mut layers: HashMap<u64, HashSet<u64>> = HashMap::new(); layers.entry(s0).or_default().insert(b0);
    let (mut total, mut peak, mut done) = (0usize, 0usize, 0usize); let mut sizes = vec![]; let mut s = s0;
    loop {
        let Some(cur) = layers.remove(&s) else { if layers.is_empty() { return (done, total, peak, sizes, true); } s += 2; continue };
        let n = cur.len(); total += n; peak = peak.max(n); sizes.push(n); done += 1;
        if n > cap { return (done, total, peak, sizes, false); }
        for &b in &cur { for (a, w) in m.afters(b) { if w { continue; } for (c, _) in m.spawns(a) { layers.entry(tsum(c)).or_default().insert(c); } } }
        s += 2;
    }
}

/// exact value (probability of the win) of a board to move, memoised
static BIG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const LIMIT: usize = 40_000_000;
fn exact(m: &M, b: u64, memo: &mut HashMap<u64, f32>) -> f32 {
    if let Some(&v) = memo.get(&b) { return v; }
    if memo.len() > LIMIT { BIG.store(true, std::sync::atomic::Ordering::Relaxed); return 0.0; }
    let mut best = 0f32;
    for (a, w) in m.afters(b) { let v = if w { 1.0 } else { m.spawns(a).iter().map(|&(c, p)| p * exact(m, c, memo) as f64).sum::<f64>() as f32 }; best = best.max(v); }
    memo.insert(b, best); best
}

/// bounded RTDP: bounds of boards to move; returns (states touched, trials, certified best move value bounds)
fn brtdp(m: &M, root: u64, max_trials: usize) -> (usize, usize, f32, f32, bool) {
    let mut bd: HashMap<u64, (f32, f32)> = HashMap::new();
    let get = |bd: &mut HashMap<u64, (f32, f32)>, b: u64| -> (f32, f32) { *bd.entry(b).or_insert_with(|| if m.afters(b).is_empty() { (0.0, 0.0) } else { (0.0, 1.0) }) };
    // bounds of an afterstate from its spawns
    let qa = |bd: &mut HashMap<u64, (f32, f32)>, a: u64, w: bool| -> (f64, f64) { if w { return (1.0, 1.0); }
        let mut l = 0f64; let mut u = 0f64; for (c, p) in m.spawns(a) { let (x, y) = get(bd, c); l += p * x as f64; u += p * y as f64; } (l, u) };
    let mut rng = 0x9E3779B97F4A7C15u64; let mut trials = 0;
    loop {
        // certified when the best move's lower bound reaches every other move's upper bound
        let acts = m.afters(root); let qs: Vec<(f64, f64)> = acts.iter().map(|&(a, w)| qa(&mut bd, a, w)).collect();
        let bi = (0..qs.len()).max_by(|&i, &j| qs[i].0.partial_cmp(&qs[j].0).unwrap()).unwrap();
        let cert = (0..qs.len()).all(|j| j == bi || qs[j].1 <= qs[bi].0 + 1e-7);
        if cert || trials >= max_trials { return (bd.len(), trials, qs[bi].0 as f32, qs[bi].1 as f32, cert); }
        trials += 1;
        // one trial down the upper bound, spawns sampled by p times the gap
        let mut path = vec![root]; let mut b = root;
        loop {
            let acts = m.afters(b); if acts.is_empty() { break; }
            let qs: Vec<(f64, f64)> = acts.iter().map(|&(a, w)| qa(&mut bd, a, w)).collect();
            let i = (0..qs.len()).max_by(|&i, &j| qs[i].1.partial_cmp(&qs[j].1).unwrap()).unwrap();
            let l = qs.iter().map(|q| q.0).fold(0.0, f64::max); let u = qs[i].1; bd.insert(b, (l as f32, u as f32));
            let (a, w) = acts[i]; if w { break; }
            let sp = m.spawns(a); let gaps: Vec<f64> = sp.iter().map(|&(c, p)| { let (x, y) = get(&mut bd, c); p * (y - x) as f64 }).collect();
            let g: f64 = gaps.iter().sum(); if g < 1e-6 { break; }
            rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let mut r = (rng >> 11) as f64 / (1u64 << 53) as f64 * g;
            let mut k = 0; while k + 1 < gaps.len() && r >= gaps[k] { r -= gaps[k]; k += 1; }
            b = sp[k].0; path.push(b);
        }
        // back up the bounds along the path
        for &b in path.iter().rev() { let acts = m.afters(b); if acts.is_empty() { bd.insert(b, (0.0, 0.0)); continue; }
            let qs: Vec<(f64, f64)> = acts.iter().map(|&(a, w)| qa(&mut bd, a, w)).collect();
            bd.insert(b, (qs.iter().map(|q| q.0).fold(0.0, f64::max) as f32, qs.iter().map(|q| q.1).fold(0.0, f64::max) as f32)); }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let m = M { t: Tables::new() };
    let raw = std::fs::read(&a[2]).unwrap(); let pool: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let n: usize = a[3].parse().unwrap();
    match a[1].as_str() {
        "reach" => { let cap: usize = a[4].parse().unwrap(); let t0 = std::time::Instant::now();
            for (k, &b) in pool.iter().take(n).enumerate() { let b0 = model(b);
                let (done, total, peak, sizes, fin) = reach(&m, b0, cap); let l = sizes.len();
                let gr = if l > 6 { (sizes[l - 1] as f64 / sizes[l - 6] as f64).powf(0.2) } else { 0.0 };
                println!("board {k} sum {} small {}: {} {done} layers (to sum +{}), {total} states, peak layer {peak}, growth a layer {gr:.2}, last {:?} [{:.0} s]",
                    tsum(b) + 30720, tsum(b0), if fin { "SOLVED" } else { "cut at" }, 2 * (done - 1), &sizes[l.saturating_sub(4)..], t0.elapsed().as_secs_f64()); } }
        "certify" => { let step: usize = a[4].parse().unwrap(); let max_trials: usize = a.get(5).and_then(|v| v.parse().ok()).unwrap_or(2_000_000);
            for k in (0..n).map(|i| i * step).filter(|&k| k < pool.len()) { let b0 = model(pool[k]); let t0 = std::time::Instant::now();
                BIG.store(false, std::sync::atomic::Ordering::Relaxed);
                let mut memo = HashMap::new(); let v = exact(&m, b0, &mut memo); let te = t0.elapsed().as_secs_f64();
                if BIG.load(std::sync::atomic::Ordering::Relaxed) { println!("board {k} small sum {}: exact solve above {LIMIT} states ({te:.1} s), skipped", tsum(b0)); continue; }
                let t1 = std::time::Instant::now(); let (touched, trials, l, u, cert) = brtdp(&m, b0, max_trials);
                println!("board {k} small sum {}: exact {v:.6} over {} states ({te:.1} s); BRTDP {} after {trials} trials: {touched} states ({:.3} of the exact set), best move in [{l:.6}, {u:.6}] ({:.1} s)",
                    tsum(b0), memo.len(), if cert { "certified" } else { "NOT certified" }, touched as f64 / memo.len() as f64, t1.elapsed().as_secs_f64()); } }
        _ => panic!("reach or certify"),
    }
}
