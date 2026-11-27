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

#[inline(always)] fn rows(x: u64) -> [usize; 4] { [(x & 0xFFFF) as usize, ((x >> 16) & 0xFFFF) as usize, ((x >> 32) & 0xFFFF) as usize, (x >> 48) as usize] }
/// the line score of a board: rows of the board, then rows of its transpose (the order of the sum in rails)
#[inline(always)] pub fn score30(l: &[f64; 65536], a: Board, ta: Board) -> f64 { let (r, c) = (rows(a), rows(ta));
    l[r[0]] + l[r[1]] + l[r[2]] + l[r[3]] + l[c[0]] + l[c[1]] + l[c[2]] + l[c[3]] }

/// a 16-bit line spread into a column (cell k of the line -> bits 16 k), as board::unpack_col
#[cfg(target_feature = "bmi2")] #[inline(always)] fn spread(line: usize) -> u64 { unsafe { core::arch::x86_64::_pdep_u64(line as u64, 0x000F_000F_000F_000F) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn spread(line: usize) -> u64 { crate::board::unpack_col(line as u16) }

/// the nine 2x2 squares of a board added to v in the order of rails (index = top left, top right, bottom left, bottom right)
#[inline(always)] fn squares(q: &[f64; 65536], x: Board, mut v: f64) -> f64 {
    for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((x >> sh) & 0xFF) | (((x >> (sh + 16)) & 0xFF) << 8); v += q[i as usize]; } }
    v
}
/// `Player::leaf_b` for v == 30: the mean over the new tiles of the best line score after my reply (a dead board counts 0).
/// `ml` is the table of rails (65,536 lines). skip4: only the tile 2.
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 { let l: &[f64; 65536] = ml.try_into().unwrap(); leaf_lines::<false>(t, l, l, a, skip4) }
/// `Player::leaf_b` for v == 31 with the table of the squares (`sq`, 65,536 numbers): the line sum, then the nine squares.
pub fn leaf31(t: &Tables, ml: &[f64], sq: &[f64], a: Board, skip4: bool) -> f64 { leaf_lines::<true>(t, ml.try_into().unwrap(), sq.try_into().unwrap(), a, skip4) }
#[inline(always)] fn leaf_lines<const SQ: bool>(t: &Tables, l: &[f64; 65536], q: &[f64; 65536], a: Board, skip4: bool) -> f64 {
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
        ([l[fr[0]], l[fr[1]], l[fr[2]], l[fr[3]]], transpose(f), mv, f)
    } } }
    let (o0, tf0, ot0, f0) = dir!(a, &t.pk_left); let (o1, tf1, ot1, f1) = dir!(a, &t.pk_right);
    let (o2, tf2, ot2, f2) = dir!(ta, &t.pk_left); let (o3, tf3, ot3, f3) = dir!(ta, &t.pk_right);
    // the score of the board after one move: `line` is the line with the new tile (row j for $own_first, column j else)
    macro_rules! mv { ($tab:expr, $line:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $f:expr, $own_first:expr) => { {
        let line: usize = $line; let j: usize = $j; let delta = ($tab[line] & 0xFFFF) as usize; let moved = line ^ delta;
        let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j); let cr = rows(cross);
        let mut o: [f64; 4] = $o; o[j] = l[moved];
        let v = if $own_first { o[0] + o[1] + o[2] + o[3] + l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] } else { l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] + o[0] + o[1] + o[2] + o[3] };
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
            let mut best = f64::max(f64::MIN, mv!(t.pk_left, hl, r, o0, tf0, ot0, f0, true));
            best = f64::max(best, mv!(t.pk_right, hl, r, o1, tf1, ot1, f1, true));
            best = f64::max(best, mv!(t.pk_left, vl, c, o2, tf2, ot2, f2, false));
            best = f64::max(best, mv!(t.pk_right, vl, c, o3, tf3, ot3, f3, false));
            if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
            sum += w * best; } }
    if tot > 0.0 { sum / tot } else if SQ { squares(q, a, score30(l, a, ta)) } else { score30(l, a, ta) }
}

// ---------------------------------------------------------------------------------------------------------------------
// Version 31 with stages and squares (2026-11-18, cycle 8). The tables are kept as f32: the file of --ltab holds f32 and
// rails widens them to f64, so widening at the read gives the same f64 and the tables take half the cache. The stage
// of a board is given by its largest tile; a move after a new tile raises the largest tile only by merging two of
// them, so the boards of a leaf are at the stage of the afterstate except those that hold a tile one size above its
// largest tile, and only when that size starts a stage. Those boards are scored in full with their own tables.

/// the tables of rails --v 31 --ltab, per stage: lines then squares, f32
pub struct Tab31 { l: Vec<f32>, q: Vec<f32>, stage_of: [u8; 17] }

#[inline(always)] fn has16(line: usize, v: usize) -> bool { let z = line ^ (v * 0x1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111) != 0 }
#[inline(always)] fn sqi(x: Board, r: usize, c: usize) -> usize { let sh = 4 * (4 * r + c); (((x >> sh) & 0xFF) | (((x >> (sh + 16)) & 0xFF) << 8)) as usize }

impl Tab31 {
    /// None when the tables are not the ones this code is exact for: one line table and one square table of 65,536
    /// numbers per stage (stages = the listed exponents, as rails --lstages), every number an f32.
    pub fn new(ml: &[f64], sq: &[f64], stages: &[u32]) -> Option<Tab31> {
        let ns = stages.len() + 1;
        if ml.len() != ns * 65536 || sq.len() != ns * 65536 || ns > 255 { return None; }
        if !ml.iter().chain(sq.iter()).all(|&x| (x as f32) as f64 == x) { return None; }
        let mut stage_of = [0u8; 17]; for m in 0..17u32 { stage_of[m as usize] = stages.iter().filter(|&&e| m >= e).count() as u8; }
        Some(Tab31 { l: ml.iter().map(|&x| x as f32).collect(), q: sq.iter().map(|&x| x as f32).collect(), stage_of })
    }
    #[inline(always)] fn tabs(&self, st: usize) -> (&[f32; 65536], &[f32; 65536]) {
        ((&self.l[st * 65536..(st + 1) * 65536]).try_into().unwrap(), (&self.q[st * 65536..(st + 1) * 65536]).try_into().unwrap()) }
    /// the score of rails for v == 31: the stage of the board, eight lines, nine squares, in that order
    pub fn full(&self, a: Board) -> f64 { let (l, q) = self.tabs(self.stage_of[crate::board::max_exp(a) as usize] as usize);
        let (r, c) = (rows(a), rows(transpose(a)));
        let mut v = l[r[0]] as f64 + l[r[1]] as f64 + l[r[2]] as f64 + l[r[3]] as f64 + l[c[0]] as f64 + l[c[1]] as f64 + l[c[2]] as f64 + l[c[3]] as f64;
        for r in 0..3 { for c in 0..3 { v += q[sqi(a, r, c)] as f64; } }
        v }
    /// `Player::leaf_b` of rails for v == 31: the mean over the new tiles of the best score after my reply (a dead board counts 0)
    pub fn leaf(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let ta = transpose(a); let m = crate::board::max_exp(a) as usize; let st = self.stage_of[m] as usize; let (l, q) = self.tabs(st);
        // a board with a tile of exponent m + 1 is at another stage when that exponent starts one
        let up = self.stage_of[(m + 1).min(16)] as usize != st; let thr = m + 1;
        const M: u64 = 0x000F_000F_000F_000F;
        // per direction: the values of the four moved lines, the transpose of the moved afterstate, which lines move, the moved
        // afterstate, which of its lines hold a tile of exponent m + 1, and the nine squares of the moved board (as the board lies)
        macro_rules! dir { ($s:expr, $tab:expr, $rows:expr) => { {
            let s: u64 = $s; let tab: &[u32; 65536] = $tab; let r = rows(s);
            let e = [tab[r[0]] & 0xFFFF, tab[r[1]] & 0xFFFF, tab[r[2]] & 0xFFFF, tab[r[3]] & 0xFFFF];
            let full = e[0] as u64 | (e[1] as u64) << 16 | (e[2] as u64) << 32 | (e[3] as u64) << 48;
            let f = s ^ full; let fr = rows(f); let tf = transpose(f);
            let mv = (e[0] != 0) as u32 | ((e[1] != 0) as u32) << 1 | ((e[2] != 0) as u32) << 2 | ((e[3] != 0) as u32) << 3;
            let um = if up { has16(fr[0], thr) as u32 | (has16(fr[1], thr) as u32) << 1 | (has16(fr[2], thr) as u32) << 2 | (has16(fr[3], thr) as u32) << 3 } else { 0 };
            let b: u64 = if $rows { f } else { tf };
            let sv = [q[sqi(b, 0, 0)] as f64, q[sqi(b, 0, 1)] as f64, q[sqi(b, 0, 2)] as f64, q[sqi(b, 1, 0)] as f64, q[sqi(b, 1, 1)] as f64, q[sqi(b, 1, 2)] as f64,
                      q[sqi(b, 2, 0)] as f64, q[sqi(b, 2, 1)] as f64, q[sqi(b, 2, 2)] as f64];
            ([l[fr[0]] as f64, l[fr[1]] as f64, l[fr[2]] as f64, l[fr[3]] as f64], tf, mv, f, um, sv)
        } } }
        let (o0, tf0, ot0, f0, um0, s0) = dir!(a, &t.pk_left, true); let (o1, tf1, ot1, f1, um1, s1) = dir!(a, &t.pk_right, true);
        let (o2, tf2, ot2, f2, um2, s2) = dir!(ta, &t.pk_left, false); let (o3, tf3, ot3, f3, um3, s3) = dir!(ta, &t.pk_right, false);
        // the score of the board after one move: `line` is the line with the new tile (row j when $rows, column j else)
        macro_rules! mv { ($tab:expr, $line:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $f:expr, $um:expr, $sv:expr, $rows:expr) => { {
            let line: usize = $line; let j: usize = $j; let delta = ($tab[line] & 0xFFFF) as usize; let moved = line ^ delta;
            let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j);
            let x: u64 = if $rows { ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j) } else { cross };
            let v = if up && ($um & !(1u32 << j) != 0 || has16(moved, thr)) { self.full(x) } else {
                let cr = rows(cross); let mut o: [f64; 4] = $o; o[j] = l[moved] as f64;
                let mut v = if $rows { o[0] + o[1] + o[2] + o[3] + l[cr[0]] as f64 + l[cr[1]] as f64 + l[cr[2]] as f64 + l[cr[3]] as f64 }
                            else { l[cr[0]] as f64 + l[cr[1]] as f64 + l[cr[2]] as f64 + l[cr[3]] as f64 + o[0] + o[1] + o[2] + o[3] };
                // the squares that touch line j are read on the moved board, the others are those of the moved afterstate
                let mut sv: [f64; 9] = $sv; let (lo, hi) = (j.saturating_sub(1), j.min(2));
                if $rows { for r in lo..=hi { for c in 0..3 { sv[3 * r + c] = q[sqi(x, r, c)] as f64; } } } else { for c in lo..=hi { for r in 0..3 { sv[3 * r + c] = q[sqi(x, r, c)] as f64; } } }
                for k in 0..9 { v += sv[k]; }
                v };
            if delta as u32 | ($ot & !(1u32 << j)) == 0 { f64::MIN } else { v }   // f64::MIN: no line moves, the move is not legal
        } } }
        let nt = if skip4 { 1 } else { 2 }; let wt: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
        let (mut sum, mut tot) = (0f64, 0f64);
        let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
        while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
            let (rowa, cola) = (((a >> (16 * r)) & 0xFFFF) as usize, ((ta >> (16 * c)) & 0xFFFF) as usize);
            for te in 0..nt { let w = wt[te]; tot += w;
                let (hl, vl) = (rowa | (te + 1) << (4 * c), cola | (te + 1) << (4 * r));
                let mut best = f64::max(f64::MIN, mv!(t.pk_left, hl, r, o0, tf0, ot0, f0, um0, s0, true));
                best = f64::max(best, mv!(t.pk_right, hl, r, o1, tf1, ot1, f1, um1, s1, true));
                best = f64::max(best, mv!(t.pk_left, vl, c, o2, tf2, ot2, f2, um2, s2, false));
                best = f64::max(best, mv!(t.pk_right, vl, c, o3, tf3, ot3, f3, um3, s3, false));
                if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
                sum += w * best; } }
        if tot > 0.0 { sum / tot } else { self.full(a) }
    }
}
