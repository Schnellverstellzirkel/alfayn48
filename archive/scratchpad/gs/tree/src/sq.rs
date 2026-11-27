//! The squeeze game: six big tiles locked in cells 0..5 (the top row and the first two cells of the second row),
//! ten free cells with tiles below 2^G. See src/bin/sqtable.rs and MATH.md (Theorem 6, squeeze tables).
//! Two modes share the same state space and the same order of computation:
//! - probability mode (no network): only moves that keep the six locked cells are allowed, the game is won when a
//!   2^G tile is made in the free cells and lost when no allowed move is left. The value is the exact win probability.
//! - score mode (with a network): every move is allowed. A move that keeps the lock and makes no 2^G tile stays in
//!   the table. Any other move leaves the table and is worth its reward plus the network value of its afterstate.
//!   The value is the exact expected score of the best play under those exit values.
use crate::{board::*, net::{Net, syms}};
pub const FREE: [usize; 10] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
pub const BMASK: u64 = 0x00FF_FFFF;
pub struct Tab(pub *mut f32);
unsafe impl Sync for Tab {}
unsafe impl Send for Tab {}
impl Tab { #[inline(always)] pub fn get(&self, i: usize) -> f32 { unsafe { *self.0.add(i) } } #[inline(always)] pub fn set(&self, i: usize, v: f32) { unsafe { *self.0.add(i) = v } } }
pub struct Sq<'a> { pub g: u64, pub block: u64, pub pw: [usize; 10], pub n: usize, pub tab: Tab, pub t: &'a Tables, pub net: Option<&'a Net> }
impl<'a> Sq<'a> {
    /// `top` = exponent of the largest locked tile (the locked tiles are top, top-1, ..., top-5 and G = top-5).
    /// Without a network the locked tiles are placeholders (15..10) and `top` only sets G.
    pub fn new(top: u64, tab: *mut f32, t: &'a Tables, net: Option<&'a Net>) -> Self {
        let g = top - 5; assert!((3..=9).contains(&g));
        let mut pw = [1usize; 10]; for k in 1..10 { pw[k] = pw[k - 1] * g as usize; }
        let hi = if net.is_some() { top } else { 15 };
        let block = (0..6).map(|i| (hi - i) << (4 * i)).sum();
        Sq { g, block, pw, n: pw[9] * g as usize, tab: Tab(tab), t, net }
    }
    #[inline(always)] pub fn index(&self, b: u64) -> usize { let mut i = 0; for k in 0..10 { i += ((b >> (4 * FREE[k])) & 0xF) as usize * self.pw[k]; } i }
    #[inline(always)] pub fn has_goal(&self, b: u64) -> bool { FREE.iter().any(|&c| (b >> (4 * c)) & 0xF >= self.g) }
    /// is this board a state of the table (lock in place, free tiles below 2^G)?
    #[inline(always)] pub fn inside(&self, b: u64) -> bool { (b & BMASK) == self.block && !self.has_goal(b) }
    /// value of an afterstate that is inside the table: the average over the spawns
    #[inline(always)] pub fn after(&self, y: u64) -> f32 {
        let i = self.index(y); let mut v = 0.0f64; let mut ne = 0;
        for k in 0..10 { if (y >> (4 * FREE[k])) & 0xF == 0 { ne += 1; v += 0.9 * self.tab.get(i + self.pw[k]) as f64 + 0.1 * self.tab.get(i + 2 * self.pw[k]) as f64; } }
        (v / ne as f64) as f32
    }
    /// best move of a state: (value, direction or 4 if none, the move stays inside the table)
    #[inline(always)] pub fn best(&self, b: u64) -> (f32, usize, bool) {
        let mut bv = 0.0f32; let mut bd = 4; let mut bi = false;
        for d in 0..4 {
            let (y, r) = self.t.mv(b, d);
            if y == b { continue; }
            let ins = self.inside(y);
            let v = match self.net {
                Some(net) => r as f32 + if ins { self.after(y) } else { net.v(y) },
                None => if ins { self.after(y) } else if (y & BMASK) == self.block { 1.0 } else { continue },
            };
            if bd == 4 || v > bv { bv = v; bd = d; bi = ins; }
        }
        (bv, bd, bi)
    }
    fn rec(&self, k: usize, b: u64, i: usize, r: i64) {
        let top = 1i64 << (self.g - 1);
        if k == 9 {
            // the last cell takes what is left: 0 or one tile below 2^G
            let e = if r == 0 { 0 } else if r >= 2 && r <= top && r & (r - 1) == 0 { r.trailing_zeros() as u64 } else { return };
            let b = b | (e << (4 * FREE[9])); let i = i + e as usize * self.pw[9];
            self.tab.set(i, self.best(b).0);
            return;
        }
        if r > (10 - k) as i64 * top { return; }
        self.rec(k + 1, b, i, r);
        for e in 1..self.g { let v = 1i64 << e; if v > r { break; } self.rec(k + 1, b | (e << (4 * FREE[k])), i + e as usize * self.pw[k], r - v); }
    }
    /// fill the table, from the largest sum of the free tiles down (a spawn raises the sum, a move keeps it)
    pub fn solve(&self) {
        use rayon::prelude::*;
        let gs = self.g as usize;
        let pre: Vec<(u64, usize, i64)> = (0..gs.pow(4)).map(|c| { let mut b = self.block; let mut i = 0; let mut s = 0i64; let mut x = c;
            for k in 0..4 { let e = x % gs; x /= gs; b |= (e as u64) << (4 * FREE[k]); i += e * self.pw[k]; if e > 0 { s += 1 << e; } } (b, i, s) }).collect();
        let t0 = std::time::Instant::now();
        let mut s = 10i64 << (self.g - 1);
        while s >= 0 {
            pre.par_iter().for_each(|&(b, i, ps)| if ps <= s { self.rec(4, b, i, s - ps) });
            if s % 128 == 0 { eprintln!("sum {s} done, {:.0} s", t0.elapsed().as_secs_f64()); }
            s -= 2;
        }
    }
    /// exact value of an afterstate that is inside the table in some orientation
    #[inline(always)] pub fn leaf(&self, a: u64) -> Option<f32> {
        let top = self.block & 0xF;
        if a & 0xF != top && (a >> 12) & 0xF != top && (a >> 48) & 0xF != top && a >> 60 != top { return None; }
        self.orient(a).map(|y| self.after(y))
    }
    /// the orientation of a real board that is inside the table, if there is one
    #[inline(always)] pub fn orient(&self, b: u64) -> Option<u64> { syms(b).into_iter().find(|&y| self.inside(y)) }
}
