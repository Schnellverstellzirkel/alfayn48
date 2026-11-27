//! Play with trained weights on the CPU: greedy (1-ply) or expectimax (2+ ply). Records replays.
//! Usage: play WEIGHTS NET(4x6|8x6) GAMES PLY [replay_dir] [replays_to_keep]
use g2048::board::*;
use rayon::prelude::*;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Net { w: Vec<f32>, pats: Vec<Vec<u32>>, stages: usize, sh: usize }
#[inline(always)] fn flip_h(b: u64) -> u64 {
    ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12)
}
#[inline(always)] fn flip_v(b: u64) -> u64 {
    (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48)
}
impl Net {
    pub fn load(path: &str, net: &str) -> Self {
        let pats: Vec<&str> = if net == "8x6" { vec!["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"] }
                              else if net == "4x7" { vec!["0123456", "456789a", "0124568", "45689ad"] }
                              else { vec!["012345", "456789", "012456", "45689a"] };
        let sh = 4 * pats[0].len();
        let pats: Vec<Vec<u32>> = pats.iter().map(|p| p.chars().map(|c| c.to_digit(16).unwrap()).collect()).collect();
        let bytes = std::fs::read(path).expect("weights");
        let w = bytes.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>();
        let stages = w.len() / (pats.len() << sh);
        assert_eq!(w.len(), stages * (pats.len() << sh));
        Net { w, pats, stages, sh }
    }
    #[inline(always)] fn v(&self, b0: u64) -> f32 {
        let b = if dg_on() { downgrade(b0) } else { b0 };
        let base = if self.stages > 1 && max_exp(b) >= 14 { self.pats.len() << self.sh } else { 0 };
        let t = transpose(b);
        let s = [b, flip_h(b), flip_v(b), flip_h(flip_v(b)), t, flip_h(t), flip_v(t), flip_h(flip_v(t))];
        let mut v = 0.0;
        for x in s {
            for (p, cells) in self.pats.iter().enumerate() {
                let mut i = 0usize;
                for (j, &c) in cells.iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
                v += unsafe { *self.w.get_unchecked(base + ((p << self.sh) | i)) };
            }
        }
        v
    }
}

fn dg_on() -> bool {
    static DG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DG.get_or_init(|| std::env::var("G2048_DG").map(|v| v == "1").unwrap_or(false))
}
/// tile downgrading (TDL2048): when a big tile is on the board and some smaller tile value from 2048 up is missing,
/// every tile above the gap moves down one step, so the network sees a board like the ones it trained on
pub fn downgrade(b: u64) -> u64 {
    let mx = max_exp(b) as u64;
    if mx < 14 { return b; }
    let mut have = 0u32;
    for i in 0..16 { have |= 1 << ((b >> (4 * i)) & 0xF); }
    let mut gap = 0u64;
    for k in 11..mx { if have & (1 << k) == 0 { gap = k; break; } }
    if gap == 0 { return b; }
    let mut out = 0u64;
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; out |= (if e > gap { e - 1 } else { e }) << (4 * i); }
    out
}

/// value of an afterstate searched `depth` more plies: average over the new tile, best move after it
const CBITS: u32 = 22;
thread_local! {
    // transposition cache: the same afterstate is often reached by several move orders
    static CACHE: std::cell::RefCell<Vec<(u64, u32, f32)>> = std::cell::RefCell::new(vec![(0, 0, 0.0); 1 << CBITS]);
}
fn cprob() -> f32 {
    static P: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *P.get_or_init(|| std::env::var("G2048_CPROB").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0))
}
thread_local! { static PROB: std::cell::Cell<f32> = std::cell::Cell::new(1.0); }
fn chance(net: &Net, t: &Tables, a: u64, depth: u32) -> f32 {
    if depth == 0 { return net.v(a); }
    // probability pruning: a branch this unlikely is scored by the network after one more move, without deeper search
    let depth = if depth > 1 && PROB.with(|p| p.get()) < cprob() { 1 } else { depth };
    let h = ((a ^ (depth as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> (64 - CBITS)) as usize;
    if let Some(v) = CACHE.with(|c| { let e = c.borrow()[h]; if e.0 == a && e.1 == depth { Some(e.2) } else { None } }) { return v; }
    let v = chance_raw(net, t, a, depth);
    CACHE.with(|c| c.borrow_mut()[h] = (a, depth, v));
    v
}
fn chance_raw(net: &Net, t: &Tables, a: u64, depth: u32) -> f32 {
    let mut sum = 0.0f32; let mut wsum = 0.0f32;
    let ne = count_empty(a).max(1) as f32;
    let p0 = PROB.with(|c| c.get());
    for i in 0..16 {
        if (a >> (4 * i)) & 0xF != 0 { continue; }
        for (tile, p) in [(1u64, 0.9f32), (2u64, 0.1f32)] {
            let s = a | (tile << (4 * i));
            PROB.with(|c| c.set(p0 * p / ne));
            let mut best = 0.0f32; // no legal move: value 0
            let mut any = false;
            for d in 0..4 {
                let (x, r) = t.mv(s, d);
                if x == s { continue; }
                let v = r as f32 + chance(net, t, x, depth - 1);
                if !any || v > best { best = v; any = true; }
            }
            sum += p * best; wsum += p;
        }
    }
    PROB.with(|c| c.set(p0));
    if wsum == 0.0 { 0.0 } else { sum / wsum }
}

pub fn choose(net: &Net, t: &Tables, b: u64, ply: u32) -> Option<(u64, u32, usize)> {
    PROB.with(|c| c.set(1.0));
    let mut best: Option<(f32, u64, u32, usize)> = None;
    for d in 0..4 {
        let (x, r) = t.mv(b, d);
        if x == b { continue; }
        let v = r as f32 + chance(net, t, x, ply - 1);
        if best.map_or(true, |(bv, _, _, _)| v > bv) { best = Some((v, x, r, d)); }
    }
    best.map(|(_, x, r, d)| (x, r, d))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]);
    let games: usize = a[3].parse().unwrap();
    let ply: u32 = a[4].parse().unwrap();
    let rdir = a.get(5).cloned();
    let keep: usize = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(4);
    if let Some(d) = &rdir { std::fs::create_dir_all(d).unwrap(); }
    let t = Tables::new();
    // speed bench: time the search on every 40th board of a recorded game (G2048_BENCH=replay file)
    if let Ok(rp) = std::env::var("G2048_BENCH") {
        let xs: Vec<u64> = std::fs::read_to_string(&rp).unwrap().lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect();
        let boards: Vec<u64> = xs.iter().step_by(2).step_by(40).cloned().collect();
        let t0 = std::time::Instant::now();
        let n: usize = boards.par_iter().map(|&b| choose(&net, &t, b, ply).is_some() as usize).sum();
        println!("bench ply {ply}: {n} boards, {:.1} moves/s", n as f64 / t0.elapsed().as_secs_f64());
        return;
    }
    let done = AtomicUsize::new(0);
    let t0 = std::time::Instant::now();
    let res: Vec<(u64, u32, u64, [u64; 4], u64, [u64; 16])> = (0..games).into_par_iter().map(|g| {
        let mut dirs = [0u64; 4]; let mut corner = 0u64; let mut pos = [0u64; 16];
        let seed: u64 = std::env::var("G2048_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut rng = Rng((g as u64 + seed) * 0x2545F4914F6CDD1D + 17);
        let mut b = new_game(&mut rng);
        let (mut score, mut moves) = (0u64, 0u64);
        let rec = rdir.is_some() && g < keep;
        let mut log = Vec::new();
        if rec { log.push(b); }
        // adaptive depth: G2048_LATEPLY applies once the board holds a 16384 or more
        let late: u32 = std::env::var("G2048_LATEPLY").ok().and_then(|v| v.parse().ok()).unwrap_or(ply);
        while let Some((x, r, d)) = choose(&net, &t, b, if max_exp(b) >= 14 { late } else { ply }) {
            score += r as u64; moves += 1; dirs[d] += 1;
            let mx = max_exp(b);
            if [0, 3, 12, 15].iter().any(|&c| (b >> (4 * c)) & 0xF == mx as u64) { corner += 1; }
            for c in 0..16 { if (b >> (4 * c)) & 0xF == mx as u64 { pos[c] += 1; break; } }
            b = spawn(x, &mut rng);
            if rec { log.push(x); log.push(b); }
        }
        if let (true, Some(d)) = (rec, &rdir) {
            let mut f = std::fs::File::create(format!("{d}/game{g:04}.txt")).unwrap();
            for x in &log { writeln!(f, "{:016x}", x).unwrap(); }
        }
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n % (games / 10).max(1) == 0 { eprintln!("{n}/{games} games, {:.0} s", t0.elapsed().as_secs_f64()); }
        (score, max_exp(b), moves, dirs, corner, pos)
    }).collect();
    let n = res.len() as f64;
    let avg = res.iter().map(|r| r.0).sum::<u64>() as f64 / n;
    let mv: u64 = res.iter().map(|r| r.2).sum();
    print!("ply {ply} games {games} avg score {avg:.0} max {} moves/s {:.0} |", res.iter().map(|r| r.0).max().unwrap(), mv as f64 / t0.elapsed().as_secs_f64());
    for e in 11..=15 { print!(" {}: {:.1}%", 1u32 << e, res.iter().filter(|r| r.1 >= e).count() as f64 / n * 100.0); }
    let mut dirs = [0u64; 4]; for r in &res { for i in 0..4 { dirs[i] += r.3[i]; } }
    let corner: u64 = res.iter().map(|r| r.4).sum();
    let mut pos = [0u64; 16]; for r in &res { for i in 0..16 { pos[i] += r.5[i]; } }
    println!();
    println!("  biggest-tile cell share: {}", pos.iter().map(|p| format!("{:.3}", *p as f64 / mv as f64)).collect::<Vec<_>>().join(" "));
    println!("  moves L/R/U/D: {:.1}% {:.1}% {:.1}% {:.1}%   biggest tile in a corner: {:.1}% of moves   avg moves/game {:.0}",
             dirs[0] as f64 / mv as f64 * 100.0, dirs[1] as f64 / mv as f64 * 100.0, dirs[2] as f64 / mv as f64 * 100.0,
             dirs[3] as f64 / mv as f64 * 100.0, corner as f64 / mv as f64 * 100.0, mv as f64 / n);
}
