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
use crate::board::{transpose, unpack_col, Board, Tables};

#[inline(always)] fn rows(x: u64) -> [usize; 4] { [(x & 0xFFFF) as usize, ((x >> 16) & 0xFFFF) as usize, ((x >> 32) & 0xFFFF) as usize, (x >> 48) as usize] }
/// the line score of a board: rows of the board, then rows of its transpose (the order of the sum in rails)
#[inline(always)] pub fn score30(l: &[f64; 65536], a: Board, ta: Board) -> f64 { let (r, c) = (rows(a), rows(ta));
    l[r[0]] + l[r[1]] + l[r[2]] + l[r[3]] + l[c[0]] + l[c[1]] + l[c[2]] + l[c[3]] }

/// `Player::leaf_b` for v == 30: the mean over the new tiles of the best line score after my reply (a dead board counts 0).
/// `ml` is the table of rails (65,536 lines). skip4: only the tile 2.
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 {
    let l: &[f64; 65536] = ml.try_into().unwrap();
    let ta = transpose(a);
    // direction d (left, right on the board; up, down = left, right on the transposed board): the table values of the
    // moved lines, the transpose of the moved board, and whether a line other than j moves
    let (mut lv, mut tf, mut other) = ([[0f64; 4]; 4], [0u64; 4], [[false; 4]; 4]);
    for d in 0..4 {
        let s = if d < 2 { a } else { ta }; let tab: &[u32; 65536] = if d & 1 == 0 { &t.pk_left } else { &t.pk_right };
        let r = rows(s);
        let full = (tab[r[0]] & 0xFFFF) as u64 | ((tab[r[1]] & 0xFFFF) as u64) << 16 | ((tab[r[2]] & 0xFFFF) as u64) << 32 | ((tab[r[3]] & 0xFFFF) as u64) << 48;
        let f = s ^ full; tf[d] = transpose(f); let fr = rows(f);
        for j in 0..4 { lv[d][j] = l[fr[j]]; other[d][j] = full & !(0xFFFFu64 << (16 * j)) != 0; }
    }
    let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] };
    let (mut sum, mut tot) = (0f64, 0f64);
    let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
    while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
        let (rowa, cola) = ((a >> (16 * r)) & 0xFFFF, (ta >> (16 * c)) & 0xFFFF);
        for &(e, w) in tiles { tot += w;
            let new = [(rowa | e << (4 * c)) as usize, (cola | e << (4 * r)) as usize];
            let (mut best, mut any) = (f64::MIN, false);
            for d in 0..4 {
                let j = if d < 2 { r } else { c }; let tab: &[u32; 65536] = if d & 1 == 0 { &t.pk_left } else { &t.pk_right };
                let line = new[d >> 1]; let delta = (tab[line] & 0xFFFF) as usize;
                if delta == 0 && !other[d][j] { continue; }   // the move changes nothing: not legal
                let moved = line ^ delta;
                let cr = rows((tf[d] & !(0x000F_000F_000F_000Fu64 << (4 * j))) | unpack_col(moved as u16) << (4 * j));
                let mut o = lv[d]; o[j] = l[moved];
                let v = if d < 2 { o[0] + o[1] + o[2] + o[3] + l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] }
                        else { l[cr[0]] + l[cr[1]] + l[cr[2]] + l[cr[3]] + o[0] + o[1] + o[2] + o[3] };
                best = f64::max(best, v); any = true;
            }
            if !any { continue; }
            sum += w * best; } }
    if tot > 0.0 { sum / tot } else { score30(l, a, ta) }
}
