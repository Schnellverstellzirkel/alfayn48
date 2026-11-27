//! Survival search: the largest probability that the player can still make `n` more moves after an afterstate,
//! over all ways of playing (exact expectimax on legal moves, no evaluation function). A board with an empty cell
//! always has a legal move, so an afterstate with e empty cells allows e - 1 more moves for sure and the search
//! stops there. Only the lines that keep the board full are walked, which makes long horizons cheap.
use crate::board::{count_empty, Tables};
use std::collections::HashMap;

pub struct Surv<'a> { pub t: &'a Tables, pub memo: HashMap<(u64, u32), f32>, pub nodes: u64, pub cap: u64 }

impl<'a> Surv<'a> {
    pub fn new(t: &'a Tables) -> Self { Surv { t, memo: HashMap::new(), nodes: 0, cap: u64::MAX } }
    /// probability of making n more moves after afterstate a (a has at least one empty cell)
    pub fn after(&mut self, a: u64, n: u32) -> f32 {
        let e = count_empty(a);
        if n + 1 <= e || n == 0 { return 1.0; }
        if let Some(&v) = self.memo.get(&(a, n)) { return v; }
        // a node budget keeps one call bounded: past it the rest is taken as safe (an upper bound on survival)
        if self.nodes >= self.cap { return 1.0; }
        self.nodes += 1;
        let mut sum = 0.0f64;
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                let s = a | (tile << (4 * i));
                let mut best = 0.0f32;
                for d in 0..4 {
                    let (x, _) = self.t.mv(s, d);
                    if x == s { continue; }
                    let v = self.after(x, n - 1);
                    if v > best { best = v; if v >= 1.0 { break; } }
                }
                sum += p * best as f64;
            }
        }
        let v = (sum / e as f64) as f32;
        self.memo.insert((a, n), v);
        v
    }
    /// per direction: probability of making n more moves after the move (None for an illegal move)
    pub fn moves(&mut self, b: u64, n: u32) -> [Option<f32>; 4] {
        let mut o = [None; 4];
        for d in 0..4 { let (x, _) = self.t.mv(b, d); if x != b { o[d] = Some(self.after(x, n)); } }
        o
    }
}
