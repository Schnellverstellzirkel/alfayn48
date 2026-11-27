//! Reader of a sliding squeeze policy file written by src/bin/sq3l.rs (`policy FILE`).
//! The game: the top row holds four fixed tiles, two walls (exponents wa, wb) sit in the second row, the other ten
//! cells hold tiles below 2^G. Layout of the file: layers in rising half-sum of the ten cells, 2 bits per state,
//! index in a layer = placement * count(half-sum) + rank (MATH.md, Lemma 26).
use crate::net::syms;
use std::os::unix::fs::FileExt;
#[inline(always)] fn nib(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
pub struct SlidePol { pub g: u64, pub top: u64, pub wa: u64, pub wb: u64, cnt0: Vec<usize>, pre: Vec<u32>, nr: usize,
    freep: Vec<[usize; 10]>, pidx: [[usize; 4]; 4], off: Vec<u64>, file: std::fs::File, voff: Vec<u64>, vals: Option<std::fs::File> }
impl SlidePol {
    pub fn new(g: u64, toprow: [u64; 4], wa: u64, wb: u64, path: &str) -> Self {
        let gs = g as usize; let smax = 10usize << (g - 1); let nr = smax / 2 + 4;
        let val = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
        let mut cnt = vec![vec![0u64; nr]; 11]; cnt[10][0] = 1;
        for k in (0..10).rev() { for r in 0..nr { let mut c = 0; for e in 0..gs { if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } cnt[k][r] = c; } }
        let mut pre = vec![0u32; 10 * nr * 16];
        for k in 0..10 { for r in 0..nr { let mut c = 0u64; for e in 0..gs { pre[(k * nr + r) * 16 + e] = c as u32; if val(e) <= r { c += cnt[k + 1][r - val(e)]; } } } }
        let top = toprow[0] | toprow[1] << 4 | toprow[2] << 8 | toprow[3] << 12;
        let mut order = vec![(0usize, 1usize)]; for a in 0..4 { for b in 0..4 { if a != b && (a, b) != (0, 1) { order.push((a, b)); } } }
        let mut freep = vec![]; let mut pidx = [[99usize; 4]; 4];
        for (p, &(a, b)) in order.iter().enumerate() {
            pidx[a][b] = p;
            let mut f = [0usize; 10]; let mut k = 0; for c in 4..16 { if c != 4 + a && c != 4 + b { f[k] = c; k += 1; } } freep.push(f);
        }
        let hmax = smax / 2; let cnt0: Vec<usize> = cnt[0].iter().map(|&c| c as usize).collect();
        let mut off = vec![0u64; hmax + 2]; for h in 0..=hmax { off[h + 1] = off[h] + ((12 * cnt0[h] + 3) / 4) as u64; }
        let file = std::fs::File::open(path).unwrap();
        assert_eq!(file.metadata().unwrap().len(), off[hmax + 1], "policy file size does not fit G = {g}");
        let mut voff = vec![0u64; hmax + 2]; for h in 0..=hmax { voff[h + 1] = voff[h] + (12 * cnt0[h]) as u64; }
        SlidePol { g, top, wa, wb, cnt0, pre, nr, freep, pidx, off, file, voff, vals: None }
    }
    /// attach the values file of the same game (`values FILE` of src/bin/sq3l.rs, 1 byte per state)
    pub fn with_values(mut self, path: &str) -> Self {
        let f = std::fs::File::open(path).unwrap();
        assert_eq!(f.metadata().unwrap().len(), *self.voff.last().unwrap(), "values file size does not fit G = {}", self.g);
        self.vals = Some(f); self
    }
    pub fn has_values(&self) -> bool { self.vals.is_some() }
    /// (half-sum, index inside the layer) of a state
    #[inline(always)] fn index_at(&self, y: u64, wa: u64, wb: u64) -> Option<(usize, usize)> {
        let p = self.place_at(y, wa, wb)?; let f = &self.freep[p];
        let hs: usize = f.iter().map(|&c| { let e = nib(y, c); if e == 0 { 0 } else { 1usize << (e - 1) } }).sum();
        let mut r = hs; let mut acc = 0usize;
        for k in 0..10 { let e = nib(y, f[k]) as usize; acc += self.pre[(k * self.nr + r) * 16 + e] as usize; if e > 0 { r -= 1 << (e - 1); } }
        Some((hs, p * self.cnt0[hs] + acc))
    }
    /// value of a state (the player is to move), from the values file
    pub fn value_at(&self, y: u64, wa: u64, wb: u64) -> Option<f32> {
        let (hs, i) = self.index_at(y, wa, wb)?; let mut byte = [0u8; 1];
        self.vals.as_ref()?.read_exact_at(&mut byte, self.voff[hs] + i as u64).unwrap();
        Some(byte[0] as f32 / 255.0)
    }
    /// value of an afterstate that is a state of the game with no goal tile: the average over the spawns
    pub fn after_at(&self, z: u64, wa: u64, wb: u64) -> Option<f32> {
        self.place_at(z, wa, wb)?; let mut v = 0.0f32; let mut ne = 0;
        for c in 4..16 { if nib(z, c) == 0 { ne += 1; v += 0.9 * self.value_at(z | 1 << (4 * c), wa, wb)? + 0.1 * self.value_at(z | 2 << (4 * c), wa, wb)?; } }
        if ne == 0 { None } else { Some(v / ne as f32) }
    }
    /// placement of the walls if the board is a state of the game (top row in place, both walls in the second row, the rest below 2^G)
    #[inline(always)] pub fn place(&self, y: u64) -> Option<usize> { if y & 0xFFFF != self.top { return None; } self.place_at(y, self.wa, self.wb) }
    /// the same for any frame: walls with exponents wa and wb in the second row, the ten other cells below 2^G.
    /// The caller checks the top row (four different tiles, all different from the walls). The table does not depend
    /// on the six frozen tiles (MATH.md, Proposition 21).
    #[inline(always)] pub fn place_at(&self, y: u64, wa: u64, wb: u64) -> Option<usize> {
        let (mut a, mut b) = (9, 9); for c in 0..4 { let e = nib(y, 4 + c); if e == wa && a == 9 { a = c; } else if e == wb && b == 9 { b = c; } }
        if a == 9 || b == 9 { return None; }
        let p = self.pidx[a][b];
        if self.freep[p].iter().any(|&c| nib(y, c) >= self.g) { return None; }
        Some(p)
    }
    /// a goal tile sits where six moves, legal whatever spawns, merge it up the chain into the next top tile
    /// (MATH.md, Proposition 29). Same test as `safe_goal` of src/bin/sq3l.rs.
    pub fn safe_goal(&self, y: u64) -> bool { safe_goal(y, self.top, self.wa, self.wb, self.g) }
    /// the orientation of a real board that is a state of the game, if there is one
    pub fn orient(&self, b: u64) -> Option<u64> { syms(b).into_iter().find(|&y| self.place(y).is_some()) }
    /// the stored move of a state (direction 0..3 of Tables::mv on the oriented board)
    pub fn lookup(&self, y: u64) -> Option<usize> { if y & 0xFFFF != self.top { return None; } self.lookup_at(y, self.wa, self.wb) }
    pub fn lookup_at(&self, y: u64, wa: u64, wb: u64) -> Option<usize> {
        let (hs, i) = self.index_at(y, wa, wb)?; let mut byte = [0u8; 1];
        self.file.read_exact_at(&mut byte, self.off[hs] + (i / 4) as u64).unwrap();
        Some(((byte[0] >> (2 * (i % 4))) & 3) as usize)
    }
}
/// exponent of the largest tile that the move b -> y made (0 if no merge)
pub fn biggest_merge(b: u64, y: u64) -> u64 {
    let cnt = |x: u64, e: u64| (0..16).filter(|&c| nib(x, c) == e).count();
    (1..=15u64).rev().find(|&e| cnt(y, e) > cnt(b, e)).unwrap_or(0)
}
/// directions of Tables::mv as (left, right, up), found by moving one tile
pub fn dirs(t: &crate::board::Tables) -> (usize, usize, usize) {
    let b = 1u64 << 20; let f = |c: usize| (0..4).find(|&d| t.mv(b, d).0 == 1u64 << (4 * c)).unwrap();
    (f(4), f(7), f(1))
}
/// step k = 0..5 of the forced collapse after a safe goal (oriented board): (afterstate, exponent made)
pub fn collapse_move(t: &crate::board::Tables, y: u64, k: u64, wb: u64, g: u64) -> (u64, u64) {
    let (l, r, u) = dirs(t); let n = |c: usize| nib(y, c);
    let below = (n(7) == wb && n(11) == g) || (n(6) == wb && n(10) == g);
    let row = (5..8).filter(|&c| n(c) == g).count() == 2;
    let d = match k { 0 => if below && !row { u } else { r }, 1 => r, 2 => u, _ => l };
    let z = t.mv(y, d).0; (z, biggest_merge(y, z))
}
/// see `SlidePol::safe_goal`; `top` = the four top row nibbles
pub fn safe_goal(y: u64, top: u64, a: u64, b: u64, g: u64) -> bool {
    let n = |c: usize| nib(y, c);
    y & 0xFFFF == top && ((n(5) == a && n(6) == b && n(7) == g) || (n(5) == a && n(6) == g && n(7) == b) || (n(6) == a && n(7) == b && n(11) == g)
        || (n(7) == a && n(6) == b && (n(5) == g || n(10) == g)) || (n(7) == a && n(5) == b && n(6) == g))
}
/// The two-wall frame of a real board, if it has one: (oriented board, exponent of wall A, exponent of wall B).
/// The top row holds four tiles in falling order, the two largest other tiles are different, smaller than the top row
/// and in the second row, and the ten other cells are below the smaller wall. It is a state of the sliding squeeze
/// with G = the exponent of B.
pub fn frame(b: u64) -> Option<(u64, u64, u64)> {
    for y in syms(b) {
        if !(0..3).all(|i| nib(y, i) > nib(y, i + 1)) { continue; }
        let (mut ea, mut eb, mut ec) = (0, 0, 0);
        for c in 4..16 { let e = nib(y, c); if e > ea { ec = eb; eb = ea; ea = e; } else if e > eb { ec = eb; eb = e; } else if e > ec { ec = e; } }
        if ea < nib(y, 3) && ea > eb && eb > ec && (4..8).any(|c| nib(y, c) == ea) && (4..8).any(|c| nib(y, c) == eb) { return Some((y, ea, eb)); }
    }
    None
}
