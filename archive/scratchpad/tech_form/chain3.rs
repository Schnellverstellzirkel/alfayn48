// techniques agent 2026-11-20: exact value of the last three build steps of 32768 inside a formation, analysis only.
// Stage 0: the chain ends with a 512; build a 256 next to it. Stage 1: build a 128 next to the 256. Stage 2: build a 128 next to
// that 128 (won: the cascade then starts). In every stage the chain is the set of cells holding tiles of the stage's tail rank or
// more; a move is allowed only when no chain cell changes. A stage ends when a tile of the target rank stands on an allowed cell
// next to the tail; the board then goes on into the next stage, with that tile as the new tail. Lost: no allowed move, a loose
// tile above the target, or a loose tile sum over the stage's cap.
// The allowed cells (POS) restrict where each new chain tile may be built: "any" or a list of cells per stage.
// Input lines: NAME, 16 exponents, then three cell lists (stage 0, 1, 2) like 6,9 or any. Output: the value of the board to move.
use std::collections::HashMap as StdMap;
#[derive(Default)] struct Fx(u64);
impl std::hash::Hasher for Fx { fn finish(&self) -> u64 { self.0 } fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u64(&mut self, x: u64) { self.0 = (x ^ (x >> 29)).wrapping_mul(0x9E3779B97F4A7C15) ^ (x >> 32); } }
type HashMap<K, V> = StdMap<K, V, std::hash::BuildHasherDefault<Fx>>;
use std::io::BufRead;
fn get(x: u64, i: usize) -> u64 { (x >> (4 * i)) & 15 }
fn line(x: u64, idx: [usize; 4]) -> [u64; 4] {
    let t: Vec<u64> = idx.iter().map(|&i| get(x, i)).filter(|&e| e != 0).collect(); let mut o = [0u64; 4]; let (mut i, mut k) = (0, 0);
    while i < t.len() { if i + 1 < t.len() && t[i] == t[i + 1] { o[k] = t[i] + 1; i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    o }
fn mv(x: u64, d: usize) -> u64 {
    let mut y = 0u64;
    for r in 0..4 { let idx: [usize; 4] = match d { 0 => [r*4, r*4+1, r*4+2, r*4+3], 1 => [r*4+3, r*4+2, r*4+1, r*4], 2 => [r, r+4, r+8, r+12], _ => [r+12, r+8, r+4, r] };
        let o = line(x, idx); for k in 0..4 { y |= o[k] << (4 * idx[k]); } }
    y }
fn nbs(i: usize) -> Vec<usize> { let (r, k) = (i / 4, i % 4); let mut v = vec![]; if r > 0 { v.push(i - 4) } if r < 3 { v.push(i + 4) } if k > 0 { v.push(i - 1) } if k < 3 { v.push(i + 1) } v }
// stage s: tail rank TR[s], target rank TT[s], cap CAP[s] on the loose tile sum
const TR: [u64; 3] = [9, 8, 7]; const TT: [u64; 3] = [8, 7, 7];
fn cap(s: usize) -> u64 { static C: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); if s == 0 { *C.get_or_init(|| std::env::var("CAP0").ok().and_then(|v| v.parse().ok()).unwrap_or(360)) } else { 260 } }
fn limit() -> usize { std::env::var("CHAIN_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(450_000_000) }
struct G { pos: [Option<Vec<usize>>; 3], v: [HashMap<u64, f32>; 3], a: [HashMap<u64, f32>; 3], tail: [usize; 3] }
impl G {
    fn chainmask(&self, x: u64, s: usize) -> u64 { let mut m = 0; for i in 0..16 { if get(x, i) >= TR[s] && !(s == 2 && get(x, i) == 7 && i != self.tail[2]) { m |= 15 << (4 * i); } } m }
    fn loose_sum(&self, x: u64, cm: u64) -> u64 { (0..16).filter(|&i| cm >> (4 * i) & 15 == 0).map(|i| get(x, i)).filter(|&e| e > 0).map(|e| 1u64 << e).sum() }
    // the board to move in stage s with the tail at self.tail[s]
    fn board(&mut self, x: u64, s: usize) -> f64 {
        let t = self.tail[s];
        let ok: Vec<usize> = nbs(t).into_iter().filter(|&j| get(x, j) == TT[s] && self.pos[s].as_ref().map_or(true, |p| p.contains(&j))).collect();
        if !ok.is_empty() {
            if s == 2 { return 1.0; }
            let mut best = 0.0f64;
            for &j in &ok { let keep = self.tail[s + 1]; self.tail[s + 1] = j; let v = self.board_in(x, s + 1); self.tail[s + 1] = keep; if v > best { best = v; } }
            return best; }
        self.board_in(x, s) }
    fn key(&self, x: u64, s: usize) -> u64 { if s == 0 { x } else { x ^ (self.tail[s] as u64).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(17 * s as u32) } }
    fn board_in(&mut self, x: u64, s: usize) -> f64 {
        let t = self.tail[s];
        if s > 0 && nbs(t).iter().any(|&j| get(x, j) == TT[s] && self.pos[s].as_ref().map_or(true, |p| p.contains(&j))) { return self.board(x, s); }
        let cm = self.chainmask(x, s);
        if self.loose_sum(x, cm) > cap(s) { return 0.0; }
        let k = self.key(x, s);
        if let Some(&v) = self.v[s].get(&k) { return v as f64; }
        let mut best = 0.0f64;
        for d in 0..4 { let y = mv(x, d); if y == x || (y & cm) != (x & cm) { continue; }
            if (0..16).any(|i| cm >> (4 * i) & 15 == 0 && get(y, i) > TT[s]) { continue; }
            let q = self.after(y, s); if q > best { best = q; } }
        self.v[s].insert(k, best as f32);
        if self.v[s].len() % (1 << 20) == 0 { let n: usize = (0..3).map(|i| self.v[i].len() + self.a[i].len()).sum(); if n > limit() { eprintln!("chain3: state limit"); std::process::exit(3); } }
        best }
    fn after(&mut self, y: u64, s: usize) -> f64 {
        let k = self.key(y, s);
        if let Some(&v) = self.a[s].get(&k) { return v as f64; }
        let e: Vec<usize> = (0..16).filter(|&i| get(y, i) == 0).collect();
        let mut sum = 0.0; for &i in &e { sum += 0.9 * self.board(y | 1 << (4 * i), s) + 0.1 * self.board(y | 2 << (4 * i), s); }
        let v = if e.is_empty() { 0.0 } else { sum / e.len() as f64 }; self.a[s].insert(k, v as f32); v }
}
fn main() {
    let mut last: Option<(String, G)> = None;
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let w: Vec<&str> = l.split_whitespace().collect(); if w.len() < 20 { continue; }
        let ex: Vec<u64> = w[1..17].iter().map(|s| s.parse().unwrap()).collect();
        let pk = format!("{} {} {}", w[17], w[18], w[19]);
        let parse = |s: &str| -> Option<Vec<usize>> { if s == "any" { None } else { Some(s.split(',').map(|c| c.parse().unwrap()).collect()) } };
        let mut x = 0u64; for i in 0..16 { x |= ex[i] << (4 * i); }
        let t0 = (0..16).find(|&i| ex[i] == 9).expect("no 512");
        let mut g = match last.take() { Some((k, g)) if k == pk => g,
            _ => G { pos: [parse(w[17]), parse(w[18]), parse(w[19])], v: Default::default(), a: Default::default(), tail: [t0, 0, 0] } };
        g.tail[0] = t0;
        let v = g.board(x, 0);
        let n: usize = (0..3).map(|i| g.v[i].len() + g.a[i].len()).sum();
        println!("{} | {} | value {:.4} | states {}", w[0], pk, v, n); last = Some((pk, g)); }
}
