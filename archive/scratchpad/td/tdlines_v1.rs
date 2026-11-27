//! tdlines OUT GAMES SEED [--squares] [--stages E,E,..] [--obj reach] [--beta B] [--ahead2] [--restart P] [--pool FILE] [--raw] [--load FILE] [--report N]
//! Learn the line table of the rule player (rails --v 31 --ltab OUT) by temporal differences (networks agent, 2026-11-18).
//!
//! The value of a board after a move is a sum of table reads: the 4 rows and the 4 columns in ONE table of 65,536 numbers
//! (index = the four exponents of the line, low nibble first, as rails reads them), and with --squares the nine 2x2 squares
//! in a second table (index = top left, top right, bottom left, bottom right, low nibble first). A line and its reverse
//! share one entry, a square and its 8 images share one entry, so the value is the same on the 8 images of a board.
//! The value means: points still to come from this board with the play of the table itself (a dead board has none).
//!
//! Learning: games of greedy self-play (the move with the largest reward + value of the board after it), and after every
//! move the value of the board after the previous move is pulled toward reward + value of the board after this move
//! (afterstate TD(0), Szubert and Jaskowski 2014). The step of every entry is adapted by temporal coherence
//! (Jaskowski 2017): rate = |sum of its errors| / sum of |its errors|, times --beta (default 1), divided by the number of reads.
//! Threads share the tables without locks (lost updates are rare and harmless).
//! --ahead2: the training games are played two moves deep (the new tile averaged, tile 2 only) instead of one; the
//! learning rule is the same. Slower by the number of new tiles.
//! --stages E,E,..: one pair of tables per stage of the game, by the largest tile of the board that is valued
//! (--stages 11,12,13: under 2048, 2048, 4096, 8192 and above).
//!
//! --obj reach (with --stages): the value of a board is its chance of entering the next stage (making the next listed tile)
//! before the game dies: no points; the move that enters the next stage is worth 1, a dead board 0. Boards are compared by
//! stage + value, and OUT holds that (stage / 8 added to each of the 8 line entries of the stage's table).
//!
//! OUT: f32 little endian. Per stage: 65,536 numbers for the lines, then 65,536 for the squares with --squares.
//! rails compares boards by their table value alone (it adds no reward along its look-ahead), so OUT holds, unless --raw,
//! the value plus the points already earned on the board: every tile 2^e stands for (e - 1) 2^e points of past merges,
//! and half of that is added to its row entry and half to its column entry. Then the difference of two boards in OUT is
//! the difference of reward + value, which is what the learning used.
use g2048::board::*;
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Shared(*mut f32);
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}
impl Shared { #[inline(always)] fn at(&self, i: usize) -> &mut f32 { unsafe { &mut *self.0.add(i) } } }

const N: usize = 65536;
fn rev(i: usize) -> usize { ((i >> 12) & 15) | (((i >> 8) & 15) << 4) | (((i >> 4) & 15) << 8) | ((i & 15) << 12) }
/// the smallest index among the 8 images of a 2x2 square (nibbles: top left, top right, bottom left, bottom right)
fn sqcan(i: usize) -> usize { let (a, b, c, d) = (i & 15, (i >> 4) & 15, (i >> 8) & 15, (i >> 12) & 15);
    let p = |w: usize, x: usize, y: usize, z: usize| w | x << 4 | y << 8 | z << 12;
    [p(a, b, c, d), p(b, a, d, c), p(c, d, a, b), p(d, c, b, a), p(a, c, b, d), p(d, b, c, a), p(c, a, d, b), p(b, d, a, c)].into_iter().min().unwrap() }

struct Net { w: Shared, e: Shared, a: Shared, lcan: Vec<u32>, scan: Vec<u32>, squares: bool, stages: Vec<u32>, beta: f32, per: usize, reach: bool }
impl Net {
    #[inline(always)] fn stage(&self, b: Board) -> usize { if self.stages.is_empty() { 0 } else { let m = max_exp(b); self.stages.iter().filter(|&&s| m >= s).count() } }
    /// the table entries read for the board `b` (8 lines, 9 squares), as offsets into the weight array
    #[inline(always)] fn reads(&self, b: Board, o: &mut [usize; 17]) -> usize { let base = self.stage(b) * self.per; let tb = transpose(b);
        for r in 0..4 { o[r] = base + self.lcan[((b >> (16 * r)) & 0xFFFF) as usize] as usize; o[4 + r] = base + self.lcan[((tb >> (16 * r)) & 0xFFFF) as usize] as usize; }
        if !self.squares { return 8; }
        let mut k = 8; for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((b >> sh) & 0xFF) | (((b >> (sh + 16)) & 0xFF) << 8); o[k] = base + N + self.scan[i as usize] as usize; k += 1; } }
        17 }
    #[inline(always)] fn v(&self, b: Board) -> f32 { let mut o = [0usize; 17]; let n = self.reads(b, &mut o); let mut s = 0f32; for &i in &o[..n] { s += *self.w.at(i); } s }
    /// what two boards are compared by: the value (points to come; the caller adds the reward), or with --obj reach the stage
    /// of the board plus its chance of reaching the next stage
    #[inline(always)] fn w_of(&self, b: Board) -> f32 { if self.reach { self.stage(b) as f32 + self.v(b) } else { self.v(b) } }
    #[inline(always)] fn update(&self, b: Board, delta: f32) { let mut o = [0usize; 17]; let n = self.reads(b, &mut o);
        for &i in &o[..n] { let (e, a) = (self.e.at(i), self.a.at(i)); let rate = if *a == 0.0 { 1.0 } else { e.abs() / *a };
            *self.w.at(i) += self.beta * rate * delta / n as f32; *e += delta; *a += delta.abs(); } }
    /// the move to play from `b`: (board after it, reward, reward + value), 1 move deep or 2 (the tile 2 on every open cell)
    fn choose(&self, t: &Tables, b: Board, deep: bool) -> Option<(Board, u32, f32)> { let mut best: Option<(Board, u32, f32, f32)> = None;
        for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let r = if self.reach { 0 } else { r }; let v1 = r as f32 + self.w_of(x);
            let key = if !deep { v1 } else { let (mut sum, mut ne) = (0f32, 0u32);
                for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } ne += 1; let y = x | 1u64 << (4 * i); let mut m = 0f32;   // a dead board: nothing more to come
                    for d2 in 0..4 { let (z, r2) = t.mv(y, d2); if z != y { let q = if self.reach { self.w_of(z) } else { r2 as f32 + self.v(z) }; if q > m { m = q; } } }
                    sum += m; }
                r as f32 + sum / ne.max(1) as f32 };
            if best.map_or(true, |e| key > e.3) { best = Some((x, r, v1, key)); } }
        best.map(|e| (e.0, e.1, e.2)) }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let flag = |k: &str| a.iter().any(|x| x == k);
    let (out, games, seed): (String, u64, u64) = (a[1].clone(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let squares = flag("--squares"); let deep = flag("--ahead2"); let reach = opt("--obj").map_or(false, |x| x == "reach");
    assert!(!reach || a.iter().any(|x| x == "--stages"), "--obj reach needs --stages");
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let per = if squares { 2 * N } else { N }; let len = per * (stages.len() + 1);
    let mut w = vec![0f32; len]; let mut e = vec![0f32; len]; let mut ab = vec![0f32; len];
    if let Some(f) = opt("--load") { let raw = std::fs::read(&f).unwrap(); assert!(raw.len() == 4 * len, "--load: {} numbers expected (a file written with --raw)", len);
        for (i, c) in raw.chunks(4).enumerate() { w[i] = f32::from_le_bytes(c.try_into().unwrap()); } }
    let net = Net { w: Shared(w.as_mut_ptr()), e: Shared(e.as_mut_ptr()), a: Shared(ab.as_mut_ptr()), lcan: (0..N).map(|i| i.min(rev(i)) as u32).collect(), scan: (0..N).map(|i| sqcan(i) as u32).collect(),
        squares, stages: stages.clone(), beta: opt("--beta").map_or(1.0, |x| x.parse().unwrap()), per, reach };
    let t = Tables::new(); let report: u64 = opt("--report").map_or(games / 10, |x| x.parse().unwrap()).max(1);
    let t0 = std::time::Instant::now(); let done = AtomicU64::new(0);
    let stat: Vec<AtomicU64> = (0..8).map(|_| AtomicU64::new(0)).collect();   // games, score, moves, reached 2048, 4096, 8192, 16384, 32768
    println!("tdlines | {} | {} games | seed {} | lines{}{}{} | beta {} | {} threads", out, games, seed, if squares { " and squares" } else { "" },
        if stages.is_empty() { String::new() } else { format!(" | stages {:?}", stages) }, if deep { " | games played two moves deep" } else { "" }, net.beta, rayon::current_num_threads());
    // --restart P: a game starts with probability P from a board kept from an earlier game, taken at the moment that game first
    // made a 1024, 2048, 4096, 8192 or 16384 (a stage drawn evenly among those that have boards, 4,096 boards kept per stage).
    // Greedy play from an empty board rarely sees the late stages; this gives them their share of the learning.
    let restart: f64 = opt("--restart").map_or(0.0, |x| x.parse().unwrap());
    let pools: Vec<std::sync::Mutex<Vec<Board>>> = (0..5).map(|_| std::sync::Mutex::new(Vec::new())).collect();
    // --pool FILE: the boards for the restarts come from FILE (u64 little endian, zero words skipped: a trace of a stronger
    // player's games), up to 65,536 per stage (largest tile 1024 to 16384), and the trainer's own boards are not added.
    let fixed = if let Some(f) = opt("--pool") { let raw = std::fs::read(&f).unwrap(); let mut rng = Rng(seed ^ 0x5EED); let mut seen = [0u64; 5];
        for c in raw.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); if b == 0 { continue; } let m = max_exp(b); if !(10..15).contains(&m) { continue; }
            let k = (m - 10) as usize; seen[k] += 1; let mut p = pools[k].lock().unwrap();
            if p.len() < 65536 { p.push(b); } else { let i = rng.next() % seen[k]; if i < 65536 { p[i as usize] = b; } } }   // reservoir: an even sample of the file
        println!("tdlines | --pool {}: boards per stage (1024 to 16384) {:?}, kept {:?}", f, seen, pools.iter().map(|p| p.lock().unwrap().len()).collect::<Vec<_>>()); true } else { false };
    (0..games).into_par_iter().for_each(|g| {
        let mut rng = Rng(seed ^ (g + 1).wrapping_mul(0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut fresh = true;
        if restart > 0.0 && (rng.next() >> 11) as f64 / (1u64 << 53) as f64 <= restart {
            let have: Vec<usize> = (0..5).filter(|&k| !pools[k].lock().unwrap().is_empty()).collect();
            if !have.is_empty() { let p = pools[have[rng.below(have.len() as u32) as usize]].lock().unwrap(); b = p[rng.below(p.len() as u32) as usize]; fresh = false; } }
        let (mut prev, mut score, mut moves): (Option<Board>, u64, u64) = (None, 0, 0); let mut top = max_exp(b);
        loop { match net.choose(&t, b, deep) {
            None => { if let Some(p) = prev { net.update(p, -net.v(p)); } break; }
            Some((x, r, v)) => { if let Some(p) = prev {
                    // --obj reach: inside a stage the value follows the next value; the move that enters the next stage is worth 1
                    let target = if !net.reach { v } else if net.stage(x) > net.stage(p) { 1.0 } else { net.v(x) };
                    net.update(p, target - net.v(p)); }
                prev = Some(x); score += t.mv(b, (0..4).find(|&d| t.mv(b, d).0 == x).unwrap()).1 as u64; let _ = r; moves += 1; b = spawn(x, &mut rng);
                if restart > 0.0 && !fixed { let m = max_exp(b); if m > top { top = m; if (10..15).contains(&m) { let mut p = pools[(m - 10) as usize].lock().unwrap();
                    if p.len() < 4096 { p.push(b); } else { let i = rng.below(4096) as usize; p[i] = b; } } } } } } }
        if fresh {   // the report counts the games from an empty board
            let m = max_exp(b); stat[0].fetch_add(1, Relaxed); stat[1].fetch_add(score, Relaxed); stat[2].fetch_add(moves, Relaxed);
            for (k, ex) in [11u32, 12, 13, 14, 15].iter().enumerate() { if m >= *ex { stat[3 + k].fetch_add(1, Relaxed); } } }
        let k = done.fetch_add(1, Relaxed) + 1;
        if k % report == 0 { let s: Vec<u64> = stat.iter().map(|x| x.swap(0, Relaxed)).collect(); let n = s[0].max(1) as f64;
            println!("tdlines | {:>8} games | {:>6.0} s | last {}: mean score {:.0}, moves {:.0}, 2048 {:.1}%, 4096 {:.1}%, 8192 {:.1}%, 16384 {:.2}%, 32768 {:.2}%", k, t0.elapsed().as_secs_f64(), s[0],
                s[1] as f64 / n, s[2] as f64 / n, 100.0 * s[3] as f64 / n, 100.0 * s[4] as f64 / n, 100.0 * s[5] as f64 / n, 100.0 * s[6] as f64 / n, 100.0 * s[7] as f64 / n); } });
    // the file: every entry and its images hold the shared value; the points already earned on the board are folded into the lines
    let raw = flag("--raw"); let earned = |ex: usize| if ex == 0 { 0.0 } else { (ex as f32 - 1.0) * (1u64 << ex) as f32 };
    let mut bytes: Vec<u8> = Vec::with_capacity(4 * len);
    for st in 0..=stages.len() { let base = st * per;
        for i in 0..N { let fold = if raw { 0.0 } else if reach { st as f32 / 8.0 } else { 0.5 * (0..4).map(|k| earned((i >> (4 * k)) & 15)).sum::<f32>() }; bytes.extend_from_slice(&(w[base + net.lcan[i] as usize] + fold).to_le_bytes()); }
        if squares { for i in 0..N { bytes.extend_from_slice(&w[base + N + net.scan[i] as usize].to_le_bytes()); } } }
    std::fs::write(&out, &bytes).unwrap();
    println!("tdlines | written {} ({} numbers{}) | {:.0} s", out, bytes.len() / 4, if raw { ", raw values" } else { ", values with the points earned on the board" }, t0.elapsed().as_secs_f64());
}
