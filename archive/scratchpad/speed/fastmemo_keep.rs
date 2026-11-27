//! fastmemo: an exact per-thread cache of look-ahead values for the rule player (src/bin/rails.rs), 2026-11-17 (speed agent).
//!
//! Why it is exact. The value of a board after a move, n tiles ahead, is a pure function of (board, n) for one player. Inside
//! one move choice the same board is asked many times: a new tile on any open cell of a packed row followed by a slide along
//! that row gives the same board, and two new tiles in different lines commute with slides along those lines. Measured on
//! `--v 13 --ahead 2`: 53% of the leaf calls of one move repeat a board already valued in that move; with --ahead 3: 86%.
//! The cache returns the stored f64 for the same key, so every sum is made of the same numbers in the same order as before:
//! the output is the same byte for byte.
//!
//! The tile sum grows with every new tile, so boards valued for one move never come back for a later move of the same game.
//! The cache is therefore small (one move's worth) and direct-mapped: a newer board overwrites an older one in its slot.
//!
//! Rule of use: one set of player parameters per `tag` (the caller passes the address of its player; a new tag empties the
//! cache). `level` separates values that differ for the same board (tiles ahead, with or without the tile 4).
use std::cell::Cell;

pub const BITS: u32 = 12;
pub const LEVELS: usize = 16;
/// levels: 0 and 1 = leaf value of a board after a move (all tiles, only the tile 2); 2..=7 = value n tiles ahead;
/// G_LEAF = worth of a board after a new tile at the last level (best reply's score, with the discounts); SCORE = the
/// score of a board; G_AHEAD + n = worth of a board after a new tile with n tiles still ahead (n in 2..=5)
pub const G_LEAF: usize = 8;
pub const SCORE: usize = 9;
pub const G_AHEAD: usize = 8;
/// what G_LEAF and G_AHEAD hold for a board with no move left (it adds nothing to the sum)
pub const DEAD: u64 = 0x7FF8_DEAD_0000_0001;
const N: usize = 1 << BITS;

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct E { k: u64, v: f64 }
struct Memo { tag: usize, e: [[E; N]; LEVELS] }

thread_local! { static M: Cell<*mut Memo> = const { Cell::new(std::ptr::null_mut()) }; }

#[cold] #[inline(never)]
fn fresh(tag: usize) -> *mut Memo {
    let p = M.with(|c| c.get());
    let p = if p.is_null() {
        let lay = std::alloc::Layout::new::<Memo>();
        let q = unsafe { std::alloc::alloc_zeroed(lay) } as *mut Memo;
        assert!(!q.is_null());
        M.with(|c| c.set(q)); q
    } else { unsafe { std::ptr::write_bytes(p, 0, 1); } p };
    unsafe { (*p).tag = tag; }
    p
}

#[inline(always)]
fn memo(tag: usize) -> *mut Memo {
    let p = M.with(|c| c.get());
    if p.is_null() || unsafe { (*p).tag } != tag { fresh(tag) } else { p }
}

#[inline(always)]
fn slot(key: u64) -> usize { (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - BITS)) as usize }

/// the stored value of (level, key), if any. The empty board (key 0) is never stored: an empty slot holds key 0.
#[inline(always)]
pub fn get(tag: usize, level: usize, key: u64) -> Option<f64> {
    if level >= LEVELS || key == 0 { return None; }
    let e = unsafe { &(*memo(tag)).e[level][slot(key)] };
    if e.k == key { Some(e.v) } else { None }
}

#[inline(always)]
pub fn put(tag: usize, level: usize, key: u64, val: f64) {
    if level >= LEVELS || key == 0 { return; }
    unsafe { (*memo(tag)).e[level][slot(key)] = E { k: key, v: val }; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stores_and_separates() {
        assert_eq!(get(1, 0, 5), None);
        put(1, 0, 5, 2.5); put(1, 1, 5, 3.5);
        assert_eq!(get(1, 0, 5), Some(2.5)); assert_eq!(get(1, 1, 5), Some(3.5));
        assert_eq!(get(1, 0, 0), None); put(1, 0, 0, 9.0); assert_eq!(get(1, 0, 0), None);
        assert_eq!(get(1, LEVELS, 5), None);
        assert_eq!(get(2, 0, 5), None);   // another player: the cache is emptied
    }
}
