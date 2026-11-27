// techniques agent 2026-11-20: exact solve of the final box (analysis only, not part of any player).
// The box is the 2x4 working area under a finished chain 16384..128 in two full lines. Cells: a0..a3 (next to the chain),
// b0..b3. Nibble i of a u32: a_i for i < 4, b_(i-4) for i >= 4. The chain's 128 sits next to a3. Moves: 0 left, 1 right,
// 2 up (b into a). Down breaks the chain and is not a box move. A board to move with a 128 (exponent 7) at a3 is won (the up
// move merges it into the chain). A new tile 2 (0.9) or 4 (0.1) lands on an empty cell of the box. Tiles of 256 and more,
// or a box sum over CAP, count as lost.
use std::collections::HashMap;
use std::io::BufRead;
const CAP: u32 = 300;
fn get(x: u32, i: usize) -> u32 { (x >> (4 * i)) & 15 }
fn slide(v: [u32; 4]) -> ([u32; 4], bool) {
    let t: Vec<u32> = v.iter().cloned().filter(|&e| e != 0).collect(); let mut o = [0u32; 4]; let (mut i, mut k, mut big) = (0, 0, false);
    while i < t.len() { if i + 1 < t.len() && t[i] == t[i + 1] { o[k] = t[i] + 1; if o[k] >= 8 { big = true; } i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    (o, big) }
fn mv(x: u32, d: usize) -> Option<u32> {
    let mut y = 0u32; let mut big = false;
    if d < 2 { for r in 0..2 { let idx: [usize; 4] = if d == 0 { [r*4, r*4+1, r*4+2, r*4+3] } else { [r*4+3, r*4+2, r*4+1, r*4] };
            let (o, bg) = slide([get(x, idx[0]), get(x, idx[1]), get(x, idx[2]), get(x, idx[3])]); big |= bg;
            for k in 0..4 { y |= o[k] << (4 * idx[k]); } } }
    else { for c in 0..4 { let (a, b) = (get(x, c), get(x, c + 4));
            let (na, nb) = if a == 0 { (b, 0) } else if a == b { (a + 1, 0) } else { (a, b) }; if na >= 8 { big = true; }
            y |= na << (4 * c) | nb << (4 * (c + 4)); } }
    if y == x { None } else if big { Some(u32::MAX) } else { Some(y) } }
fn sum(x: u32) -> u32 { (0..8).map(|i| get(x, i)).filter(|&e| e > 0).map(|e| 1u32 << e).sum() }
struct Sv { v: HashMap<u32, f64>, a: HashMap<u32, f64> }
impl Sv {
    fn board(&mut self, x: u32) -> f64 {
        if get(x, 3) == 7 { return 1.0; }
        if sum(x) > CAP { return 0.0; }
        if let Some(&v) = self.v.get(&x) { return v; }
        let mut best = 0.0f64;
        for d in 0..3 { if let Some(y) = mv(x, d) { let q = if y == u32::MAX { 0.0 } else { self.after(y) }; if q > best { best = q; } } }
        self.v.insert(x, best); best }
    fn after(&mut self, y: u32) -> f64 {
        if let Some(&v) = self.a.get(&y) { return v; }
        let e: Vec<usize> = (0..8).filter(|&i| get(y, i) == 0).collect();
        let mut s = 0.0; for &i in &e { s += 0.9 * self.board(y | 1 << (4 * i)) + 0.1 * self.board(y | 2 << (4 * i)); }
        let v = if e.is_empty() { 0.0 } else { s / e.len() as f64 }; self.a.insert(y, v); v }
}
fn main() {
    // input lines: box (8 hex digits, nibble order as above, written as a u32 in hex) [played move 0/1/2/3]
    // output: box, V*, value of each box move (left right up; -1 illegal), played move, value of the played move (down = -2)
    let mut sv = Sv { v: HashMap::new(), a: HashMap::new() };
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let w: Vec<&str> = l.split_whitespace().collect(); if w.is_empty() { continue; }
        let x = u32::from_str_radix(w[0], 16).unwrap(); let p: i32 = w.get(1).map_or(-1, |s| s.parse().unwrap());
        let vs: Vec<f64> = (0..3).map(|d| match mv(x, d) { None => -1.0, Some(u32::MAX) => 0.0, Some(y) => sv.after(y) }).collect();
        let v = sv.board(x);
        let pv = if p >= 0 && p < 3 { vs[p as usize] } else if p == 3 { -2.0 } else { -3.0 };
        println!("{:08x} {:.5} {:.5} {:.5} {:.5} {} {:.5}", x, v, vs[0], vs[1], vs[2], p, pv); }
    eprintln!("states {} afterstates {}", sv.v.len(), sv.a.len());
}
