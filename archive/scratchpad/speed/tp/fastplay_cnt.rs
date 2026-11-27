//! fastplay: the look-ahead of the rule player on learned tables, as a library (speed agent, 2026-11-18).
//! For the big network's player (src/bin/luck.rs): a second opinion on a board from the small tables read deep.
//!
//!     let tp = g2048::fastplay::TablePlayer::load("table.bin", "lines,squares,L,T,S", &[11, 12, 13, 14], &[24576, 28672, 30720, 31744], "layout.txt").unwrap();
//!     let v = tp.value_ahead(board, 6, 1e-2);          // [Option<f64>; 4]: left, right, up, down; None = not a legal move
//!     let best = tp.best(board, 6, 1e-2);              // Some((direction, value)) or None on a dead board
//!
//! The numbers are those of `rails --v 31 --ltab TABLE --lshapes NAMES --lstages .. --lsums .. --llayout LAYOUT --ahead
//! TILES --pcut P` for the board after each move (what `rails --eval HEX` prints as "TILES tiles ahead"): the reader
//! of src/fastline.rs (`Shapes`) and its cut look-ahead (`ahead_pcut`), with the caches of rails (src/fastmemo.rs for the
//! scores and the leaves, the table of the cut look-ahead, the table of band sums). P = 0 means no cut: the exact
//! look-ahead (computed with the cut at 1e-300, which cuts nothing; rails without --pcut gives the same numbers faster).
//! The values are table values (points to come with the points already on the board folded in, as the file is written
//! by tdlines without --raw): they compare the moves of one board; they are not the network's scale.
//!
//! Threads: load once, share `&TablePlayer` (it is Sync); every cache is per thread. A thread that calls for another
//! TablePlayer or another P starts with empty caches for it. Cost: SPEED.md, "fastplay".
use crate::board::*;
use crate::fastline::{ahead_pcut, Shapes};
use crate::fastmemo::{cached, LEAF, SCORE};
static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
pub struct TablePlayer { sh: Shapes, t: Tables, tag: usize }
impl TablePlayer {
    /// `table`: the file of tdlines or gputd (not --raw). `names`: the 4-cell shapes in file order. `stages`, `sums`: the
    /// stages by largest tile and by tile sum (--lstages, --lsums). `layout`: the layout file (larger shapes are named there).
    pub fn load(table: &str, names: &str, stages: &[u32], sums: &[u64], layout: &str) -> Result<TablePlayer, String> {
        Ok(TablePlayer { sh: Shapes::load_sums(table, names, stages, sums, layout)?, t: Tables::new(), tag: (1usize << 48) + NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }) }
    /// the value of the afterstate `a` (a board after a move, before the new tile), `tiles` new tiles ahead, cut at `pcut`
    pub fn ahead(&self, a: Board, tiles: usize, pcut: f64) -> f64 {
        ahead_pcut(&self.t, &|x| { #[cfg(feature = "cnt")] crate::fastline::cnt::smemo(1, x); cached(self.tag, SCORE, x, || self.sh.full(x) as f64) }, &|x, s4| { #[cfg(feature = "cnt")] crate::fastline::cnt::smemo(0, x ^ (s4 as u64) << 63); cached(self.tag, LEAF + s4 as usize, x, || self.sh.leaf(&self.t, x, s4)) },
            if pcut > 0.0 { pcut } else { 1e-300 }, tiles, 99, 16, self.tag as u64, a, tiles, 1.0) }
    /// for the board to move `b`: the value of each move, in the order left, right, up, down; None for a move that is not legal
    pub fn value_ahead(&self, b: Board, tiles: usize, pcut: f64) -> [Option<f64>; 4] {
        [LEFT, RIGHT, UP, DOWN].map(|d| { let a = self.t.mv(b, d).0; if a == b { None } else { Some(self.ahead(a, tiles, pcut)) } }) }
    /// the best move (0 left, 1 right, 2 up, 3 down; the first of equals) and its value
    pub fn best(&self, b: Board, tiles: usize, pcut: f64) -> Option<(usize, f64)> { let v = self.value_ahead(b, tiles, pcut); let mut o: Option<(usize, f64)> = None;
        for d in 0..4 { if let Some(x) = v[d] { if o.map_or(true, |e| x > e.1) { o = Some((d, x)); } } } o }
    /// the table value of a board (its score in rails)
    pub fn score(&self, a: Board) -> f64 { self.sh.full(a) as f64 }
}
