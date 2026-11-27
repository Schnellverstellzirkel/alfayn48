//! survive: the blunder check of the technique book (techniques agent, 2026-11-18).
//!
//! `survival(t, a, n)` is the exact probability that the game is still alive after the next n new tiles, when the board
//! after the player's move is `a` and the player then plays for survival alone. It needs no evaluation: a board with no
//! legal move is 0, anything alive after n tiles is 1. It is cheap because
//!  - a board with an empty cell always has a move, and a new tile takes at most one empty cell, so a board with more
//!    than n empty cells cannot die within n tiles (value 1 without any search);
//!  - the value never exceeds 1, so the search over the moves stops at the first move that reaches 1 (an exact cut);
//!  - the same boards come back many times inside one search (a per-thread cache by board and depth).
//! Use: the network does not see a death that is several moves away on a crowded board (183 of 244 losses of the whole
//! player come after 31744 and neither network sees them coming, speed agent, 2026-11-18). A move whose survival is
//! clearly below the best survival among the legal moves is a blunder whatever its value looks like.
use crate::board::*;
use std::cell::RefCell;

const BITS: u32 = 14;
const LEVELS: usize = 16;
thread_local! { static MEMO: RefCell<Vec<(u64, f32)>> = RefCell::new(vec![(0u64, 0f32); LEVELS << BITS]); }

/// probability of being alive after the next n new tiles from the board `a` (after a move), best play for survival
pub fn survival(t: &Tables, a: Board, n: u32) -> f32 {
    if n < count_empty(a) || n == 0 { return 1.0; }
    // the memo holds levels n < LEVELS only (MATH.md Lemma 138): a call with n >= LEVELS neither reads nor writes it
    let memo = a != 0 && (n as usize) < LEVELS;
    let lv = (n as usize).min(LEVELS - 1); let slot = (lv << BITS) | (a.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - BITS)) as usize;
    if memo { let hit = MEMO.with(|m| { let e = m.borrow()[slot]; if e.0 == a { Some(e.1) } else { None } }); if let Some(v) = hit { return v; } }
    let sp = t.spawned(a); let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let b = a | tile << (4 * i); let (x, _) = t.mv4(&sp, i, tile); let mut best = 0f32;
            for d in 0..4 { if x[d] == b { continue; } let v = survival(t, x[d], n - 1); if v > best { best = v; if best >= 1.0 { break; } } }
            sum += w * best; } }
    let v = if ne == 0 { 0.0 } else { sum / ne as f32 };
    if memo { MEMO.with(|m| m.borrow_mut()[slot] = (a, v)); }
    v
}

/// for the board `b` to move: the survival over n tiles of each legal move (None = the move changes nothing)
pub fn survival_of_moves(t: &Tables, b: Board, n: u32) -> [Option<f32>; 4] {
    let mut o = [None; 4]; for d in 0..4 { let (x, _) = t.mv(b, d); if x != b { o[d] = Some(survival(t, x, n)); } } o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn naive(t: &Tables, a: Board, n: u32) -> f32 { if n == 0 { return 1.0; }
        let (mut sum, mut ne) = (0f32, 0u32);
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
            for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let b = a | tile << (4 * i); let mut best = 0f32;
                for d in 0..4 { let (x, _) = t.mv(b, d); if x != b { best = best.max(naive(t, x, n - 1)); } }
                sum += w * best; } }
        if ne == 0 { 0.0 } else { sum / ne as f32 } }
    #[test] fn same_as_naive() { let t = Tables::new(); let mut rng = Rng(12345); let mut checked = 0; let mut below = 0;
        for g in 0..400 { let mut b = new_game(&mut rng);
            // random play to a crowded board
            for _ in 0..(60 + g % 200) { let ds: Vec<usize> = (0..4).filter(|&d| t.mv(b, d).0 != b).collect(); if ds.is_empty() { break; } let d = ds[(rng.0 >> 33) as usize % ds.len()]; b = spawn(t.mv(b, d).0, &mut rng); }
            for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } for n in 1..4 { let (s, r) = (survival(&t, x, n), naive(&t, x, n)); assert!((s - r).abs() < 1e-5, "board {x:016x} n {n}: {s} against {r}"); checked += 1; if r < 1.0 { below += 1; } } } }
        assert!(checked > 1000 && below > 20, "checked {checked}, below one {below}"); }
}
