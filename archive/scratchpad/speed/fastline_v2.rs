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
//! The work is done line by line (one compiled copy per direction and line, so the place of the changed line in the sum
//! is known to the compiler), the best scores are then summed cell by cell in the order of rails.
use crate::board::{transpose, Board, Tables};

#[inline(always)] fn rows(x: u64) -> [usize; 4] { [(x & 0xFFFF) as usize, ((x >> 16) & 0xFFFF) as usize, ((x >> 32) & 0xFFFF) as usize, (x >> 48) as usize] }
/// the line score of a board: rows of the board, then rows of its transpose (the order of the sum in rails)
#[inline(always)] pub fn score30(l: &[f64; 65536], a: Board, ta: Board) -> f64 { let (r, c) = (rows(a), rows(ta));
    l[r[0]] + l[r[1]] + l[r[2]] + l[r[3]] + l[c[0]] + l[c[1]] + l[c[2]] + l[c[3]] }

/// a 16-bit line spread into a column (cell k of the line -> bits 16 k), as board::unpack_col
#[cfg(target_feature = "bmi2")] #[inline(always)] fn spread(line: usize) -> u64 { unsafe { core::arch::x86_64::_pdep_u64(line as u64, 0x000F_000F_000F_000F) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn spread(line: usize) -> u64 { crate::board::unpack_col(line as u16) }

/// One line (row J of the board for D = 0, 1; column J for D = 2, 3) and one direction: for every empty cell p of the
/// line and every new tile, the score of the board after the move, or f64::MIN when the move changes nothing.
/// `o` = the table values of the four moved lines of the afterstate, `tfm` = the transpose of the moved afterstate
/// without its cells of line J, `other` = a line other than J moves.
#[inline(always)] fn pass<const D: usize, const J: usize>(l: &[f64; 65536], tab: &[u32; 65536], line: usize, o: &[f64; 4], tfm: u64, other: bool, nt: usize, out: &mut [f64; 32]) {
    let mut em = { let y = line | line >> 1 | line >> 2 | line >> 3; !y & 0x1111 };
    while em != 0 { let p = (em.trailing_zeros() / 4) as usize; em &= em - 1;
        let i = if D < 2 { 4 * J + p } else { 4 * p + J };
        for te in 0..nt { let new = line | (te + 1) << (4 * p); let delta = (tab[new] & 0xFFFF) as usize;
            let moved = new ^ delta; let cr = rows(tfm | spread(moved) << (4 * J)); let x = l[moved];
            let (o0, o1, o2, o3) = (if J == 0 { x } else { o[0] }, if J == 1 { x } else { o[1] }, if J == 2 { x } else { o[2] }, if J == 3 { x } else { o[3] });
            let v = if D < 2 { o0 + o1 + o2 + o3 + l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] } else { l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] + o0 + o1 + o2 + o3 };
            out[2 * i + te] = if delta == 0 && !other { f64::MIN } else { v }; } }
}

/// `Player::leaf_b` for v == 30: the mean over the new tiles of the best line score after my reply (a dead board counts 0).
/// `ml` is the table of rails (65,536 lines). skip4: only the tile 2.
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 {
    let l: &[f64; 65536] = ml.try_into().unwrap();
    let ta = transpose(a); let nt = if skip4 { 1 } else { 2 };
    let mut out = [[0f64; 32]; 4];
    macro_rules! dir { ($d:literal, $s:expr, $tab:expr) => { {
        let s: u64 = $s; let tab: &[u32; 65536] = $tab; let r = rows(s);
        let full = (tab[r[0]] & 0xFFFF) as u64 | ((tab[r[1]] & 0xFFFF) as u64) << 16 | ((tab[r[2]] & 0xFFFF) as u64) << 32 | ((tab[r[3]] & 0xFFFF) as u64) << 48;
        let f = s ^ full; let tf = transpose(f); let fr = rows(f); let o = [l[fr[0]], l[fr[1]], l[fr[2]], l[fr[3]]];
        const M: u64 = 0x000F_000F_000F_000F;
        pass::<$d, 0>(l, tab, r[0], &o, tf & !M, full & !0xFFFFu64 != 0, nt, &mut out[$d]);
        pass::<$d, 1>(l, tab, r[1], &o, tf & !(M << 4), full & !(0xFFFFu64 << 16) != 0, nt, &mut out[$d]);
        pass::<$d, 2>(l, tab, r[2], &o, tf & !(M << 8), full & !(0xFFFFu64 << 32) != 0, nt, &mut out[$d]);
        pass::<$d, 3>(l, tab, r[3], &o, tf & !(M << 12), full & !(0xFFFFu64 << 48) != 0, nt, &mut out[$d]);
    } } }
    dir!(0, a, &t.pk_left); dir!(1, a, &t.pk_right); dir!(2, ta, &t.pk_left); dir!(3, ta, &t.pk_right);
    let tiles: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
    let (mut sum, mut tot) = (0f64, 0f64);
    let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
    while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1;
        for te in 0..nt { let w = tiles[te]; tot += w; let k = 2 * i + te;
            let best = f64::max(f64::max(f64::max(f64::max(f64::MIN, out[0][k]), out[1][k]), out[2][k]), out[3][k]);
            if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
            sum += w * best; } }
    if tot > 0.0 { sum / tot } else { score30(l, a, ta) }
}
