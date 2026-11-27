// Locked-block pruning, node count only (techniques agent A, 2026-11-23). For each canonical board (16384 at cell 0,
// chain along row 0; nibble i = cell i, row-major), count the afterstate leaves of our expectimax (cprob pruning as in
// luck: a branch under probability CPROB is searched one more ply only) with and without the record's lock: when every
// tile >= 512 on the root board is distinct, the row-0 cells holding a tile >= 1024 are locked, and a move at move
// layer >= FROM that leaves any locked cell without a tile >= 1024 is pruned (scored dead, not expanded).
// usage: lockcount BOARDS.bin PLY CPROB  -> per board: empties, leaves plain, leaves locked (from layer 2), (from 3), leaves locked at PLY+1 (from 2)
use rayon::prelude::*;
use std::io::Read;
struct T { l: Vec<u16>, r: Vec<u16> }
fn row_left(r: u16) -> u16 {
    let mut t = [0u16; 4]; let mut n = 0;
    for c in 0..4 { let v = (r >> (4 * c)) & 15; if v != 0 { t[n] = v; n += 1; } }
    let mut o = [0u16; 4]; let (mut i, mut k) = (0, 0);
    while i < n { if i + 1 < n && t[i] == t[i + 1] { o[k] = (t[i] + 1).min(15); i += 2; } else { o[k] = t[i]; i += 1; } k += 1; }
    o[0] | o[1] << 4 | o[2] << 8 | o[3] << 12
}
fn rev(r: u16) -> u16 { (r & 15) << 12 | (r >> 4 & 15) << 8 | (r >> 8 & 15) << 4 | r >> 12 }
impl T {
    fn new() -> T { let mut l = vec![0u16; 65536]; let mut r = vec![0u16; 65536];
        for x in 0..65536usize { l[x] = row_left(x as u16); r[x] = rev(row_left(rev(x as u16))); } T { l, r } }
    fn tr(b: u64) -> u64 { let mut o = 0u64; for r in 0..4 { for c in 0..4 { o |= ((b >> (4 * (4 * r + c))) & 15) << (4 * (4 * c + r)); } } o }
    fn mv(&self, b: u64, d: usize) -> u64 {
        let (bb, t) = if d >= 2 { (T::tr(b), true) } else { (b, false) };
        let tab = if d == 0 || d == 2 { &self.l } else { &self.r };
        let mut o = 0u64; for r in 0..4 { o |= (tab[((bb >> (16 * r)) & 0xFFFF) as usize] as u64) << (16 * r); }
        if t { T::tr(o) } else { o }
    }
}
fn empt(a: u64) -> u32 { (0..16).filter(|i| (a >> (4 * i)) & 15 == 0).count() as u32 }
struct C<'a> { t: &'a T, cprob: f32, lock: u16, from: u32 }
impl<'a> C<'a> {
    fn broken(&self, x: u64) -> bool { (0..4).any(|c| self.lock >> c & 1 == 1 && ((x >> (4 * c)) & 15) < 10) }
    fn chance(&self, a: u64, depth: u32, p: f32, layer: u32) -> u64 {
        if depth == 0 { return 1; }
        let depth = if depth > 1 && self.cprob > 0.0 && p < self.cprob { 1 } else { depth };
        let ne = empt(a); let mut n = 0u64;
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; }
            for (tile, pt) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let s = a | tile << (4 * i);
                for d in 0..4 { let x = self.t.mv(s, d); if x == s { continue; }
                    if self.lock != 0 && layer + 1 >= self.from && self.broken(x) { continue; }
                    n += self.chance(x, depth - 1, p * pt / ne as f32, layer + 1); } } }
        n
    }
    fn root(&self, b: u64, ply: u32) -> u64 { (0..4).map(|d| { let x = self.t.mv(b, d); if x == b { 0 } else { self.chance(x, ply - 1, 1.0, 1) } }).sum() }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut buf = vec![]; std::fs::File::open(&a[1]).unwrap().read_to_end(&mut buf).unwrap();
    let bs: Vec<u64> = buf.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let ply: u32 = a[2].parse().unwrap(); let cprob: f32 = a[3].parse().unwrap();
    let t = T::new();
    let out: Vec<String> = bs.par_iter().map(|&b| {
        let mut cnt = [0u32; 16]; for i in 0..16 { cnt[((b >> (4 * i)) & 15) as usize] += 1; }
        let distinct = (9..15).all(|v| cnt[v] <= 1);
        let lock: u16 = if distinct { (0..4).filter(|&c| ((b >> (4 * c)) & 15) >= 10).fold(0, |m, c| m | 1 << c) } else { 0 };
        let p0 = C { t: &t, cprob, lock: 0, from: 99 }.root(b, ply);
        let l2 = C { t: &t, cprob, lock, from: 2 }.root(b, ply);
        let l3 = C { t: &t, cprob, lock, from: 3 }.root(b, ply);
        let l2d = C { t: &t, cprob, lock, from: 2 }.root(b, ply + 1);
        format!("{} {} {} {} {} {}", empt(b), lock, p0, l2, l3, l2d)
    }).collect();
    for l in out { println!("{}", l); }
}
