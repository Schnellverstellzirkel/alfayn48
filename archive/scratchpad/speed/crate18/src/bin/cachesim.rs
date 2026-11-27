//! cachesim WEIGHTS NET POOL RESIDENT COHORTS LAUNCHES [CAP] [VARIANT ...]: a model of the GPU's L2 cache under the
//! table lookups of the trainer (kernels/td.cu), to count the misses per position of a table layout before the layout
//! is built (journal 2026-11-11). The trainer is bound by its L2 misses: 2.5 G misses per second at most, and a miss
//! fetches one 32-byte sector (runs/gbench.txt).
//! The games: RESIDENT * COHORTS games from the boards of POOL, each first played forward a random number of moves so
//! that the boards cover the whole late game. A launch gives every cohort 64 rounds, one position per game per round
//! in turn, as the resident threads of the GPU do. A position reads the 8 * NP weights of each legal afterstate and
//! of the previous afterstate (the value read and the update use the same weights).
//! A layout variant is "E:aaaaaaaa[:bbbbbbbb]": E weights per 32-byte sector (8 = float32, 16 = 16-bit weights) and,
//! per pattern, which of its 6 cells is the lowest digit of the index (0 = the layout of today) and which is the
//! second digit (default: the lowest other cell). With float32 a sector is half of the values of the low digit and a
//! 128-byte line is all its values times two values of the second digit. With no variant given: both E with every
//! cell as the low digit of all patterns.
//! The cache: CAP lines of 128 bytes (default 262144 = 32 MiB), 16 ways, least recently used, sectored.
use g2048::{board::*, net::*};
use rayon::prelude::*;
struct Cache { tags: Vec<u64>, stamp: Vec<u64>, valid: Vec<u8>, sh: u32, clock: u64, miss: [u64; 8], evict: u64, e: u32, j0: [u32; 8], j1: [u32; 8], name: String }
impl Cache {
    fn new(lines: usize, e: u32, j0: [u32; 8], j1: [u32; 8], name: String) -> Self {
        let sets = (lines / 16).next_power_of_two();
        Cache { tags: vec![0; sets * 16], stamp: vec![0; sets * 16], valid: vec![0; sets * 16], sh: 64 - sets.trailing_zeros(), clock: 0, miss: [0; 8], evict: 0, e, j0, j1, name }
    }
    /// one lookup: table-and-pattern id `tp` (pattern = tp % 8), index `i` in the pattern's own cell order.
    /// The cache is sectored, as the L2 of the GPU reads in runs/gbench.txt: it holds whole 128-byte lines (16 ways,
    /// least recently used), and inside a line only the 32-byte sectors that were fetched are valid.
    #[inline(always)] fn touch(&mut self, tp: u32, i: u32) {
        let p = (tp & 7) as usize; let (a, b) = (self.j0[p], self.j1[p]);
        let (da, db) = ((i >> (4 * a)) & 0xF, (i >> (4 * b)) & 0xF);
        let mut rest = 0u32; let mut k = 0;
        for d in 0..6u32 { if d != a && d != b { rest |= ((i >> (4 * d)) & 0xF) << (4 * k); k += 1; } }
        let ip = da | (db << 4) | (rest << 8);                       // the index in the variant's digit order
        let (line, sec) = if self.e == 8 { (ip >> 5, (ip >> 3) & 3) } else { (ip >> 6, (ip >> 4) & 3) };
        let key = ((tp as u64) << 32) | line as u64;
        let tag = key + 1; let base = ((key.wrapping_mul(0x9E3779B97F4A7C15) >> self.sh) as usize) * 16;
        self.clock += 1;
        let (mut lw, mut ls) = (0usize, u64::MAX);
        for w in 0..16 {
            if self.tags[base + w] == tag {
                self.stamp[base + w] = self.clock;
                if self.valid[base + w] & (1 << sec) == 0 { self.valid[base + w] |= 1 << sec; self.miss[p] += 1; }
                return;
            }
            if self.stamp[base + w] < ls { ls = self.stamp[base + w]; lw = w; }
        }
        if self.tags[base + lw] != 0 { self.evict += 1; }
        self.tags[base + lw] = tag; self.stamp[base + lw] = self.clock; self.valid[base + lw] = 1 << sec; self.miss[p] += 1;
    }
}
struct G { b: u64, prev: u64, rng: Rng }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    assert!(net.pats.len() == 8 && net.sh == 24, "8x6 networks only");
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (res, coh, launches): (usize, usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let cap: usize = a.get(7).map_or(1 << 18, |s| s.parse().unwrap());
    let mut caches: Vec<Cache> = Vec::new();
    let second = |j: u32| if j == 0 { 1 } else { 0 };   // default second digit: the lowest other cell
    if a.len() <= 8 { for e in [8u32, 16] { for j in 0..6u32 { caches.push(Cache::new(cap, e, [j; 8], [second(j); 8], format!("{e}:{}", j.to_string().repeat(8)))); } } }
    for v in a.iter().skip(8) {
        let f: Vec<&str> = v.split(':').collect(); let dg = |x: &str| -> [u32; 8] { x.chars().map(|c| c.to_digit(10).unwrap()).collect::<Vec<u32>>().try_into().unwrap() };
        let j0 = dg(f[1]); let j1 = if f.len() > 2 { dg(f[2]) } else { let mut o = [0u32; 8]; for p in 0..8 { o[p] = second(j0[p]); } o };
        for p in 0..8 { assert!(j0[p] != j1[p] && j0[p] < 6 && j1[p] < 6); }
        caches.push(Cache::new(cap, f[0].parse().unwrap(), j0, j1, v.clone()));
    }
    // one position of a game: the afterstates it reads go to `out`; returns false when the game ended and restarted
    let step = |g: &mut G, out: Option<&mut Vec<u64>>| {
        let mut best: Option<(f32, u64)> = None; let mut rd = [0u64; 5]; let mut n = 0;
        for d in 0..4 { let (x, r) = t.mv(g.b, d); if x == g.b { continue; } rd[n] = x; n += 1;
            let v = r as f32 + net.v(x); if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, x)); } }
        if g.prev != 0 { rd[n] = g.prev; n += 1; }
        if let Some(o) = out { o.extend_from_slice(&rd[..n]); }
        match best {
            Some((_, x)) if max_exp(x) < 15 => { g.prev = x; g.b = spawn(x, &mut g.rng); }
            _ => { let k = (g.rng.next() >> 33) as usize % pool.len(); g.b = pool[k]; g.prev = 0; }   // dead, or the 32768 is made: a new game
        }
    };
    let t0 = std::time::Instant::now();
    let mut games: Vec<G> = (0..res * coh).into_par_iter().map(|i| {
        let mut rng = Rng(0x1234_5678_9ABC_DEF1 ^ ((i as u64 + 1) * 0x9E3779B97F4A7C15));
        let mut g = G { b: pool[(rng.next() >> 33) as usize % pool.len()], prev: 0, rng: Rng(rng.next()) };
        for _ in 0..(rng.next() >> 33) % 8000 { step(&mut g, None); }
        g
    }).collect();
    eprintln!("{} games played forward, {:.0} s", games.len(), t0.elapsed().as_secs_f64());
    let (mut pos, mut acc_n) = (0u64, 0u64); let mut boards: Vec<u64> = Vec::new(); let mut acc: Vec<(u32, u32)> = Vec::new();
    let mut by_table = [0u64; 16];
    for l in 0..launches {
        if l == 1 { for c in caches.iter_mut() { c.miss = [0; 8]; c.evict = 0; } pos = 0; acc_n = 0; by_table = [0; 16]; }   // launch 0 warms the caches
        for c in 0..coh {
            for _ in 0..64 {
                boards.clear(); acc.clear();
                for g in games[c * res..(c + 1) * res].iter_mut() { step(g, Some(&mut boards)); }
                pos += res as u64;
                for &x in &boards {
                    let tb = (net.stage_base(x) >> 24) as u32;   // table * 8
                    by_table[(tb / 8) as usize] += 1;
                    for s in syms(x) { let i8 = idx8(s); for p in 0..8 { acc.push((tb + p as u32, i8[p] as u32)); } }
                }
                acc_n += acc.len() as u64;
                caches.par_iter_mut().for_each(|ca| for &(tp, i) in &acc { ca.touch(tp, i); });
            }
        }
        eprintln!("launch {l} done, {:.0} s", t0.elapsed().as_secs_f64());
    }
    println!("cachesim | {} | {res} resident games x {coh} cohorts | {} measured launches | cache {cap} lines of 128 bytes, sectored | {:.1} lookups per position", a[1], launches - 1, acc_n as f64 / pos as f64);
    println!("boards read per table: {}", by_table.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, n)| format!("{i}: {:.1}%", 100.0 * *n as f64 * 64.0 / acc_n as f64)).collect::<Vec<_>>().join("  "));
    println!("variant (weights per sector : low digit per pattern [: second digit]) | sector misses per position | hit rate | line evictions per position | misses per position by pattern");
    for c in &caches {
        let m: u64 = c.miss.iter().sum();
        println!("{:22} | {:6.1} | {:5.1}% | {:6.1} | {}", c.name, m as f64 / pos as f64, 100.0 * (1.0 - m as f64 / acc_n as f64), c.evict as f64 / pos as f64, c.miss.iter().map(|&x| format!("{:5.1}", x as f64 / pos as f64)).collect::<Vec<_>>().join(" "));
    }
}
