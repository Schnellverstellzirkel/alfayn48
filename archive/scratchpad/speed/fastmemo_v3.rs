//! fastmemo: an exact per-thread cache of look-ahead values for the rule player (src/bin/rails.rs), 2026-11-17 (speed agent).
//!
//! Why it is exact. The value of a board after a move, n tiles ahead, is a pure function of (board, n) for one player. Inside
//! one move choice the same board is asked many times: a new tile on any open cell of a packed row followed by a slide along
//! that row gives the same board, and two new tiles in different lines commute with slides along those lines. Measured on
//! `--v 13 --ahead 2`: 53% of the leaf calls of one move repeat a board already valued in that move; with --ahead 3: 86%.
//! The cache returns the stored f64 for the same key, so every sum is made of the same numbers in the same order as before:
//! the output is the same byte for byte.
//!
//! The tile sum grows by 2 or 4 with every new tile, so the boards valued for one move are almost never asked again for a
//! later move. The cache is therefore small (one move's worth) and direct-mapped: a newer board overwrites an older one in
//! its slot. A stored value is right whenever it is found, whatever its age: it is the value of that board for that player.
//!
//! Rule of use: one set of player parameters per `tag` (the caller passes the address of its player; a new tag empties the
//! cache). `level` separates values that differ for the same board (the score, one tile ahead with or without the tile 4,
//! n tiles ahead). A program that changes the parameters of a live player must call `clear()`; no tool does that today.
//!
//! Measured (2026-11-17, `rails 100 9 --v 13 --ahead 2 --w11 0 --margin 1000`): 1.690e9 instructions per game without the
//! cache, 0.414e9 with it. Table size: 2^9 slots per level 0.438e9, 2^10 0.425e9, 2^12 0.414e9, 2^14 0.410e9 (and more
//! cycles: the tables leave the L1 and crowd the L2). 2^12 is kept.
//!
//! 2026-11-18: from 5 tiles ahead on (a level AHEAD + 5 or more is asked) the thread uses 2^14 slots per level. The
//! levels above the leaf then hold many more boards than 4,096. Measured on version 30, 2 games at 5 tiles: 3.512e11
//! instructions with 2^12, 3.234e11 with 2^14, 3.092e11 with 2^16; CPU time 42.1, 39.1, 39.2 s. At 3 and 4 tiles 2^12
//! stays (2^14 costs 5% more time at 3 tiles and gains 1% at 4). The switch needs no emptying: a value found under its
//! full key is right at any size.
use std::cell::Cell;

pub const BITS: u32 = 12;
/// slots per level (as a power of two) once a search 5 tiles deep or deeper has been seen on this thread
pub const BIG: u32 = 14;
pub const LEVELS: usize = 16;
/// levels used by rails: SCORE = the score of a board; LEAF and LEAF + 1 = value of a board after a move one tile ahead
/// (all tiles, only the tile 2); AHEAD + n = value n tiles ahead (n from 2 to 12; deeper levels are not stored)
pub const SCORE: usize = 0;
pub const LEAF: usize = 1;
pub const AHEAD: usize = 1;
const N: usize = 1 << BIG;

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct E { k: u64, v: f64 }
struct Memo { tag: usize, shift: u32, e: [[E; N]; LEVELS] }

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
    unsafe { (*p).tag = tag; (*p).shift = 64 - BITS; }
    p
}

#[inline(always)]
fn memo(tag: usize) -> *mut Memo {
    let p = M.with(|c| c.get());
    if p.is_null() || unsafe { (*p).tag } != tag { fresh(tag) } else { p }
}

/// the slot of (level, key) at the size in use on this thread; a level of 5 tiles ahead or more switches the thread to the
/// large size for good. The caller has checked level < LEVELS; the slot is under 2^BIG by the shift.
#[inline(always)]
fn at(p: *mut Memo, level: usize, key: u64) -> *mut E { unsafe {
    if level >= AHEAD + 5 && (*p).shift != 64 - BIG { (*p).shift = 64 - BIG; }
    let s = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (*p).shift) as usize;
    (std::ptr::addr_of_mut!((*p).e) as *mut E).add(level * N + s) } }

/// the stored value of (level, key), if any. The empty board (key 0) is never stored: an empty slot holds key 0.
#[inline(always)]
pub fn get(tag: usize, level: usize, key: u64) -> Option<f64> {
    if level >= LEVELS || key == 0 { return None; }
    let e = unsafe { &*at(memo(tag), level, key) };
    if e.k == key { Some(e.v) } else { None }
}

#[inline(always)]
pub fn put(tag: usize, level: usize, key: u64, val: f64) {
    if level >= LEVELS || key == 0 { return; }
    unsafe { *at(memo(tag), level, key) = E { k: key, v: val }; }
}

/// the value of (level, key): the stored one, or `f()` computed now and stored. `f` may call `cached` again (the look-ahead
/// is recursive): no reference into the cache is held while `f` runs.
#[inline(always)]
pub fn cached(tag: usize, level: usize, key: u64, f: impl FnOnce() -> f64) -> f64 {
    if let Some(v) = get(tag, level, key) { return v; }
    let v = f(); put(tag, level, key, v); v
}

/// empty this thread's cache (needed only if the parameters of a live player change, which no tool does today)
pub fn clear() { let p = M.with(|c| c.get()); if !p.is_null() { unsafe { std::ptr::write_bytes(p, 0, 1); } } }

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
