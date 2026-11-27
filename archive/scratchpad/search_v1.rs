//! Expectimax over afterstates with a value network at the leaves.
//! value(a, d) = E over the new tile [ max over moves (reward + value(a', d-1)) ], value(a, 0) = V(a), no legal move = 0.
use crate::{board::*, net::Net};
use std::cell::{Cell, RefCell};

pub const CBITS: u32 = 22;
thread_local! {
    // transposition table: full 64-bit afterstate and depth are stored and compared, so a hit is exact
    static CACHE: RefCell<Vec<(u64, u32, f32)>> = RefCell::new(vec![(u64::MAX, 0, 0.0); 1 << CBITS]);
    static PROB: Cell<f32> = Cell::new(1.0);
}
#[derive(Clone, Copy)]
pub struct Search<'a> { pub net: &'a Net, pub t: &'a Tables, pub cache: bool, pub cprob: f32 }

impl<'a> Search<'a> {
    pub fn new(net: &'a Net, t: &'a Tables) -> Self { Search { net, t, cache: true, cprob: 0.0 } }
    /// clear this thread's transposition table (needed when the network changes between calls)
    pub fn clear_cache() { CACHE.with(|c| c.borrow_mut().iter_mut().for_each(|e| *e = (u64::MAX, 0, 0.0))); }
    pub fn chance(&self, a: u64, depth: u32) -> f32 {
        if depth == 0 { return self.net.v(a); }
        // probability pruning (off when cprob = 0): an unlikely branch is searched only one more ply
        let depth = if depth > 1 && self.cprob > 0.0 && PROB.with(|p| p.get()) < self.cprob { 1 } else { depth };
        if !self.cache { return self.chance_raw(a, depth); }
        let h = ((a ^ (depth as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> (64 - CBITS)) as usize;
        if let Some(v) = CACHE.with(|c| { let e = c.borrow()[h]; if e.0 == a && e.1 == depth { Some(e.2) } else { None } }) { return v; }
        let v = self.chance_raw(a, depth);
        CACHE.with(|c| c.borrow_mut()[h] = (a, depth, v));
        v
    }
    fn chance_raw(&self, a: u64, depth: u32) -> f32 {
        let ne = count_empty(a);
        if ne == 0 { return self.net.v(a); }   // cannot happen after a legal move; kept total
        let p0 = PROB.with(|c| c.get());
        let mut sum = 0.0f64;
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                let s = a | (tile << (4 * i));
                PROB.with(|c| c.set(p0 * p as f32 / ne as f32));
                sum += p * self.best(s, depth - 1).map_or(0.0, |(v, _)| v) as f64;
            }
        }
        PROB.with(|c| c.set(p0));
        (sum / ne as f64) as f32
    }
    /// best (reward + value) over the legal moves from board s, searching `depth` more chance layers, and its direction
    pub fn best(&self, s: u64, depth: u32) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None;
        for d in 0..4 {
            let (x, r) = self.t.mv(s, d);
            if x == s { continue; }
            let v = r as f32 + self.chance(x, depth);
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        best
    }
    /// pick a move with `ply` plies of lookahead (ply 1 = greedy on the afterstate value)
    pub fn choose(&self, b: u64, ply: u32) -> Option<(u64, u32, usize)> {
        PROB.with(|c| c.set(1.0));
        self.best(b, ply - 1).map(|(_, d)| { let (x, r) = self.t.mv(b, d); (x, r, d) })
    }
}
