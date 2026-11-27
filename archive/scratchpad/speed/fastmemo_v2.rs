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
use std::cell::Cell;

pub const BITS: u32 = 12;
pub const LEVELS: usize = 16;
/// levels used by rails: SCORE = the score of a board; LEAF and LEAF + 1 = value of a board after a move one tile ahead
/// (all tiles, only the tile 2); AHEAD + n = value n tiles ahead (n from 2 to 12; deeper levels are not stored)
pub const SCORE: usize = 0;
pub const LEAF: usize = 1;
pub const AHEAD: usize = 1;
const N: usize = 1 << BITS;

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct E { k: u64, v: f64 }
struct Memo { tag: usize, e: [[E; N]; LEVELS] }

extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
thread_local! { static M: Cell<*mut Memo> = const { Cell::new(std::ptr::null_mut()) }; }

#[cold] #[inline(never)]
fn fresh(tag: usize) -> *mut Memo {
    let p = M.with(|c| c.get());
    let p = if p.is_null() {
        // on a 2 MiB page when the kernel has one (transparent huge pages in madvise mode; G2048_LHUGE=0: plain pages):
        // the levels in use are 64 KB each, 16 pages of 4 KiB, and the first level of the data TLB holds 72 pages
        let len = (std::mem::size_of::<Memo>() + (1 << 21) - 1) & !((1 << 21) - 1);
        let q = unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(len, 1 << 21).unwrap()) } as *mut Memo;
        assert!(!q.is_null());
        if std::env::var("G2048_LHUGE").map_or(true, |v| v != "0") { unsafe { madvise(q as *mut _, len, 14); } }
        unsafe { std::ptr::write_bytes(q as *mut u8, 0, len); }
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
