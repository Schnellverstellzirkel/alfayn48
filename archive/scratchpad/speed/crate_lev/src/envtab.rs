//! envtab: a read-only index from a board to its position in a slice of boards.
//!
//! One linear probing table, 12 bytes per slot (u64 board, u32 index), load 0.6, so 20 bytes per board. The hash is
//! a bijection of the 64 bits (multiply, xor-shift, multiply) and the slot is the high part of hash * slots, so the
//! table needs no power-of-two size. Board 0 is the empty slot: a layer never holds it. The memory is aligned to
//! 2 MiB and marked MADV_HUGEPAGE before the first touch (`net::advise_huge`, G2048_HUGE=0 turns it off).
//!
//! `find` is one probe. `find_batch` computes the slots of 16 boards, prefetches them, and probes the group before
//! while the lines of the next group travel. Measured in `aggbench` (2026-11-13): 41 ns per lookup in a set
//! of 1e8 random keys against 1188 ns for a binary search, both with huge pages.
//!
//! On real envelope layers (`envtabbench`, 2026-11-13, layers of 3.1 to 3.4 million boards, the lookups of the solve,
//! one busy core): binary search 94 ns per lookup, `EnvTab::find` 61, `EnvTab::find_batch` 41, `EnvDir::find` with
//! 32 prefix bits 45, `EnvDir::find_batch` 41. `EnvDir` costs 1.5 bytes per board where `EnvTab` costs 20, so
//! `EnvDir` is the one the solver should use. `EnvRows` (60 ns) and `EnvFilter` in front of `EnvDir` (63 ns) lost.
//! They stay here for the bench only.
//!
//! The build is parallel without locks: the slots are cut in one region per thread, a thread inserts the boards whose
//! home slot is in its region and never writes outside it. A board whose probe run reaches the end of its region is
//! put aside and inserted after the parallel part. Linear probing stays valid in any insertion order.
use rayon::prelude::*;
use std::alloc::{alloc, dealloc, Layout};

/// the index returned for a board that is not in the table
pub const ABSENT: u32 = u32::MAX;
const SLOT: usize = 12;
const GROUP: usize = 16;

pub struct EnvTab { p: *mut u8, slots: usize, keys: usize, lay: Layout }
unsafe impl Send for EnvTab {}
unsafe impl Sync for EnvTab {}
impl Drop for EnvTab { fn drop(&mut self) { unsafe { dealloc(self.p, self.lay) } } }

#[inline(always)] fn hash(k: u64) -> u64 { let x = k.wrapping_mul(0x9E37_79B9_7F4A_7C15); (x ^ (x >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93) }

impl EnvTab {
    /// Index of `boards`: `find(boards[k]) == Some(k)`. The boards must be distinct and none may be 0.
    /// Uses the threads of the current rayon pool.
    pub fn build(boards: &[u64]) -> EnvTab { Self::build_load(boards, 60) }
    /// The same with another load, in percent (10 to 90). A lower load gives shorter probe runs and a larger table.
    pub fn build_load(boards: &[u64], load_percent: usize) -> EnvTab {
        assert!(boards.len() < ABSENT as usize, "envtab: more than 2^32 - 2 boards in one layer");
        assert!((10..=90).contains(&load_percent));
        let slots = boards.len() * 100 / load_percent + 2;
        let bytes = slots * SLOT + 64;
        let lay = Layout::from_size_align(bytes, if bytes >= 2 << 20 { 2 << 20 } else { 64 }).unwrap();
        let p = unsafe { alloc(lay) }; assert!(!p.is_null(), "envtab: out of memory");
        crate::net::advise_huge(p, bytes);
        unsafe { std::slice::from_raw_parts_mut(p, bytes) }.par_chunks_mut(2 << 20).for_each(|c| c.fill(0));
        let t = EnvTab { p, slots, keys: boards.len(), lay };
        let regions = if boards.len() < 1 << 15 { 1 } else { rayon::current_num_threads().max(1) };
        let rs = slots.div_ceil(regions);
        let tr = &t;
        let late: Vec<Vec<u32>> = (0..regions).into_par_iter().map(|r| {
            let (lo, hi) = (r * rs, ((r + 1) * rs).min(tr.slots));
            let (mut late, mut gi, mut gs, mut n) = (Vec::new(), [0u32; GROUP], [0usize; GROUP], 0);
            for (i, &b) in boards.iter().enumerate() {
                assert!(b != 0, "envtab: board 0 in a layer");
                let s = tr.home(b);
                if s < lo || s >= hi { continue; }
                tr.prefetch(s); gi[n] = i as u32; gs[n] = s; n += 1;
                if n == GROUP { for j in 0..n { if !unsafe { tr.put(gs[j], hi, boards[gi[j] as usize], gi[j]) } { late.push(gi[j]); } } n = 0; }
            }
            for j in 0..n { if !unsafe { tr.put(gs[j], hi, boards[gi[j] as usize], gi[j]) } { late.push(gi[j]); } }
            late
        }).collect();
        for l in late { for i in l { let b = boards[i as usize]; let mut s = t.home(b);
            while !unsafe { t.put(s, t.slots, b, i) } { s = 0; } } }
        t
    }
    /// number of boards
    pub fn len(&self) -> usize { self.keys }
    pub fn is_empty(&self) -> bool { self.keys == 0 }
    /// bytes of the table
    pub fn bytes(&self) -> usize { self.slots * SLOT }

    #[inline(always)] fn home(&self, b: u64) -> usize { ((hash(b) as u128 * self.slots as u128) >> 64) as usize }
    #[inline(always)] fn prefetch(&self, s: usize) {
        #[cfg(target_arch = "x86_64")]
        unsafe { use std::arch::x86_64::{_mm_prefetch, _MM_HINT_T0}; let q = self.p.add(s * SLOT);
            _mm_prefetch(q as *const i8, _MM_HINT_T0); _mm_prefetch(q.add(SLOT - 1) as *const i8, _MM_HINT_T0); }
        #[cfg(not(target_arch = "x86_64"))]
        let _ = s;
    }
    /// writes (b, i) in the first empty slot of s..end. false: no empty slot before `end`.
    #[inline(always)] unsafe fn put(&self, mut s: usize, end: usize, b: u64, i: u32) -> bool {
        while s < end { let q = self.p.add(s * SLOT);
            if (q as *const u64).read_unaligned() == 0 { (q as *mut u64).write_unaligned(b); (q.add(8) as *mut u32).write_unaligned(i); return true; }
            s += 1; }
        false
    }
    #[inline(always)] unsafe fn probe(&self, mut s: usize, b: u64) -> u32 {
        loop { let q = self.p.add(s * SLOT); let k = (q as *const u64).read_unaligned();
            if k == 0 { return ABSENT; }
            if k == b { return (q.add(8) as *const u32).read_unaligned(); }
            s += 1; if s == self.slots { s = 0; } }
    }
    /// the index of the board, or ABSENT
    #[inline(always)] pub fn find_idx(&self, b: u64) -> u32 { unsafe { self.probe(self.home(b), b) } }
    /// the index of the board
    #[inline(always)] pub fn find(&self, b: u64) -> Option<u32> { let r = self.find_idx(b); if r == ABSENT { None } else { Some(r) } }
    /// out[j] = index of keys[j], or ABSENT. Prefetches in groups of 16, one group ahead of the probes.
    #[inline] pub fn find_batch(&self, keys: &[u64], out: &mut [u32]) {
        let n = keys.len(); assert!(out.len() >= n);
        let mut hs = [[0usize; GROUP]; 2];
        let stage = |h: &mut [usize; GROUP], ks: &[u64]| for (j, &k) in ks.iter().enumerate() { h[j] = self.home(k); self.prefetch(h[j]); };
        if n > 0 { stage(&mut hs[0], &keys[..n.min(GROUP)]); }
        let (mut g, mut at) = (0usize, 0usize);
        while at < n {
            let end = (at + GROUP).min(n);
            if end < n { stage(&mut hs[(g + 1) & 1], &keys[end..(end + GROUP).min(n)]); }
            for j in at..end { out[j] = unsafe { self.probe(hs[g & 1][j - at], keys[j]) }; }
            at = end; g += 1;
        }
    }
}

/// EnvDir: a directory of the board prefixes of a sorted slice. Real layers are clustered: many boards share their
/// high bits, and the lookups of the solve stay close to each other in board order. A hash of the whole board throws
/// this away (every lookup is a cache miss). EnvDir keeps it: a small hash table (an `EnvTab`) maps the high
/// `prefix_bits` of a board to the run of boards with that prefix, and a binary search of the run finds the board.
/// The directory costs 24 bytes per distinct prefix, not per board, and the boards stay in their sorted slice.
pub struct EnvDir { dir: EnvTab, starts: Vec<u32>, shift: u32, n: usize }

impl EnvDir {
    /// `boards` must be sorted and distinct. `prefix_bits` in 8..=60.
    pub fn build(boards: &[u64], prefix_bits: u32) -> EnvDir { Self::build_load(boards, prefix_bits, 60) }
    /// The same with another load of the prefix table, in percent.
    pub fn build_load(boards: &[u64], prefix_bits: u32, load_percent: usize) -> EnvDir {
        assert!(boards.len() < ABSENT as usize && (8..=60).contains(&prefix_bits));
        let shift = 64 - prefix_bits;
        let (mut keys, mut starts) = (Vec::new(), Vec::new());
        for (i, &b) in boards.iter().enumerate() { if i == 0 || (b >> shift) != (boards[i - 1] >> shift) { keys.push((b >> shift) + 1); starts.push(i as u32); } }
        starts.push(boards.len() as u32);
        EnvDir { dir: EnvTab::build_load(&keys, load_percent), starts, shift, n: boards.len() }
    }
    /// number of distinct prefixes
    pub fn prefixes(&self) -> usize { self.starts.len() - 1 }
    /// bytes of the directory
    pub fn bytes(&self) -> usize { self.dir.bytes() + 4 * self.starts.len() }
    #[inline(always)] fn run(&self, r: u32) -> (usize, usize) { unsafe { (*self.starts.get_unchecked(r as usize) as usize, *self.starts.get_unchecked(r as usize + 1) as usize) } }
    /// the last board <= b of boards[lo..hi] is b: its index. The run is not empty and lies inside `boards`.
    #[inline(always)] unsafe fn search(boards: &[u64], lo: usize, hi: usize, b: u64) -> u32 {
        let (mut base, mut len) = (lo, hi - lo);
        while len > 1 { let half = len / 2; if *boards.get_unchecked(base + half) <= b { base += half; } len -= half; }
        if *boards.get_unchecked(base) == b { base as u32 } else { ABSENT }
    }
    /// the index of `b` in `boards` (the slice given to `build`), or ABSENT
    #[inline(always)] pub fn find_idx(&self, boards: &[u64], b: u64) -> u32 {
        assert!(boards.len() == self.n);
        let r = self.dir.find_idx((b >> self.shift) + 1); if r == ABSENT { return ABSENT; }
        let (lo, hi) = self.run(r); unsafe { Self::search(boards, lo, hi, b) }
    }
    #[inline(always)] pub fn find(&self, boards: &[u64], b: u64) -> Option<u32> { let r = self.find_idx(boards, b); if r == ABSENT { None } else { Some(r) } }
    /// out[j] = index of keys[j] in `boards`, or ABSENT. Groups of 16: the directory slots are prefetched, then the
    /// middle of each run, then the runs are searched.
    #[inline] pub fn find_batch(&self, boards: &[u64], keys: &[u64], out: &mut [u32]) {
        assert!(boards.len() == self.n && out.len() >= keys.len());
        let (mut h, mut lo, mut hi) = ([0usize; GROUP], [0usize; GROUP], [0usize; GROUP]);
        for (ks, os) in keys.chunks(GROUP).zip(out.chunks_mut(GROUP)) {
            for (j, &k) in ks.iter().enumerate() { h[j] = self.dir.home((k >> self.shift) + 1); self.dir.prefetch(h[j]); }
            for (j, &k) in ks.iter().enumerate() { let r = unsafe { self.dir.probe(h[j], (k >> self.shift) + 1) };
                if r == ABSENT { lo[j] = usize::MAX; } else { let (a, e) = self.run(r); lo[j] = a; hi[j] = e;
                    #[cfg(target_arch = "x86_64")]
                    unsafe { use std::arch::x86_64::{_mm_prefetch, _MM_HINT_T0}; _mm_prefetch(boards.as_ptr().add(a + (e - a) / 2) as *const i8, _MM_HINT_T0); } } }
            for (j, &k) in ks.iter().enumerate() { os[j] = if lo[j] == usize::MAX { ABSENT } else { unsafe { Self::search(boards, lo[j], hi[j], k) } }; }
        }
    }
}

/// EnvRows: the same idea as EnvDir without any hashing, so that the directory itself is read in board order.
/// A board is four rows of 16 bits. Level 1 is an array indexed by the top row. It gives the block of the distinct
/// (top row, second row) pairs with that top row. Level 2 is a binary search of the second row in that block (an
/// array of u16). It gives the run of boards with these two rows, and a binary search of the run finds the board.
/// Lookups of boards that share their top rows read the same few cache lines. 256 KiB for level 1, then 6 bytes per
/// distinct pair of rows.
pub struct EnvRows { top: Vec<u32>, mid: Vec<u16>, starts: Vec<u32>, n: usize }

impl EnvRows {
    /// `boards` must be sorted and distinct.
    pub fn build(boards: &[u64]) -> EnvRows {
        assert!(boards.len() < ABSENT as usize);
        let (mut top, mut mid, mut starts) = (vec![0u32; 65537], Vec::new(), Vec::new());
        for (i, &b) in boards.iter().enumerate() { if i == 0 || (b >> 32) != (boards[i - 1] >> 32) { mid.push((b >> 32) as u16); starts.push(i as u32); top[(b >> 48) as usize + 1] += 1; } }
        starts.push(boards.len() as u32);
        for t in 0..65536 { top[t + 1] += top[t]; }
        EnvRows { top, mid, starts, n: boards.len() }
    }
    /// number of distinct pairs of top rows
    pub fn prefixes(&self) -> usize { self.mid.len() }
    /// bytes of the directory
    pub fn bytes(&self) -> usize { 4 * self.top.len() + 2 * self.mid.len() + 4 * self.starts.len() }
    /// the index of `b` in `boards` (the slice given to `build`), or ABSENT
    #[inline(always)] pub fn find_idx(&self, boards: &[u64], b: u64) -> u32 {
        assert!(boards.len() == self.n);
        unsafe {
            let t = (b >> 48) as usize; let (lo, hi) = (*self.top.get_unchecked(t) as usize, *self.top.get_unchecked(t + 1) as usize);
            if lo == hi { return ABSENT; }
            let key = (b >> 32) as u16; let (mut base, mut len) = (lo, hi - lo);
            while len > 1 { let half = len / 2; if *self.mid.get_unchecked(base + half) <= key { base += half; } len -= half; }
            if *self.mid.get_unchecked(base) != key { return ABSENT; }
            EnvDir::search(boards, *self.starts.get_unchecked(base) as usize, *self.starts.get_unchecked(base + 1) as usize, b)
        }
    }
    #[inline(always)] pub fn find(&self, boards: &[u64], b: u64) -> Option<u32> { let r = self.find_idx(boards, b); if r == ABSENT { None } else { Some(r) } }
}

/// EnvFilter: a blocked Bloom filter in front of a directory. In the solve most successors are not in the envelope.
/// One 64-bit word per board hash, 4 bits per board: a lookup of an absent board reads one word and stops there,
/// except for the false positives.
pub struct EnvFilter { w: Vec<u64> }

impl EnvFilter {
    pub fn build(boards: &[u64], bits_per_board: usize) -> EnvFilter {
        let mut w = vec![0u64; (boards.len() * bits_per_board / 64).max(1)]; let n = w.len();
        for &b in boards { let h = hash(b); w[((h as u128 * n as u128) >> 64) as usize] |= Self::mask(h); }
        EnvFilter { w }
    }
    pub fn bytes(&self) -> usize { 8 * self.w.len() }
    #[inline(always)] fn mask(h: u64) -> u64 { 1u64 << (h & 63) | 1u64 << ((h >> 6) & 63) | 1u64 << ((h >> 12) & 63) | 1u64 << ((h >> 18) & 63) }
    /// false: the board is not in the set. true: it may be.
    #[inline(always)] pub fn may_contain(&self, b: u64) -> bool { let h = hash(b); let m = Self::mask(h);
        unsafe { *self.w.get_unchecked(((h as u128 * self.w.len() as u128) >> 64) as usize) & m == m } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn finds_every_board_and_no_other() {
        let mut x = 0x1234_5678_9ABC_DEF1u64;
        let mut b: Vec<u64> = (0..200_000).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x | 1 }).collect();
        b.sort_unstable(); b.dedup();
        let t = EnvTab::build(&b);
        let mut out = vec![0u32; b.len()];
        t.find_batch(&b, &mut out);
        for (k, &v) in b.iter().enumerate() { assert_eq!(t.find(v), Some(k as u32)); assert_eq!(out[k], k as u32); }
        for &v in b.iter().take(50_000) { if b.binary_search(&(v ^ 2)).is_err() { assert_eq!(t.find(v ^ 2), None); } }
        assert_eq!(t.find(0), None);
        assert_eq!(EnvTab::build(&[]).find(5), None);
        for bits in [8, 32, 44, 60] { let d = EnvDir::build(&b, bits); d.find_batch(&b, &b, &mut out);
            for (k, &v) in b.iter().enumerate().take(60_000) { assert_eq!(d.find(&b, v), Some(k as u32)); assert_eq!(out[k], k as u32);
                if b.binary_search(&(v ^ 2)).is_err() { assert_eq!(d.find(&b, v ^ 2), None); } } }
        assert_eq!(EnvDir::build(&[], 32).find(&[], 5), None);
        let c: Vec<u64> = b.iter().map(|&v| (v & 0x000F_00FF_FFFF_FFFF) | 0xCB00_0000_0000_0000).collect::<std::collections::BTreeSet<u64>>().into_iter().collect();
        for set in [&b, &c] { let r = EnvRows::build(set);
            for (k, &v) in set.iter().enumerate() { assert_eq!(r.find(set, v), Some(k as u32)); if set.binary_search(&(v ^ 2)).is_err() { assert_eq!(r.find(set, v ^ 2), None); }
                let w = v ^ (1 << 40); if set.binary_search(&w).is_err() { assert_eq!(r.find(set, w), None); } } }
        assert_eq!(EnvRows::build(&[]).find(&[], 5), None);
        let f = EnvFilter::build(&b, 12); assert!(b.iter().all(|&v| f.may_contain(v)));
        let fp = b.iter().filter(|&&v| b.binary_search(&(v ^ 2)).is_err() && f.may_contain(v ^ 2)).count(); assert!(fp * 20 < b.len());
        assert!(!EnvFilter::build(&[], 12).may_contain(5));
    }
}
