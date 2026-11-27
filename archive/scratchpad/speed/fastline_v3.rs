//! fastline: the leaf level of the look-ahead of rails for the line scores (version 30: the score of a board is the sum
//! of a table value for its four rows and its four columns, and every legal move is a candidate). Speed agent,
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

/// `Player::leaf_b` for v == 30: the mean over the new tiles of the best line score after my reply (a dead board counts 0).
/// `ml` is the table of rails (65,536 lines). skip4: only the tile 2.
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 {
    let l: &[f64; 65536] = ml.try_into().unwrap();
    let ta = transpose(a);
    const M: u64 = 0x000F_000F_000F_000F;
    // direction d (left, right on the board; up, down = left, right on the transposed board): the table values of the
    // four moved lines, the transpose of the moved board, and which lines move (bit j)
    macro_rules! dir { ($s:expr, $tab:expr) => { {
        let s: u64 = $s; let tab: &[u32; 65536] = $tab; let r = rows(s);
        let e = [tab[r[0]] & 0xFFFF, tab[r[1]] & 0xFFFF, tab[r[2]] & 0xFFFF, tab[r[3]] & 0xFFFF];
        let full = e[0] as u64 | (e[1] as u64) << 16 | (e[2] as u64) << 32 | (e[3] as u64) << 48;
        let f = s ^ full; let fr = rows(f);
        let mv = (e[0] != 0) as u32 | ((e[1] != 0) as u32) << 1 | ((e[2] != 0) as u32) << 2 | ((e[3] != 0) as u32) << 3;
        // other[j]: a line other than j moves
        ([l[fr[0]], l[fr[1]], l[fr[2]], l[fr[3]]], transpose(f), [mv & !1 != 0, mv & !2 != 0, mv & !4 != 0, mv & !8 != 0])
    } } }
    let (o0, tf0, ot0) = dir!(a, &t.pk_left); let (o1, tf1, ot1) = dir!(a, &t.pk_right);
    let (o2, tf2, ot2) = dir!(ta, &t.pk_left); let (o3, tf3, ot3) = dir!(ta, &t.pk_right);
    // the score of the board after one move: `line` is the line with the new tile (row j for $own_first, column j else)
    macro_rules! mv { ($tab:expr, $line:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $own_first:expr) => { {
        let line: usize = $line; let j: usize = $j; let delta = ($tab[line] & 0xFFFF) as usize; let moved = line ^ delta;
        let cr = rows(($tf & !(M << (4 * j))) | spread(moved) << (4 * j));
        let mut o: [f64; 4] = $o; o[j] = l[moved];
        let v = if $own_first { o[0] + o[1] + o[2] + o[3] + l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] } else { l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] + o[0] + o[1] + o[2] + o[3] };
        if delta == 0 && !$ot[j] { f64::MIN } else { v }   // f64::MIN: the move changes nothing, it is not legal
    } } }
    let nt = if skip4 { 1 } else { 2 }; let wt: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
    let (mut sum, mut tot) = (0f64, 0f64);
    let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
    while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
        let (rowa, cola) = (((a >> (16 * r)) & 0xFFFF) as usize, ((ta >> (16 * c)) & 0xFFFF) as usize);
        for te in 0..nt { let w = wt[te]; tot += w;
            let (hl, vl) = (rowa | (te + 1) << (4 * c), cola | (te + 1) << (4 * r));
            let mut best = f64::max(f64::MIN, mv!(t.pk_left, hl, r, o0, tf0, ot0, true));
            best = f64::max(best, mv!(t.pk_right, hl, r, o1, tf1, ot1, true));
            best = f64::max(best, mv!(t.pk_left, vl, c, o2, tf2, ot2, false));
            best = f64::max(best, mv!(t.pk_right, vl, c, o3, tf3, ot3, false));
            if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
            sum += w * best; } }
    if tot > 0.0 { sum / tot } else { score30(l, a, ta) }
}
