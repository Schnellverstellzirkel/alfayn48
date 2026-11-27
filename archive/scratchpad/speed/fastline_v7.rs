//! fastline: the leaf level of the look-ahead of rails for the line scores (version 30: the score of a board is the sum
//! of a table value for its four rows and its four columns, and every legal move is a candidate; version 31: the same
//! from a learned table, plus a second table read on the nine 2x2 squares of the board). Speed agent,
//! 2026-11-18, SPEED.md "Ready to merge" item 10. Same f64 as `Player::leaf_b` of rails for v == 30, bit for bit:
//! the same eight table values are added in the same order for every moved board, and the boards are summed in the
//! same order.
//!
//! What it saves. A new tile changes one row and one column of the afterstate `a`. For a move along the rows, the
//! three other rows of the moved board are those of `a` moved, so their table values are read once per leaf, and the
//! columns of the moved board are the columns of `a` moved with one cell replaced (no transpose per move). The same
//! holds for a move along the columns on the transposed board. No per-score cache is asked: a score is five table reads.
//! The four directions are written out for every new tile (no loop over the directions, no table of results).
use crate::board::{transpose, Board, Tables};

/// a table entry read as the f64 of rails: an f64 as it is, an f32 widened (exact)
pub trait Val: Copy { fn f(self) -> f64; }
impl Val for f64 { #[inline(always)] fn f(self) -> f64 { self } }
impl Val for f32 { #[inline(always)] fn f(self) -> f64 { self as f64 } }
#[inline(always)] fn rows(x: u64) -> [usize; 4] { [(x & 0xFFFF) as usize, ((x >> 16) & 0xFFFF) as usize, ((x >> 32) & 0xFFFF) as usize, (x >> 48) as usize] }
/// the line score of a board: rows of the board, then rows of its transpose (the order of the sum in rails)
#[inline(always)] pub fn score30<T: Val>(l: &[T; 65536], a: Board, ta: Board) -> f64 { let (r, c) = (rows(a), rows(ta));
    l[r[0]].f() + l[r[1]].f() + l[r[2]].f() + l[r[3]].f() + l[c[0]].f() + l[c[1]].f() + l[c[2]].f() + l[c[3]].f() }

/// a 16-bit line spread into a column (cell k of the line -> bits 16 k), as board::unpack_col
#[cfg(target_feature = "bmi2")] #[inline(always)] fn spread(line: usize) -> u64 { unsafe { core::arch::x86_64::_pdep_u64(line as u64, 0x000F_000F_000F_000F) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn spread(line: usize) -> u64 { crate::board::unpack_col(line as u16) }

/// the three squares of the rows r and r + 1 (`w` = the board shifted down by r rows), added to v from left to right.
/// The index of a square is two cells of the upper row then two of the lower row: one pext of the two rows.
#[cfg(target_feature = "bmi2")] #[inline(always)] fn sq3<T: Val>(q: &[T; 65536], w: u64, v: f64) -> f64 { unsafe { use core::arch::x86_64::_pext_u64 as px;
    v + q[px(w, 0x00FF_00FF) as u16 as usize].f() + q[px(w, 0x0FF0_0FF0) as u16 as usize].f() + q[px(w, 0xFF00_FF00) as u16 as usize].f() } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn sq3<T: Val>(q: &[T; 65536], w: u64, v: f64) -> f64 {
    let i = |c: usize| (((w >> (4 * c)) & 0xFF) | (((w >> (4 * c + 16)) & 0xFF) << 8)) as usize; v + q[i(0)].f() + q[i(1)].f() + q[i(2)].f() }
/// the nine 2x2 squares of a board added to v in the order of rails (index = top left, top right, bottom left, bottom right)
#[inline(always)] fn squares<T: Val>(q: &[T; 65536], x: Board, v: f64) -> f64 { sq3(q, x >> 32, sq3(q, x >> 16, sq3(q, x, v))) }
/// `Player::leaf_b` for v == 30: the mean over the new tiles of the best line score after my reply (a dead board counts 0).
/// `ml` is the table of rails (65,536 lines). skip4: only the tile 2.
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 { let l: &[f64; 65536] = (&ml[..65536]).try_into().unwrap(); /* rails reads the first 65,536 numbers for v == 30 */ leaf_lines::<false, f64>(&t.pk_left, &t.pk_right, l, l, a, skip4) }
/// `Player::leaf_b` for v == 31 with the table of the squares (`sq`, 65,536 numbers): the line sum, then the nine squares.
pub fn leaf31(t: &Tables, ml: &[f64], sq: &[f64], a: Board, skip4: bool) -> f64 { leaf_lines::<true, f64>(&t.pk_left, &t.pk_right, ml.try_into().unwrap(), sq.try_into().unwrap(), a, skip4) }
#[inline(always)] fn leaf_lines<const SQ: bool, T: Val>(pkl: &[u32; 65536], pkr: &[u32; 65536], l: &[T; 65536], q: &[T; 65536], a: Board, skip4: bool) -> f64 {
    let ta = transpose(a);
    const M: u64 = 0x000F_000F_000F_000F;
    // direction d (left, right on the board; up, down = left, right on the transposed board): the table values of the
    // four moved lines, the transpose of the moved board, and which lines of the afterstate move (bit j)
    macro_rules! dir { ($s:expr, $tab:expr) => { {
        let s: u64 = $s; let tab: &[u32; 65536] = $tab; let r = rows(s);
        let e = [tab[r[0]] & 0xFFFF, tab[r[1]] & 0xFFFF, tab[r[2]] & 0xFFFF, tab[r[3]] & 0xFFFF];
        let full = e[0] as u64 | (e[1] as u64) << 16 | (e[2] as u64) << 32 | (e[3] as u64) << 48;
        let f = s ^ full; let fr = rows(f);
        let mv = (e[0] != 0) as u32 | ((e[1] != 0) as u32) << 1 | ((e[2] != 0) as u32) << 2 | ((e[3] != 0) as u32) << 3;
        ([l[fr[0]].f(), l[fr[1]].f(), l[fr[2]].f(), l[fr[3]].f()], transpose(f), mv, f)
    } } }
    let (o0, tf0, ot0, f0) = dir!(a, pkl); let (o1, tf1, ot1, f1) = dir!(a, pkr);
    let (o2, tf2, ot2, f2) = dir!(ta, pkl); let (o3, tf3, ot3, f3) = dir!(ta, pkr);
    // the score of the board after one move: `line` is the line with the new tile (row j for $own_first, column j else)
    macro_rules! mv { ($tab:expr, $line:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $f:expr, $own_first:expr) => { {
        let line: usize = $line; let j: usize = $j; let delta = ($tab[line] & 0xFFFF) as usize; let moved = line ^ delta;
        let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j); let cr = rows(cross);
        let mut o: [f64; 4] = $o; o[j] = l[moved].f();
        let v = if $own_first { o[0] + o[1] + o[2] + o[3] + l[cr[0]].f() + l[cr[1]].f() + l[cr[2]].f() + l[cr[3]].f() } else { l[cr[0]].f() + l[cr[1]].f() + l[cr[2]].f() + l[cr[3]].f() + o[0] + o[1] + o[2] + o[3] };
        // the squares are read on the moved board itself: the moved afterstate with line j replaced (rows), or `cross` (columns)
        let v = if SQ { squares(q, if $own_first { ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j) } else { cross }, v) } else { v };
        if delta as u32 | ($ot & !(1u32 << j)) == 0 { f64::MIN } else { v }   // f64::MIN: no line moves, the move is not legal
    } } }
    let nt = if skip4 { 1 } else { 2 }; let wt: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
    let (mut sum, mut tot) = (0f64, 0f64);
    let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
    while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
        let (rowa, cola) = (((a >> (16 * r)) & 0xFFFF) as usize, ((ta >> (16 * c)) & 0xFFFF) as usize);
        for te in 0..nt { let w = wt[te]; tot += w;
            let (hl, vl) = (rowa | (te + 1) << (4 * c), cola | (te + 1) << (4 * r));
            let mut best = f64::max(f64::MIN, mv!(pkl, hl, r, o0, tf0, ot0, f0, true));
            best = f64::max(best, mv!(pkr, hl, r, o1, tf1, ot1, f1, true));
            best = f64::max(best, mv!(pkl, vl, c, o2, tf2, ot2, f2, false));
            best = f64::max(best, mv!(pkr, vl, c, o3, tf3, ot3, f3, false));
            if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
            sum += w * best; } }
    if tot > 0.0 { sum / tot } else if SQ { squares(q, a, score30(l, a, ta)) } else { score30(l, a, ta) }
}

// ---------------------------------------------------------------------------------------------------------------------
// Version 31 with stages (2026-11-18, cycle 8). The stage of a board is given by its largest tile. A move after a new
// tile raises the largest tile only by merging two of them (or, on a board of tiles 2 and 4, with the new tile). So
// every board of a leaf is at the stage of its afterstate, unless the afterstate holds its largest tile twice and the
// next size starts a stage: those leaves, a few percent, are scored board by board with the stage of each board.

extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
/// `n` zeroed values in a block of its own on 2 MiB pages when the kernel has some (transparent huge pages in madvise
/// mode; G2048_LHUGE=0: plain pages). Never freed: the tables of a player live as long as the process.
/// Why: the line tables, the move tables and the exact cache are 0.25 to 1 MB each and every read lands on another
/// 4 KiB page; the first level of the data TLB holds 72 pages, so two reads in three missed it (measured 2026-11-18).
pub fn big_block<T: Copy>(n: usize) -> &'static mut [T] {
    let len = ((n * std::mem::size_of::<T>()).max(1) + (1 << 21) - 1) & !((1 << 21) - 1);
    let p = unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align(len, 1 << 21).unwrap()) }; assert!(!p.is_null());
    if std::env::var("G2048_LHUGE").map_or(true, |v| v != "0") { unsafe { madvise(p as *mut _, len, 14); } }
    unsafe { std::ptr::write_bytes(p, 0, len); std::slice::from_raw_parts_mut(p as *mut T, n) }
}

/// the tables of the line scores per stage (lines, then squares when there are some: the f64 of rails), and a copy of
/// the two move tables, in blocks on 2 MiB pages
pub struct Tab31 { lq: &'static [f64], lq32: &'static [f32], per: usize, sq: bool, pkl: &'static [u32; 65536], pkr: &'static [u32; 65536], stage_of: [u8; 17] }
impl Tab31 {
    /// None when the tables are not one line table of 65,536 numbers per stage, with one square table of 65,536 per stage
    /// or none (stages = the listed exponents, as rails --lstages; no stage: one table or one pair)
    pub fn new(ml: &[f64], sq: &[f64], stages: &[u32]) -> Option<Tab31> {
        let ns = stages.len() + 1;
        if ml.len() != ns * 65536 || (sq.len() != ns * 65536 && !sq.is_empty()) || ns > 255 { return None; }
        let mut stage_of = [0u8; 17]; for m in 0..17u32 { stage_of[m as usize] = stages.iter().filter(|&&e| m >= e).count() as u8; }
        let has_sq = !sq.is_empty(); let per = if has_sq { 131072 } else { 65536 };
        // G2048_LT32=1: the file of --ltab holds f32 and rails widens them, so the same numbers can be kept as f32 here
        // (half the cache) and widened at the read: the same f64. Not the default (measured: not faster).
        let narrow = std::env::var("G2048_LT32").map_or(false, |v| v == "1") && ml.iter().chain(sq.iter()).all(|&x| (x as f32) as f64 == x);
        let t = Tables::new(); let pk: &'static mut [u32] = big_block(131072); pk[..65536].copy_from_slice(&t.pk_left[..]); pk[65536..].copy_from_slice(&t.pk_right[..]);
        let pk: &'static [u32] = pk; let (pkl, pkr): (&'static [u32; 65536], &'static [u32; 65536]) = ((&pk[..65536]).try_into().unwrap(), (&pk[65536..]).try_into().unwrap());
        let lq: &'static mut [f64] = big_block(if narrow { 0 } else { ns * per }); let lq32: &'static mut [f32] = big_block(if narrow { ns * per } else { 0 });
        for st in 0..ns { for i in 0..65536 {
            if narrow { lq32[st * per + i] = ml[st * 65536 + i] as f32; if has_sq { lq32[st * per + 65536 + i] = sq[st * 65536 + i] as f32; } }
            else { lq[st * per + i] = ml[st * 65536 + i]; if has_sq { lq[st * per + 65536 + i] = sq[st * 65536 + i]; } } } }
        Some(Tab31 { lq, lq32, per, sq: has_sq, pkl, pkr, stage_of })
    }
    /// the line table and the square table of a stage (the line table twice when there are no squares)
    #[inline(always)] fn tabs(&self, st: usize) -> (&[f64; 65536], &[f64; 65536]) { let b = st * self.per; let o = if self.sq { 65536 } else { 0 };
        ((&self.lq[b..b + 65536]).try_into().unwrap(), (&self.lq[b + o..b + o + 65536]).try_into().unwrap()) }
    #[inline(always)] fn tabs32(&self, st: usize) -> (&[f32; 65536], &[f32; 65536]) { let b = st * self.per; let o = if self.sq { 65536 } else { 0 };
        ((&self.lq32[b..b + 65536]).try_into().unwrap(), (&self.lq32[b + o..b + o + 65536]).try_into().unwrap()) }
    /// the score of rails for v == 30 and v == 31: the stage of the board, eight lines, then the nine squares if any
    pub fn full(&self, a: Board) -> f64 { let st = self.stage_of[crate::board::max_exp(a) as usize] as usize; let ta = transpose(a);
        if !self.lq32.is_empty() { let (l, q) = self.tabs32(st); let v = score30(l, a, ta); if self.sq { squares(q, a, v) } else { v } }
        else { let (l, q) = self.tabs(st); let v = score30(l, a, ta); if self.sq { squares(q, a, v) } else { v } } }
    /// `Player::leaf_b` of rails for v == 31: the mean over the new tiles of the best score after my reply (a dead board counts 0)
    pub fn leaf(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let m = crate::board::max_exp(a) as usize; let st = self.stage_of[m] as usize;
        if self.stage_of[(m + 1).min(16)] as usize != st {   // a tile one size up would change the stage: can a move make one?
            let twice = { let z = a ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
            if twice || m <= 2 { return self.leaf_stages(t, a, skip4); } }
        if !self.lq32.is_empty() { let (l, q) = self.tabs32(st); return if self.sq { leaf_lines::<true, f32>(self.pkl, self.pkr, l, q, a, skip4) } else { leaf_lines::<false, f32>(self.pkl, self.pkr, l, q, a, skip4) }; }
        let (l, q) = self.tabs(st);
        if self.sq { leaf_lines::<true, f64>(self.pkl, self.pkr, l, q, a, skip4) } else { leaf_lines::<false, f64>(self.pkl, self.pkr, l, q, a, skip4) }
    }
    /// the same leaf, every board scored in full at its own stage (the order of rails: cells, tiles, directions)
    #[inline(never)] fn leaf_stages(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] }; let (mut sum, mut tot) = (0f64, 0f64);
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; }
            for &(e, w) in tiles { let b2 = a | e << (4 * i); tot += w; let (mut best, mut any) = (f64::MIN, false);
                for d in 0..4 { let (x, _) = t.mv(b2, d); if x != b2 { best = f64::max(best, self.full(x)); any = true; } }
                if any { sum += w * best; } } }
        if tot > 0.0 { sum / tot } else { self.full(a) }
    }
}
