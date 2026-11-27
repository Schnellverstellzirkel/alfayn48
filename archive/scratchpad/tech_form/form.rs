// techniques agent 2026-11-20: exact value of building the next chain tile in a given formation (analysis only, not a player).
// A 4x4 board. The chain cells hold fixed big tiles; a move is allowed only when no chain tile moves or merges (a chain break
// is not a formation move). The game is won when a free cell next to the tail holds the target tile T (the merge into the tail
// is then one move). Lost: no allowed move, a free tile above T, or a free tile sum over CAP.
// Input lines: NAME, 16 exponents (row by row, chain tiles included), tail cell, T, CAP. Output: the value of that board to move,
// and of the board with its free cells emptied (afterstate value, a new tile then lands).
use std::collections::HashMap as StdMap;
#[derive(Default)] struct Fx(u64);
impl std::hash::Hasher for Fx { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u64(&mut self, x: u64) { self.0 = (x ^ (x >> 29)).wrapping_mul(0x9E3779B97F4A7C15) ^ (x >> 32); } }
type HashMap<K, V> = StdMap<K, V, std::hash::BuildHasherDefault<Fx>>;
use std::io::BufRead;
struct G { chain: u64, cv: u64, tail: usize, t: u64, cap: u64, nb: Vec<usize>, v: HashMap<u64, f32>, a: HashMap<u64, f32> }
fn get(x: u64, i: usize) -> u64 { (x >> (4 * i)) & 15 }
fn line(x: u64, idx: [usize; 4]) -> ([u64; 4], bool) {
    let t: Vec<u64> = idx.iter().map(|&i| get(x, i)).filter(|&e| e != 0).collect(); let mut o = [0u64; 4]; let (mut i, mut k) = (0, 0);
    while i < t.len() { if i + 1 < t.len() && t[i] == t[i + 1] { o[k] = t[i] + 1; i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    (o, false) }
fn mv(x: u64, d: usize) -> u64 {
    let mut y = 0u64;
    for r in 0..4 { let idx: [usize; 4] = match d { 0 => [r*4, r*4+1, r*4+2, r*4+3], 1 => [r*4+3, r*4+2, r*4+1, r*4], 2 => [r, r+4, r+8, r+12], _ => [r+12, r+8, r+4, r] };
        let (o, _) = line(x, idx); for k in 0..4 { y |= o[k] << (4 * idx[k]); } }
    y }
impl G {
    fn sum(&self, x: u64) -> u64 { (0..16).filter(|&i| self.chain >> (4 * i) & 15 == 0).map(|i| get(x, i)).filter(|&e| e > 0).map(|e| 1u64 << e).sum() }
    fn board(&mut self, x: u64) -> f64 {
        if self.nb.iter().any(|&j| get(x, j) == self.t) { return 1.0; }
        if self.sum(x) > self.cap { return 0.0; }
        if let Some(&v) = self.v.get(&x) { return v as f64; }
        let mut best = 0.0f64;
        for d in 0..4 { let y = mv(x, d); if y == x || (y & self.chain) != self.cv { continue; }
            if (0..16).any(|i| self.chain >> (4 * i) & 15 == 0 && get(y, i) > self.t) { continue; }
            let q = self.after(y); if q > best { best = q; } }
        self.v.insert(x, best as f32);
        if self.v.len() % (1 << 20) == 0 && self.v.len() + self.a.len() > std::env::var("FORM_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(120_000_000usize) { eprintln!("form: state limit reached"); std::process::exit(3); }
        best }
    fn after(&mut self, y: u64) -> f64 {
        if let Some(&v) = self.a.get(&y) { return v as f64; }
        let e: Vec<usize> = (0..16).filter(|&i| get(y, i) == 0).collect();
        let mut s = 0.0; for &i in &e { s += 0.9 * self.board(y | 1 << (4 * i)) + 0.1 * self.board(y | 2 << (4 * i)); }
        let v = if e.is_empty() { 0.0 } else { s / e.len() as f64 }; self.a.insert(y, v as f32); v }
}
fn main() {
    let mut last: Option<G> = None;
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let w: Vec<&str> = l.split_whitespace().collect(); if w.len() < 20 { continue; }
        let ex: Vec<u64> = w[1..17].iter().map(|s| s.parse().unwrap()).collect(); let tail: usize = w[17].parse().unwrap();
        let t: u64 = w[18].parse().unwrap(); let cap: u64 = w[19].parse().unwrap();
        // chain cells: the cells whose tile is the tail's or larger (the tail and above), given in the line
        let (mut chain, mut cv, mut x) = (0u64, 0u64, 0u64);
        for i in 0..16 { x |= ex[i] << (4 * i); if ex[i] >= ex[tail] { chain |= 15 << (4 * i); cv |= ex[i] << (4 * i); } }
        let (r, k) = (tail / 4, tail % 4); let mut nb = vec![];
        if r > 0 { nb.push(tail - 4) } if r < 3 { nb.push(tail + 4) } if k > 0 { nb.push(tail - 1) } if k < 3 { nb.push(tail + 1) }
        nb.retain(|&j| chain >> (4 * j) & 15 == 0);
        // the tables of the previous line are kept when the formation is the same (same chain, tail, target and cap)
        let mut g = match last.take() { Some(g) if g.chain == chain && g.cv == cv && g.tail == tail && g.t == t && g.cap == cap => g,
            _ => G { chain, cv, tail, t, cap, nb, v: HashMap::default(), a: HashMap::default() } };
        let v = g.board(x); let v0 = g.after(cv);
        println!("{} | board {:.4} | empty free cells {:.4} | states {}", w[0], v, v0, g.v.len() + g.a.len()); let _ = g.tail; last = Some(g); }
}
