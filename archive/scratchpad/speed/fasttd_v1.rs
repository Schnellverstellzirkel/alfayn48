//! fasttd: learning games played several new tiles ahead for src/bin/tdlines.rs (speed agent, 2026-11-18, SPEED.md
//! "Ready to merge" item 14). The trainer keeps its tables and its learning rule; only the choice of the move of a
//! learning game comes from here (`View::choose`, applied by runs/speed_apply_tdtiles.py as `--tiles N`).
//!
//! The rule is the one of the trainer's --ahead2, carried N tiles deep. With S_0 not used and, for a board z reached by a
//! move of reward r2: Q_0(z) = r2 + v(z) (with --obj reach: stage + v, no reward), Q_k(z) = r2 + S_k(z) (reach: S_k(z)),
//! S_k(x) = the mean over the empty cells of x (tile 2 only) of max(0, the best Q_{k-1} over the moves of x + tile),
//! and 0 for a board without an empty cell, exactly as --ahead2 computes it (f32, same order of the sums).
//! The move played is the one with the largest reward + S_N(x). N = 1 plays the same games as --ahead2.
//!
//! Cost: a table of the values S_k of one move (the weights change between two moves, so it is emptied at every move),
//! and for the last level the reads shared between the boards of one afterstate.
use crate::board::*;

/// what the look-ahead reads of the trainer's network. The weights are shared between the threads and change while
/// they are read (as in the trainer itself).
pub struct View<'a> { pub w: *const f32, pub lcan: &'a [u32], pub scan: &'a [u32], pub squares: bool, pub stages: &'a [u32], pub per: usize, pub reach: bool }
unsafe impl<'a> Send for View<'a> {}
unsafe impl<'a> Sync for View<'a> {}

/// the values S_k(board) of the move being chosen: direct mapped, one stamp per move
pub struct Memo { e: Vec<(u64, u32, f32)>, stamp: u32, pub asked: u64, pub hits: u64 }
const MB: u32 = 14;
impl Memo {
    pub fn new() -> Memo { Memo { e: vec![(0, 0, 0.0); 1 << MB], stamp: 1, asked: 0, hits: 0 } }
    #[inline(always)] fn slot(x: u64, k: usize) -> usize { ((x ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xD6E8_FEB8_6659_FD93) >> (64 - MB)) as usize }
    /// a new move: nothing kept (the stamp of an entry holds the move and the level k in its low 3 bits)
    #[inline(always)] fn next(&mut self) { self.stamp = self.stamp.wrapping_add(8); if self.stamp < 8 { self.e.iter_mut().for_each(|x| *x = (0, 0, 0.0)); self.stamp = 8; } }
}

impl<'a> View<'a> {
    #[inline(always)] fn at(&self, i: usize) -> f32 { unsafe { *self.w.add(i) } }
    #[inline(always)] fn stage(&self, b: Board) -> usize { if self.stages.is_empty() { 0 } else { let m = max_exp(b); self.stages.iter().filter(|&&s| m >= s).count() } }
    /// the value of a board: the same reads in the same order as `Net::v` of the trainer
    #[inline(always)] pub fn v(&self, b: Board) -> f32 { let base = self.stage(b) * self.per; let tb = transpose(b); let mut s = 0f32;
        for r in 0..4 { s += self.at(base + self.lcan[((b >> (16 * r)) & 0xFFFF) as usize] as usize); }
        for r in 0..4 { s += self.at(base + self.lcan[((tb >> (16 * r)) & 0xFFFF) as usize] as usize); }
        if self.squares { for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((b >> sh) & 0xFF) | (((b >> (sh + 16)) & 0xFF) << 8); s += self.at(base + 65536 + self.scan[i as usize] as usize); } } }
        s }
    #[inline(always)] fn w_of(&self, b: Board) -> f32 { if self.reach { self.stage(b) as f32 + self.v(b) } else { self.v(b) } }
    /// S_k(x), k >= 1
    fn s(&self, t: &Tables, x: Board, k: usize, memo: &mut Memo) -> f32 {
        let (h, st) = (Memo::slot(x, k), memo.stamp | k as u32);
        if k >= 2 { memo.asked += 1; let e = memo.e[h]; if e.0 == x && e.1 == st { memo.hits += 1; return e.2; } }
        let (mut sum, mut ne) = (0f32, 0u32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } ne += 1; let y = x | 1u64 << (4 * i); let mut m = 0f32;   // a dead board: nothing more to come
            for d2 in 0..4 { let (z, r2) = t.mv(y, d2); if z != y {
                let q = if k == 1 { if self.reach { self.w_of(z) } else { r2 as f32 + self.v(z) } } else { (if self.reach { 0.0 } else { r2 as f32 }) + self.s(t, z, k - 1, memo) };
                if q > m { m = q; } } }
            sum += m; }
        let v = sum / ne.max(1) as f32;
        if k >= 2 { memo.e[h] = (x, st, v); }
        v }
    /// the move to play from `b`, N tiles ahead (N >= 1): (board after it, reward, reward + value of that board), as
    /// `Net::choose` of the trainer returns it
    pub fn choose(&self, t: &Tables, b: Board, n: usize, memo: &mut Memo) -> Option<(Board, u32, f32)> {
        assert!(n >= 1 && n < 8); memo.next(); let mut best: Option<(Board, u32, f32, f32)> = None;
        for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let r = if self.reach { 0 } else { r }; let v1 = r as f32 + self.w_of(x);
            let key = r as f32 + self.s(t, x, n, memo);
            if best.map_or(true, |e| key > e.3) { best = Some((x, r, v1, key)); } }
        best.map(|e| (e.0, e.1, e.2)) }
}
