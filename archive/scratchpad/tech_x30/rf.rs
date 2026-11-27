// techniques agent A 2026-11-23: general frozen-frame sub-game. Args: 16 template values (0 = free cell), then the target cell.
// A move is legal if every frozen tile stays in place; the goal is reached when a free tile merges into the target
// (the target cell then holds its value + 1). Prints the value from an empty region (one spawn first), and from each
// board read on stdin (16 values per line, free cells taken from the line).
use std::collections::HashMap;
use std::io::BufRead;
type B = [u8; 16];
fn line(v: [u8; 4]) -> [u8; 4] { let mut t = [0u8; 4]; let mut n = 0; for x in v { if x > 0 { t[n] = x; n += 1 } }
    let mut o = [0u8; 4]; let (mut i, mut k) = (0, 0); while i < n { if i + 1 < n && t[i] == t[i + 1] { o[k] = t[i] + 1; i += 2 } else { o[k] = t[i]; i += 1 } k += 1 } o }
fn mv(b: &B, d: u8) -> B { let mut o = [0u8; 16];
    for l in 0..4 { let idx: [usize; 4] = match d { 0 => [4*l, 4*l+1, 4*l+2, 4*l+3], 1 => [4*l+3, 4*l+2, 4*l+1, 4*l], 2 => [l, l+4, l+8, l+12], _ => [l+12, l+8, l+4, l] };
        let r = line([b[idx[0]], b[idx[1]], b[idx[2]], b[idx[3]]]); for j in 0..4 { o[idx[j]] = r[j] } } o }
struct F { tpl: B, free: Vec<usize>, t: usize, m: HashMap<u64, f32> }
impl F {
    fn key(&self, b: &B) -> u64 { self.free.iter().enumerate().fold(0, |a, (i, &c)| a | ((b[c] as u64) << (4 * i))) }
    fn v(&mut self, b: &B) -> f32 { let k = self.key(b); if let Some(&x) = self.m.get(&k) { return x }
        let mut best = 0f32;
        for d in 0..4 { let a = mv(b, d); if a == *b { continue }
            if a[self.t] == self.tpl[self.t] + 1 { best = 1.0; break }
            if (0..16).any(|i| self.tpl[i] > 0 && a[i] != self.tpl[i]) { continue }
            if self.free.iter().any(|&c| a[c] > self.tpl[self.t]) { continue }
            best = best.max(self.q(&a)) }
        self.m.insert(k, best); best }
    fn q(&mut self, a: &B) -> f32 { let e: Vec<usize> = self.free.iter().cloned().filter(|&c| a[c] == 0).collect(); if e.is_empty() { return 0.0 } let mut t = 0f32;
        for &i in &e { for (x, p) in [(1u8, 0.9f32), (2, 0.1)] { let mut b = *a; b[i] = x; t += p * self.v(&b) } } t / e.len() as f32 }
}
fn main() {
    let a: Vec<u8> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut tpl = [0u8; 16]; tpl.copy_from_slice(&a[..16]); let t = a[16] as usize;
    let free: Vec<usize> = (0..16).filter(|&i| tpl[i] == 0).collect();
    let mut f = F { tpl, free, t, m: HashMap::new() };
    let e = tpl; println!("from an empty region: {:.5}", f.q(&e));
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let v: Vec<u8> = l.split_whitespace().map(|x| x.parse().unwrap()).collect(); if v.len() != 16 { continue }
        let mut b = tpl; for &c in &f.free.clone() { b[c] = v[c] } println!("{:.5}", f.v(&b)); }
    eprintln!("states {}", f.m.len());
}
