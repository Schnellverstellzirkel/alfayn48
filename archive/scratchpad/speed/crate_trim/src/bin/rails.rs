//! rails: a 2048 player made of techniques only. No network, no table, no tree search.
//!   rails GAMES SEED [--v N] [--deaths K] [--trace FILE]
//! The board is read with the corner at the top left and the rows packed to the left (the rails):
//!   16384 8192 4096 2048 / 1024 512 256 128 / ...   the chain runs along the rows in reading order.
//! Each technique is a recogniser on the board and a plan (the moves it allows or prefers). Versions add techniques
//! one by one so that the effect of each can be measured (--v N plays with the techniques 0..=N).
//!   0  the rails: up and left are free, right only when the top row is locked, down only when nothing else moves;
//!      among the allowed moves take the one that keeps the most tile mass in order along the chain.
//!   1  the forced move: prefer the move after which no new tile can leave the player without a move that keeps the rails.
//!   2  the sorted register: no tile to the right of a smaller one in its row, none under a smaller one in its column.
//!   3  the valve: right may only move the two lower rows (a row that slides right opens its head cell to a small tile).
//!   4  the snake (read from the master's games): the second row runs back under the top row; right and down are allowed
//!      when they leave the top row as it is; order and mass are measured along the snake.
//!   5  an answer to every new tile: a move is judged by the board after the new tile and the best reply on the rails.
//!   6  the entry cell: no small tile on the cell where the next chain tile has to go (the mass waiting behind it is lost).
//!   7  the register only receives at its small end: in the two upper rows a tile behind a smaller one is locked in.
//!   8  the big end of the second row stands at the turn: the cell under the end of the top row holds the largest tile of
//!      the second row (as a hard ban on left it loses: 9% reach the 2048; as a preference it is measured with --w8).
//!   9  the turn must not be inverted: the end of the top row at least as large as the tile under it.
//!  10  the combination (from the master's corrections): a short line of merging moves, a drop included, judged at its end.
//!  11  the second row is packed against the turn (no tile of it with an empty cell on its right).
//!  12  read the board from its best corner: the rails are laid along the edge where the board is in the best order.
//!  13  the top row only takes tiles in order: no lift of a tile into the top row behind a smaller one while another rail move exists.
//!  14  the wall: a full left column under the corner; with it standing, down is a rail move (the corner stays).
//!  15  the reversible slide: when every rail move would break the order of the top row, slide the row right and come back.
//!  20  the twin rails: the top row is a counter fed at its end; lower rows are slid until a tile stands under its twin.
//!  --w16 W: technique 16, the top row full (the master's move keeps it full in 90% of the boards where moves differ on it).
//!  --w17 W: technique 17, no tile behind a smaller one inside the top row (full mass of the tile as the price).
//!  --w18 W: technique 18, the second row full (the master's second row is full on 77% of its boards, the player's on 57%).
//!  21  mass moves up (another reading of the master): a tile is worth more the higher it stands; top row in order; twins under twins.
//!  22  parallel rows with the feed at the end of the top row (the master's second row runs the same way as the first).
//!  --reopen [--rmin E]: technique 19, the reopening: open cells behind the top row's tiles are filled at once by an up that keeps the order.
//!  --w23 W: technique 23, twins must be able to meet (distance between the two closest tiles of a value, beyond touching).
//!  25  runs along the snake: every break of the order along the snake discounts everything behind it (--gamma).
//!  --reg N: technique 26, no move that locks more mass behind a smaller tile in the first N cells of the snake (while another rail move exists).
//!  --turnfill [--tfany]: technique 27, close the turn at once (slide the second row right when the cell under the top row's end is empty).
//!  --off1 F: technique 28, a stiff board is worth less: after a new tile, a board with one rail move only counts F of its value.
//!  --wempabs W (default 8), --wemp W (default 0): an empty cell is worth W points at every stage. (Until 2026-11-17 18:00 it was
//!      worth 1/64 of the largest tile, which made the player pay for room with order: the 4096 in 45%, now 55%.)
//! Prints how often each tile is reached and, with --deaths K, the last boards of K lost games.
use g2048::board::*;
use rayon::prelude::*;

fn cell(b: Board, i: usize) -> u32 { ((b >> (4 * i)) & 15) as u32 }
fn val(e: u32) -> u64 { if e == 0 { 0 } else { 1u64 << e } }
fn fmt(b: Board) -> String { (0..4).map(|r| (0..4).map(|c| { let e = cell(b, 4 * r + c); if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
/// a row is locked when it is full and no two neighbours are equal: left and right do not change it
/// shape of the two upper rows (top row full): [the end of the top row is smaller than a tile of the second row, the end is
/// smaller than a tile of the second row by a factor 4 or more, the largest tile of the second row stands at the turn (under the
/// end), it stands at the other end (under the corner), the top row holds the four largest tiles]
fn shape(b: Board) -> [bool; 5] { let m2 = (4..8).map(|i| cell(b, i)).max().unwrap(); let e = cell(b, 3);
    let rest = (4..16).map(|i| cell(b, i)).max().unwrap(); let mn = (0..4).map(|i| cell(b, i)).min().unwrap();
    [e < m2, e + 2 <= m2, m2 != 0 && cell(b, 7) == m2, m2 != 0 && cell(b, 4) == m2 && cell(b, 7) != m2, mn >= rest] }
/// a smaller tile stands at the turn (under the end of the top row) in front of a larger tile of the second row
fn turn_small(b: Board) -> bool { cell(b, 7) != 0 && cell(b, 6) > cell(b, 7) }
/// who fills an open cell of the top row's tail (cells 1 to 3, the largest tile in the corner): before = board to move,
/// a = after the move, n = after the new tile. 0 = the new tile landed there, 1 = the move put the largest tile left under
/// the top row there (or one as large), 2 = the move put a smaller tile there, 3 = a tile slid along the top row. None = no refill.
static STMAX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(16);
fn refill(before: Board, a: Board, n: Board) -> Option<usize> { if cell(before, 0) != max_exp(before) || max_exp(before) < 9 || max_exp(before) > STMAX.load(std::sync::atomic::Ordering::Relaxed) { return None; }
    for c in 1..4 { if cell(before, c) != 0 || cell(n, c) == 0 { continue; }
        if cell(a, c) == 0 { return Some(0); }
        if a & 0xFFFF != before & 0xFFFF && (0..4).filter(|&q| cell(a, q) != 0).count() <= (0..4).filter(|&q| cell(before, q) != 0).count() { return Some(3); }
        let rest = (4..16).map(|q| cell(a, q)).max().unwrap(); return Some(if cell(a, c) >= rest { 1 } else { 2 }); }
    None }
/// how a full top row (largest tile in the corner) gets an open cell: before = board to move, d = the move, a = after it.
/// 0 = a merge along the top row while it held the four largest tiles (the carry), 1 = a merge along the top row while a
/// larger tile than its smallest stood below (hollow merge), 2 = a drop (down), 3 = a slide to the right. None = it stays full.
fn opening(before: Board, d: usize, a: Board) -> Option<usize> { if cell(before, 0) != max_exp(before) || max_exp(before) < 9 || max_exp(before) > STMAX.load(std::sync::atomic::Ordering::Relaxed) || !(0..4).all(|q| cell(before, q) != 0) || (0..4).all(|q| cell(a, q) != 0) { return None; }
    Some(if d == DOWN { 2 } else if d == RIGHT { 3 } else if shape(before)[4] { 0 } else { 1 }) }
fn row_locked(b: Board, r: usize) -> bool { (0..4).all(|c| cell(b, 4 * r + c) != 0) && (0..3).all(|c| cell(b, 4 * r + c) != cell(b, 4 * r + c + 1)) }
/// tile mass in order along the chain (reading order), stopping at the first tile larger than the one before it or at a hole
fn chain_mass(b: Board) -> u64 { let mut m = 0u64; let mut prev = 16u32;
    for i in 0..16 { let e = cell(b, i); if e == 0 || e > prev { break; } m += val(e); prev = e; } m }
fn empties(b: Board) -> u64 { (0..16).filter(|&i| cell(b, i) == 0).count() as u64 }
fn pairs(b: Board) -> u64 { let mut s = 0u64;
    for r in 0..4 { for c in 0..4 { let e = cell(b, 4 * r + c); if e == 0 { continue; }
        if c < 3 && cell(b, 4 * r + c + 1) == e { s += val(e); } if r < 3 && cell(b, 4 * r + 4 + c) == e { s += val(e); } } } s }

/// technique 2, the sorted register: in a row a tile must not stand to the right of a smaller one, in a column not under a
/// smaller one (it cannot merge toward the corner until the small one is gone). Returns the mass of the tiles out of order.
fn disorder(b: Board) -> u64 { let mut s = 0u64;
    for r in 0..4 { for c in 0..3 { let (x, y) = (cell(b, 4 * r + c), cell(b, 4 * r + c + 1)); if y > x && x != 0 { s += val(y) - val(x); } } }
    for c in 0..4 { for r in 0..3 { let (x, y) = (cell(b, 4 * r + c), cell(b, 4 * r + 4 + c)); if y > x && x != 0 { s += val(y) - val(x); } } }
    s }
/// the snake: the chain runs along the top row from the corner, comes back along the second row, and so on
const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
fn snake_mass(b: Board) -> u64 { let mut m = 0u64; let mut prev = 16u32;
    for &i in &SNAKE { let e = cell(b, i); if e == 0 || e > prev { break; } m += val(e); prev = e; } m }
/// mass out of order along the snake (a tile after a smaller one), and in the columns of the two upper rows
fn snake_disorder(b: Board) -> u64 { let mut s = 0u64;
    for w in SNAKE.windows(2) { let (x, y) = (cell(b, w[0]), cell(b, w[1])); if y > x && x != 0 { s += val(y) - val(x); } }
    s }
/// technique 6, the entry cell: the tile right after the ordered part of the snake must not be larger than the one before
/// it (a small tile sits on the cell where the next chain tile has to go). Returns the mass that waits behind the blocker.
fn blocked(b: Board) -> u64 { let mut prev = 16u32; let mut i = 0;
    while i < 16 { let e = cell(b, SNAKE[i]); if e == 0 || e > prev { break; } prev = e; i += 1; }
    if i >= 16 || cell(b, SNAKE[i]) == 0 { return 0; }
    // everything after the blocker that is at least as large as the blocker's predecessor could not join the chain
    (i..16).map(|j| cell(b, SNAKE[j])).filter(|&e| e > prev).map(val).sum() }
/// technique 7, the register only receives at its small end: in the two upper rows (the first eight cells of the snake)
/// a tile after a smaller one is locked in. Returns the full mass of the tiles that stand behind a smaller one there.
fn register_break(b: Board) -> u64 { let mut s = 0u64; let mut low = 16u32;
    for &i in &SNAKE[0..8] { let e = cell(b, i); if e == 0 { continue; } if e > low { s += val(e); } else { low = e; } } s }
/// technique 8 (soft form), the big end of the second row stands at the turn: the cell under the end of the top row must
/// hold the largest tile of the second row. Returns what is missing there (the largest tile of the row minus that cell).
fn turn_gap(b: Board) -> u64 { let mx = (4..8).map(|i| cell(b, i)).max().unwrap(); val(mx) - val(cell(b, 7)) }
/// technique 9, the turn must not be inverted: the end of the top row must be at least as large as the tile under it
/// (the large end of the second row). A small tile on the end of the top row can only grow by a merge from below, and the
/// second row's large end stands in the way. Returns the mass that is the wrong way round at the two turns of the snake.
fn turn_inverted(b: Board) -> u64 { let mut s = 0u64;
    let (a, c) = (cell(b, 3), cell(b, 7)); if c > a { s += val(c) - val(a); }
    s }
/// technique 11, the second row is packed against the turn: number of tiles of the second row with an empty cell on their
/// right. (With the top row packed left and the second row packed right, left and right can never both be dead moves:
/// the fully packed staircase `11 6 1 . / 2 1 . . / 1 . . .` has no rail move and its forced slide loses the corner.)
fn loose_second_row(b: Board) -> u64 { let mut n = 0; let mut hole = false; for c in (4..8).rev() { if cell(b, c) == 0 { hole = true; } else if hole { n += 1; } } n }
/// mass out of order inside the top row (a tile behind a smaller one)
fn register_top_disorder(b: Board) -> u64 { let mut s = 0u64; let mut low = 16u32; for i in 0..4 { let e = cell(b, i); if e == 0 { continue; } if e > low { s += val(e); } else { low = e; } } s }
/// technique 23, twins must be able to meet: for every value that stands twice or more on the board, the distance in moves
/// between its two closest tiles beyond touching, times the value. Unmerged twins far apart are waste: each one holds a cell.
fn twin_distance(b: Board) -> u64 { let mut s = 0u64;
    for e in 1..15u32 { let pos: Vec<usize> = (0..16).filter(|&i| cell(b, i) == e).collect(); if pos.len() < 2 { continue; }
        let mut best = 99i32; for x in 0..pos.len() { for y in x + 1..pos.len() { let d = (pos[x] as i32 / 4 - pos[y] as i32 / 4).abs() + (pos[x] as i32 % 4 - pos[y] as i32 % 4).abs(); if d < best { best = d; } } }
        s += (best - 1).max(0) as u64 * val(e); } s }
/// features of one row (16 bits, cell k = nibble k), read once from a table in place of loops over the cells (2026-11-17, speed):
/// fm, fok: tile mass in order from cell 0 to cell 3 and whether the whole row is in order and full; rm, rok: the same from
/// cell 3 to cell 0; fd, rd: mass out of order in each direction; hp: touching twins; gap: largest tile minus cell 3;
/// mx: largest exponent; ord: the tiles are in order from cell 0 (holes skipped); nz: tiles; loose: tiles with a hole on their right
#[derive(Clone, Copy, Default)]
struct RowF { fm: u32, rm: u32, fd: u32, rd: u32, hp: u32, gap: u32, mx: u8, nz: u8, loose: u8, fok: bool, rok: bool, ord: bool }
fn row_feats() -> Box<[RowF; 65536]> { let v: Vec<RowF> = (0..65536u32).map(|row| { let c = [row & 15, (row >> 4) & 15, (row >> 8) & 15, (row >> 12) & 15];
    let scan = |o: [usize; 4]| { let (mut m, mut prev, mut k) = (0u64, 16u32, 0usize); while k < 4 { let e = c[o[k]]; if e == 0 || e > prev { break; } m += val(e); prev = e; k += 1; } (m as u32, k == 4) };
    let dis = |o: [usize; 4]| { let mut s = 0u64; for k in 0..3 { let (x, y) = (c[o[k]], c[o[k + 1]]); if y > x && x != 0 { s += val(y) - val(x); } } s as u32 };
    let (fm, fok) = scan([0, 1, 2, 3]); let (rm, rok) = scan([3, 2, 1, 0]);
    let hp = (0..3).filter(|&k| c[k] != 0 && c[k] == c[k + 1]).map(|k| val(c[k])).sum::<u64>() as u32;
    let mx = *c.iter().max().unwrap(); let gap = (val(mx) - val(c[3])) as u32;
    let ord = { let mut prev = 16u32; let mut ok = true; for k in 0..4 { let e = c[k]; if e == 0 { continue; } if e > prev { ok = false; } prev = e; } ok };
    let loose = { let mut n = 0u8; let mut hole = false; for k in (0..4).rev() { if c[k] == 0 { hole = true; } else if hole { n += 1; } } n };
    RowF { fm, rm, fd: dis([0, 1, 2, 3]), rd: dis([3, 2, 1, 0]), hp, gap, mx: mx as u8, nz: c.iter().filter(|&&e| e != 0).count() as u8, loose, fok, rok, ord } }).collect(); v.into_boxed_slice().try_into().ok().unwrap() }
/// val(y) - val(x) when tile y stands after a smaller tile x (x not empty), else 0: index x << 4 | y
static BD: [u32; 256] = { let mut t = [0u32; 256]; let mut x = 1; while x < 16 { let mut y = x + 1; while y < 16 { t[x << 4 | y] = (1u32 << y) - (1u32 << x); y += 1; } x += 1; } t };
/// version 30, monotone lines (the published hand-made evaluation of the strongest rule players, Robert Xiao's 2048 AI of 2014,
/// written here from its description, no code taken): every row and every column is a line; a line is good when it has empty
/// cells, equal neighbours ready to merge, and its tiles in order in ONE of the two directions (whichever is cheaper), and
/// when it does not hold a heap of large exponents. No corner and no fixed formation: the snake, the parallel rows and
/// the staircase all read as lines in order. A board with no move is worth 0, every other board `lost` per line (8 lines) plus its lines: the offset must
/// stay above the price of the large exponents, or a live board reads worse than a dead one (first run, 2026-11-18: 200,000 for the whole board gave the 2048 in 25%).
/// Added 2026-11-18 (technique 39, the chain inside the lines): `wsmooth` is charged per step of exponent between two tiles
/// that touch in the line, and `wstep` is paid for a tile that touches a tile exactly twice its size (one merge away from
/// a cascade). The plain lines let the board fill with tiles in order that cannot meet (`12 10 7 2 / 9 8 6 3 / 7 6 5 2`).
fn line_table(we: f64, wm: f64, wmono: f64, wsum: f64, pm: f64, ps: f64, lost: f64, wsmooth: f64, wstep: f64) -> Vec<f64> { (0..65536u32).map(|row| { let c = [row & 15, (row >> 4) & 15, (row >> 8) & 15, (row >> 12) & 15];
    let (mut sum, mut empty, mut merges, mut prev, mut counter) = (0f64, 0f64, 0f64, 0u32, 0f64);
    for &e in &c { sum += (e as f64).powf(ps); if e == 0 { empty += 1.0; } else { if prev == e { counter += 1.0; } else if counter > 0.0 { merges += 1.0 + counter; counter = 0.0; } prev = e; } }
    if counter > 0.0 { merges += 1.0 + counter; }
    let (mut ml, mut mr) = (0f64, 0f64);
    for i in 1..4 { let (x, y) = ((c[i - 1] as f64).powf(pm), (c[i] as f64).powf(pm)); if c[i - 1] > c[i] { ml += x - y; } else { mr += y - x; } }
    let (mut rough, mut steps) = (0f64, 0f64);
    for i in 1..4 { if c[i - 1] != 0 && c[i] != 0 { let d = (c[i - 1] as f64 - c[i] as f64).abs(); rough += d; if d == 1.0 { steps += c[i - 1].min(c[i]) as f64; } } }
    lost + we * empty + wm * merges - wmono * ml.min(mr) - wsum * sum - wsmooth * rough + wstep * steps }).collect() }
/// up to four moves, without a heap allocation
#[derive(Clone, Copy)]
struct Mv4 { n: usize, m: [(usize, Board); 4] }
impl Mv4 { fn new() -> Self { Mv4 { n: 0, m: [(0, 0); 4] } } #[inline(always)] fn push(&mut self, d: usize, a: Board) { self.m[self.n] = (d, a); self.n += 1; } #[inline(always)] fn s(&self) -> &[(usize, Board)] { &self.m[..self.n] } }
struct Player { hand: Option<Box<Player>>, lhand: u32, spec: u8, pcut: f64, lt: Option<g2048::fastline::Tab31>, lsh: Option<g2048::fastline::Shapes>, rf: Box<[RowF; 65536]>, ml: Vec<f64>, sq: Vec<f64>, lstages: Vec<u32>, fast: bool, need_mx: bool, no4: usize, feed: u64, wsh: f64, lift: bool, wdef: f64, dropk: bool, soft: f64, wto: f64, wst: f64, wst3: f64, wdiag: f64, wcorner: f64, par: u32, v: usize, t: Tables, w2: f64, w6: f64, w7: f64, w8: f64, w9: f64, w11: f64, w14: f64, wv: f64, wh: f64, we: f64, h1: f64, wfeed: f64, gamma: f64, hole_breaks: bool, reg: usize, off1: f64, wemp: f64, wempabs: f64, wpair: f64, turnfill: bool, tf_any: u32, reopen: bool, reopen_min: u32, w16: f64, w17: f64, w18: f64, w23: f64, down_ok: bool, cdisc: f64, coff: f64, clen: usize, cwhen: u64, margin: f64, off: f64, tiles_ahead: usize, deep_empties: u64 }
impl Player {
    /// the technique score of a board after a move
    fn score(&self, a: Board) -> f64 {
        if self.v >= 30 { return self.score4(a); }
        let mx = val(max_exp(a));
        // version 25, runs along the snake: the board read along the snake is a sequence of descending runs (the chain, then what
        // stands behind the first tile out of order, and so on). Every break of the order discounts everything behind it: a
        // sorted register at every level, the working rows included.
        if self.v == 25 { let (mut sc, mut w, mut prev) = (0f64, 1f64, 16u32);
            for &i in &SNAKE { let e = cell(a, i); if e == 0 { if self.hole_breaks { prev = 0; } continue; } if e > prev { w *= self.gamma; } sc += val(e) as f64 * w; prev = e; }
            return sc + 0.25 * mx as f64 * empties(a) as f64 / 16.0 + 0.5 * pairs(a) as f64 - self.w8 * turn_gap(a) as f64; }
        // version 22, parallel rows with the feed at the end (the master's line `10 9 7 3 / 5 6 4 3`): both rows run from the left,
        // the top row is fed at its end by the cell under it, which must hold a tile not larger than the end tile.
        if self.v == 22 { let feed = { let (t, u) = (cell(a, 3), cell(a, 7)); if u > t && t != 0 { val(u) - val(t) } else { 0 } };
            return chain_mass(a) as f64 + 0.25 * mx as f64 * empties(a) as f64 / 16.0 + 0.5 * pairs(a) as f64 - self.w2 * disorder(a) as f64 - self.wfeed * feed as f64; }
        // version 21, mass moves up: every tile wants to merge into the row above (to stand under its twin and be pressed up), so
        // a tile is worth more the higher it stands; the top row must stay in order with the largest tile in the corner; a tile
        // standing under its twin is worth half of what its merge will bring; room to slide counts.
        if self.v == 21 { let h = [1.0, self.h1, self.h1 * self.h1, self.h1 * self.h1 * self.h1]; let mut s = 0f64;
            for r in 0..4 { for c in 0..4 { let e = cell(a, 4 * r + c); if e == 0 { continue; } s += val(e) as f64 * h[r];
                if r < 3 && cell(a, 4 * r + 4 + c) == e { s += 0.5 * val(e) as f64 * (h[r] - h[r + 1]); } } }
            if cell(a, 0) != max_exp(a) { s -= mx as f64; }
            return s - self.w17 * register_top_disorder(a) as f64 + self.we * mx as f64 * empties(a) as f64 / 16.0 - self.w2 * disorder(a) as f64; }
        // version 20, the twin rails (read from the master's line from `10 8 5 3 / . 3 4 6`): the top row is a counter fed at its end;
        // the rows below are slid left and right until a tile stands under its twin, then pressed up. What counts: the top row
        // in order, tiles standing under their twin, twins side by side in the lower rows, room to slide.
        if self.v >= 20 { let mut top = 0u64; let mut prev = 16u32; for i in 0..4 { let e = cell(a, i); if e == 0 || e > prev { break; } top += val(e); prev = e; }
            let (mut vt, mut ht) = (0u64, 0u64);
            for r in 0..3 { for c in 0..4 { let e = cell(a, 4 * r + c); if e != 0 && cell(a, 4 * r + 4 + c) == e { vt += val(e); } } }
            for r in 1..4 { for c in 0..3 { let e = cell(a, 4 * r + c); if e != 0 && cell(a, 4 * r + c + 1) == e { ht += val(e); } } }
            return top as f64 + self.wv * vt as f64 + self.wh * ht as f64 + self.we * mx as f64 * empties(a) as f64 / 16.0 - self.w2 * disorder(a) as f64; }
        if self.fast { return self.score4(a); }
        if self.v >= 4 { return snake_mass(a) as f64 + self.wemp * mx as f64 * empties(a) as f64 / 16.0 + self.wempabs * empties(a) as f64 + self.wpair * pairs(a) as f64 - self.w2 * snake_disorder(a) as f64
            - if self.v >= 6 { self.w6 * blocked(a) as f64 } else { 0.0 } - if self.v >= 7 { self.w7 * register_break(a) as f64 } else { 0.0 }
            - if self.v >= 8 { self.w8 * turn_gap(a) as f64 } else { 0.0 } - if self.v >= 9 { self.w9 * turn_inverted(a) as f64 } else { 0.0 }
            - if self.v >= 11 { self.w11 * loose_second_row(a) as f64 * mx as f64 / 128.0 } else { 0.0 }
            + if self.v >= 14 { self.w14 * (1..4).filter(|&r| cell(a, 4 * r) != 0).count() as f64 * mx as f64 / 64.0 } else { 0.0 }
            + self.w16 * (0..4).filter(|&i| cell(a, i) != 0).count() as f64 * mx as f64 / 16.0 - self.w17 * register_top_disorder(a) as f64
            + self.w18 * (4..8).filter(|&i| cell(a, i) != 0).count() as f64 * mx as f64 / 16.0 - if self.w23 != 0.0 { self.w23 * twin_distance(a) as f64 } else { 0.0 }; }
        chain_mass(a) as f64 + 0.25 * mx as f64 * empties(a) as f64 / 16.0 + 0.5 * pairs(a) as f64 - if self.v >= 2 { self.w2 * disorder(a) as f64 } else { 0.0 }
    }
    /// the snake score (versions 4 to 19) from the row table: the same numbers as the loops in `score`, in the same order
    #[inline(always)] fn score4(&self, a: Board) -> f64 { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::SCORE, a, || self.score4_0(a)) }
    #[inline(always)] fn score4_0(&self, a: Board) -> f64 { let f = &*self.rf;
        // version 31, learned lines (--ltab FILE): the same eight line reads as version 30 from a table that was learned (the first
        // 65,536 numbers of the file), plus the nine 2x2 squares read in a second table (the next 65,536 numbers; index = the four
        // exponents, top left, top right, bottom left, bottom right, low nibble first). f32 little endian. A dead board is 0.
        // --lstages E1,E2,...: the file holds one pair of tables per stage (65,536 lines then 65,536 squares, stages in order);
        // the stage of a board is the number of listed exponents that its largest tile has reached.
        if self.v == 31 { if let Some(sh) = &self.lsh { return sh.full(a) as f64; }   // --lshapes: the value band by band (src/fastline.rs)
            let ta = transpose(a);
            let st = if self.lstages.is_empty() { 0 } else { let m = f[(a & 0xFFFF) as usize].mx.max(f[((a >> 16) & 0xFFFF) as usize].mx).max(f[((a >> 32) & 0xFFFF) as usize].mx).max(f[(a >> 48) as usize].mx) as u32; self.lstages.iter().filter(|&&e| m >= e).count() };
            let l = &self.ml[st * 65536..(st + 1) * 65536];
            let mut v = l[(a & 0xFFFF) as usize] + l[((a >> 16) & 0xFFFF) as usize] + l[((a >> 32) & 0xFFFF) as usize] + l[(a >> 48) as usize]
                + l[(ta & 0xFFFF) as usize] + l[((ta >> 16) & 0xFFFF) as usize] + l[((ta >> 32) & 0xFFFF) as usize] + l[(ta >> 48) as usize];
            if !self.sq.is_empty() { let q = &self.sq[st * 65536..(st + 1) * 65536]; for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((a >> sh) & 0xFF) | (((a >> (sh + 16)) & 0xFF) << 8); v += q[i as usize]; } } }
            return v; }
        if self.v == 30 { let l = &self.ml[..]; let ta = transpose(a);
            return l[(a & 0xFFFF) as usize] + l[((a >> 16) & 0xFFFF) as usize] + l[((a >> 32) & 0xFFFF) as usize] + l[(a >> 48) as usize]
                + l[(ta & 0xFFFF) as usize] + l[((ta >> 16) & 0xFFFF) as usize] + l[((ta >> 32) & 0xFFFF) as usize] + l[(ta >> 48) as usize]; }
        let (f0, f1, f2, f3) = (&f[(a & 0xFFFF) as usize], &f[((a >> 16) & 0xFFFF) as usize], &f[((a >> 32) & 0xFFFF) as usize], &f[(a >> 48) as usize]);
        // every term that uses the largest tile has weight 0 when need_mx is false, so any value gives the same sum
        let mx = if self.need_mx { val(f0.mx.max(f1.mx).max(f2.mx).max(f3.mx) as u32) as f64 } else { 0.0 };
        let (c3, c7, c4, c8, c11, c15) = ((a >> 12) & 15, (a >> 28) & 15, (a >> 16) & 15, (a >> 32) & 15, (a >> 44) & 15, (a >> 60) & 15);
        let mut sm = f0.fm as u64;
        if f0.fok && c7 != 0 && c7 <= c3 { sm += f1.rm as u64;
            if f1.rok && c8 != 0 && c8 <= c4 { sm += f2.fm as u64;
                if f2.fok && c15 != 0 && c15 <= c11 { sm += f3.rm as u64; } } }
        // technique 28, feed the end (--feed G): when the end of the full top row is smaller than the largest tile of the second row
        // by G doublings or more, the chain cannot go on through the turn. The second row is then a shuttle that brings twins
        // under the tiles of the top row (the master's play: right, up, right, up, the end tile grows from the column under it).
        // In that state the second row is not asked to stand in snake order and its large end is not asked to stand at the turn.
        let caseb = self.feed > 0 && f0.nz == 4 && c3 + self.feed <= f1.mx as u64;
        let sd = f0.fd as u64 + BD[(c3 << 4 | c7) as usize] as u64 + if caseb { 0 } else { f1.rd as u64 } + BD[(c4 << 4 | c8) as usize] as u64 + f2.fd as u64 + BD[(c11 << 4 | c15) as usize] as u64 + f3.rd as u64;
        let ta = transpose(a);
        let pr = (f0.hp + f1.hp + f2.hp + f3.hp) as u64 + (f[(ta & 0xFFFF) as usize].hp + f[((ta >> 16) & 0xFFFF) as usize].hp + f[((ta >> 32) & 0xFFFF) as usize].hp + f[(ta >> 48) as usize].hp) as u64;
        let em = count_empty(a) as f64;
        // technique 32, the soft chain (--soft P): a tile larger than the one before it does not end the chain. Everything from
        // it on counts for (smaller / larger)^P of its mass. A blocking tile then pays step by step as it grows toward the
        // tile behind it (the master feeds the end of the top row until the second row can come through the turn).
        let smf = if self.soft > 0.0 { let (mut m, mut w, mut prev) = (0f64, 1f64, 16u32);
            for &i in &SNAKE { let e = cell(a, i); if e == 0 { break; } if e > prev { w *= (0.5f64).powf(self.soft * (e - prev) as f64); } m += w * val(e) as f64; prev = e; } m } else { sm as f64 };
        // technique 38 (--par 1 or 2), parallel rows: the rows are all read from the left (the second row's large end under the corner,
        // the master's formation in the last stage: `14 13 12 11 / 10 9 8 6`). A finished tile of the second row crosses with one
        // slide to the right and merges up into the end of the top row. 1 = this reading only, 2 = the better of the two readings.
        let smf = if self.par > 0 { let (c12, ) = ((a >> 48) & 15, );
            let mut sp = f0.fm as u64;
            if f0.fok && c4 != 0 && c4 <= c3 { sp += f1.fm as u64; if f1.fok && c8 != 0 && c8 <= c7 { sp += f2.fm as u64; if f2.fok && c12 != 0 && c12 <= c11 { sp += f3.fm as u64; } } }
            let dp = f0.fd as u64 + BD[(c3 << 4 | c4) as usize] as u64 + f1.fd as u64 + BD[(c7 << 4 | c8) as usize] as u64 + f2.fd as u64 + BD[(c11 << 4 | c12) as usize] as u64 + f3.fd as u64;
            let gp = val(f1.mx as u32) - val(c4 as u32);
            // the snake's own disorder and turn terms are subtracted further down: add them back here so that only one reading is charged
            let snake = smf - self.w2 * sd as f64 - if self.v >= 8 && !caseb { self.w8 * f1.gap as f64 } else { 0.0 };
            let parv = sp as f64 - self.w2 * dp as f64 - if self.v >= 8 { self.w8 * gp as f64 } else { 0.0 };
            let pick = if self.par == 1 { parv } else { f64::max(snake, parv) };
            pick + self.w2 * sd as f64 + if self.v >= 8 && !caseb { self.w8 * f1.gap as f64 } else { 0.0 } } else { smf };
        smf + self.wemp * mx * em / 16.0 + self.wempabs * em + self.wpair * pr as f64 - self.w2 * sd as f64
            - if self.v >= 8 && !caseb { self.w8 * f1.gap as f64 } else { 0.0 }
            - if self.v >= 9 && self.w9 != 0.0 { self.w9 * turn_inverted(a) as f64 } else { 0.0 }
            - if self.wto != 0.0 && cell(a, 0) != 0 { self.wto * (4 - f0.nz) as f64 } else { 0.0 }
            // technique 34, the staircase (--wst W): a tile of the second row that is one size under the tile above it is a feeder
            // ready for its carry (the master's formation after a big merge: `12 7 6 4 / 4 6 5 3`). It counts W of its mass.
            + if self.wst != 0.0 { let mut st = 0u64; for c in 0..4 { let (t, u) = (cell(a, c), cell(a, 4 + c)); if u != 0 && u + 1 == t { st += val(u); } } self.wst * st as f64 } else { 0.0 }
            // technique 37 (--wcorner W), the way back to the corner: when the largest tile is not in the corner, every step it stands
            // away from it (rows plus columns) costs W of its mass. (The games that die before the 2048, 7% at every depth, are games
            // in which a forced move took the largest tile out of the corner in the opening and it never came back.)
            - if self.wcorner != 0.0 { let m = f0.mx.max(f1.mx).max(f2.mx).max(f3.mx) as u32; if cell(a, 0) == m { 0.0 } else { let mut d = 9usize; for q in 0..16 { if cell(a, q) == m { d = d.min(q / 4 + q % 4); } } self.wcorner * (d as u64 * val(m)) as f64 } } else { 0.0 }
            // technique 35 (--wst3 W): the same one row lower, a tile of the third row one size under the tile of the second row above it
            + if self.wst3 != 0.0 { let mut st = 0u64; for c in 0..4 { let (t, u) = (cell(a, 4 + c), cell(a, 8 + c)); if u != 0 && u + 1 == t { st += val(u); } } self.wst3 * st as f64 } else { 0.0 }
            // technique 36 (--wdiag W): a tile of the second row equal to the top tile one column away: one slide of the second row
            // brings the twin under it (the master's shuttle)
            + if self.wdiag != 0.0 { let mut dg = 0u64; for c in 0..4 { let u = cell(a, 4 + c); if u == 0 || u == cell(a, c) { continue; } if (c > 0 && cell(a, c - 1) == u) || (c < 3 && cell(a, c + 1) == u) { dg += val(u); } } self.wdiag * dg as f64 } else { 0.0 }
            - if self.wdef != 0.0 && f0.nz == 4 { let m = cell(a, 0).min(cell(a, 1)).min(cell(a, 2)).min(cell(a, 3)); let mut d = 0u64; for q in 4..16 { let e = cell(a, q); if e > m { d += val(e) - val(m); } } self.wdef * d as f64 } else { 0.0 }
            + if caseb && self.wsh != 0.0 { let mut sh = 0u64; for c in 0..4 { let t = cell(a, c); for q in 4..8 { if q != 4 + c && cell(a, q) == t { sh += val(t); break; } } } self.wsh * sh as f64 } else { 0.0 }
            - if self.v >= 11 && self.w11 != 0.0 { self.w11 * f1.loose as f64 * mx / 128.0 } else { 0.0 }
            + if self.v >= 14 && self.w14 != 0.0 { self.w14 * (1..4).filter(|&r| cell(a, 4 * r) != 0).count() as f64 * mx / 64.0 } else { 0.0 }
            + if self.w16 != 0.0 { self.w16 * f0.nz as f64 * mx / 16.0 } else { 0.0 }
            + if self.w18 != 0.0 { self.w18 * f1.nz as f64 * mx / 16.0 } else { 0.0 } }
    /// the moves that keep the rails on board b (all legal moves if none does)
    fn allowed(&self, b: Board) -> Vec<(usize, Board)> { if self.fast { let x = [self.t.mv(b, 0).0, self.t.mv(b, 1).0, self.t.mv(b, 2).0, self.t.mv(b, 3).0]; return self.allowed4(b, &x).s().to_vec(); }
        let legal: Vec<(usize, Board)> = [UP, LEFT, RIGHT, DOWN].iter().map(|&d| (d, self.t.mv(b, d).0)).filter(|x| x.1 != b).collect();
        let row0 = |x: Board| x & 0xFFFF;
        let row1 = |x: Board| (x >> 16) & 0xFFFF;
        // technique 8, one-way rows: the second row of the snake only moves toward the turn (to the right). Left is a rail
        // move only when it leaves the second row as it is. (Seen in the lost games: `1 2 5 5` merged to the left gives
        // `1 2 6 .`, the 64 one cell from the turn and the turn cell open to a small tile.)
        // technique 14, the wall: a full left column under the corner keeps the corner when the board is pressed down. With the wall
        // standing, down is a rail move if it leaves the corner and the wall where they are (the tiles of the top row come back
        // with the next up, in the same order). The master builds such a wall of small tiles right after every big merge.
        let col0 = |x: Board| x & 0x000F_000F_000F_000F; let wall = (0..4).all(|r| cell(b, 4 * r) != 0);
        let _ = row1; let mut al: Vec<(usize, Board)> = legal.iter().copied().filter(|&(d, a)| d == UP || d == LEFT || (d == RIGHT && row0(a) == row0(b)) || (d == DOWN && if self.v >= 14 { wall && col0(a) == col0(b) && self.down_ok } else { row0(a) == row0(b) })).collect();
        // technique 13, the top row only takes tiles in order: a move that puts a tile into the top row behind a smaller one
        // (an up that lifts the large end of the second row into a hole after a small tile) is not a rail move, as long as
        // another rail move exists.
        if self.v >= 13 { let ordered = |x: Board| { let mut prev = 16u32; let mut ok = true; for i in 0..4 { let e = cell(x, i); if e == 0 { continue; } if e > prev { ok = false; } prev = e; } ok };
            if ordered(b) { let keep: Vec<(usize, Board)> = al.iter().copied().filter(|&(_, a)| ordered(a)).collect(); if !keep.is_empty() { al = keep; } } }
        // technique 26, the register only receives at its small end: a move that locks more mass behind a smaller tile in the
        // first `reg` cells of the snake is not a rail move while another rail move exists. (The games die at the carry with
        // every tile of the chain on the board and out of order: tile sum at the death 4,048 for a largest tile of 2048.)
        if self.reg > 0 { let brk = |x: Board| { let mut s = 0u64; let mut low = 16u32; for &i in &SNAKE[0..self.reg] { let e = cell(x, i); if e == 0 { continue; } if e > low { s += val(e); } else { low = e; } } s };
            let b0 = brk(b); let keep: Vec<(usize, Board)> = al.iter().copied().filter(|&(_, a)| brk(a) <= b0).collect(); if !keep.is_empty() { al = keep; } }
        if al.is_empty() { legal } else { al } }
    /// technique 5, an answer to every new tile: the value of a move is what the board is worth after the new tile and my best
    /// reply, averaged over the new tiles (a dead board is worth nothing)
    /// the same, looking n new tiles ahead (n = 1 is `answered`); only when few cells are empty, where a new tile decides
    /// `allowed` from the four moves of b (x[d] = the board after direction d), without a heap allocation; same list, same order
    #[inline(always)] fn allowed4(&self, b: Board, x: &[Board; 4]) -> Mv4 { let (al, _) = self.kept(b, x); let mut m = Mv4::new(); for d in [UP, LEFT, RIGHT, DOWN] { if al >> d & 1 != 0 { m.push(d, x[d]); } } m }
    /// which of the four moves x[d] of board b2 `allowed` keeps (bit d, d = LEFT, RIGHT, UP, DOWN), and how many of them are rail moves
    #[inline(always)] fn kept(&self, b2: Board, x: &[Board; 4]) -> (u32, u32) { let r0 = b2 & 0xFFFF;
        let lg = (x[0] != b2) as u32 | ((x[1] != b2) as u32) << 1 | ((x[2] != b2) as u32) << 2 | ((x[3] != b2) as u32) << 3;
        if self.v >= 30 { return (lg, 2); }   // monotone lines: every legal move is a candidate, none is discounted
        let railc = 1 << UP | 1 << LEFT | ((x[RIGHT] & 0xFFFF == r0) as u32) << RIGHT | ((x[DOWN] & 0xFFFF == r0) as u32) << DOWN;
        let filt = if self.v >= 14 { let c0 = 0x000F_000F_000F_000Fu64; let wall = (0..4).all(|r| cell(b2, 4 * r) != 0);
            (railc & !(1 << DOWN)) | ((wall && x[DOWN] & c0 == b2 & c0 && self.down_ok) as u32) << DOWN } else { railc };
        let mut al = lg & filt;
        if self.v >= 13 && self.rf[r0 as usize].ord { let f = &*self.rf;
            let keep = al & (f[(x[0] & 0xFFFF) as usize].ord as u32 | (f[(x[1] & 0xFFFF) as usize].ord as u32) << 1 | (f[(x[2] & 0xFFFF) as usize].ord as u32) << 2 | (f[(x[3] & 0xFFFF) as usize].ord as u32) << 3);
            if keep != 0 { al = keep; } }
        if self.reg > 0 { let brk = |y: Board| { let mut s = 0u64; let mut low = 16u32; for &i in &SNAKE[0..self.reg] { let e = cell(y, i); if e == 0 { continue; } if e > low { s += val(e); } else { low = e; } } s };
            let b0 = brk(b2); let mut keep = 0u32; for d in 0..4 { if al >> d & 1 != 0 && brk(x[d]) <= b0 { keep |= 1 << d; } } if keep != 0 { al = keep; } }
        // technique 29 (--lift), the open cells of the top row are kept for the large tiles: an up that fills an open cell of the
        // top row with a tile smaller than the largest tile left in the second row is not a rail move while another one exists.
        // (33% of the last onsets of a blocked end: `11 10 9 . / 2 4 5 2` up gives `11 10 9 2 / 3 5 5 .`, the 4 stands where a 64 must go.)
        if self.lift && al >> UP & 1 != 0 && al != 1 << UP { let y = x[UP]; let m2 = self.rf[((y >> 16) & 0xFFFF) as usize].mx as u32;
            if (0..4).any(|c| cell(b2, c) == 0 && cell(y, c) != 0 && cell(y, c) < m2) { al &= !(1 << UP); } }
        if al == 0 { al = lg; }
        (al, (al & railc).count_ones()) }
    /// `answered` on the fast path: the four moves after each new tile come from one row and one column read (Tables::spawned
    /// and mv4), the kept moves are a bit mask, the score comes from the row table. Same numbers as the reference code.
    fn leaf(&self, a: Board, skip4: bool) -> f64 { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::LEAF + skip4 as usize, a, || self.leaf_0(a, skip4)) }
    /// which compiled copy of the look-ahead is valid for this player (0 = the general code); written by runs/speed_apply_spec.py
    fn spec_pick(&self) -> u8 { if self.lsh.is_some() { return 32; } if self.v == 30 || (self.v == 31 && self.sq.is_empty() && self.lstages.is_empty()) { return 30; } if self.v == 31 && self.lt.is_some() { return 31; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 1; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 2; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 3; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 4; } if self.v == 13 && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 5; } if self.v == 13 && !(self.feed > 0) && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 6; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 7; } if self.v == 13 && !(self.feed > 0) && !self.lift && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.off1 == 1.0 && self.deep_empties >= 16 { return 8; } if self.v == 13 && !(self.feed > 0) && !self.lift && !(self.reg > 0) && !self.need_mx && !(self.soft > 0.0) && !(self.wto != 0.0) && !(self.wdef != 0.0) && !(self.w9 != 0.0) && !(self.w16 != 0.0) && !(self.w18 != 0.0) && self.wemp == 0.0 && self.deep_empties >= 16 { return 9; } 0 }
    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { match self.spec { 32 => unsafe { self.lsh.as_ref().unwrap_unchecked() }.leaf(&self.t, a, skip4), 30 => g2048::fastline::leaf30(&self.t, &self.ml, a, skip4), 31 => unsafe { self.lt.as_ref().unwrap_unchecked() }.leaf(&self.t, a, skip4), 1 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 2 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 3 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 4 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 5 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 6 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 7 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 8 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } 9 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.leaf_b(a, skip4) } _ => self.leaf_b(a, skip4) } }
    #[inline(always)] fn leaf_b(&self, a: Board, skip4: bool) -> f64 { let sp = self.t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);
        let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] };
        let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
        while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1;
            for &(e, w) in tiles { let b2 = a | e << (4 * i); tot += w;
                let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }
                let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; best = f64::max(best, self.score4(x[d])); }
                sum += w * if nr == 0 { self.off * best } else if nr == 1 { self.off1 * best } else { best }; } }
        if tot > 0.0 { sum / tot } else { self.score4(a) } }
    /// `ahead` on the fast path
    /// --no4 L: from the L-th new tile of the look-ahead on, only the tile 2 is considered (the 4 comes one time in ten and
    /// doubles the work of its level). Default: never.
    fn ahead_f(&self, a: Board, n: usize) -> f64 { if n <= 1 { self.ahead_f_0(a, n) } else { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::AHEAD + n, a, || self.ahead_f_0(a, n)) } }
    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { match self.spec { 30 | 31 | 32 => { unsafe { std::hint::assert_unchecked(self.v >= 30); } self.ahead_f_b(a, n) } 1 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 2 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 3 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 4 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 5 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 6 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 7 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 8 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.off1 == 1.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } 9 => { unsafe { std::hint::assert_unchecked(self.v == 13); std::hint::assert_unchecked(!(self.feed > 0)); std::hint::assert_unchecked(!self.lift); std::hint::assert_unchecked(!(self.reg > 0)); std::hint::assert_unchecked(!self.need_mx); std::hint::assert_unchecked(!(self.soft > 0.0)); std::hint::assert_unchecked(!(self.wto != 0.0)); std::hint::assert_unchecked(!(self.wdef != 0.0)); std::hint::assert_unchecked(!(self.w9 != 0.0)); std::hint::assert_unchecked(!(self.w16 != 0.0)); std::hint::assert_unchecked(!(self.w18 != 0.0)); std::hint::assert_unchecked(self.wemp == 0.0); std::hint::assert_unchecked(self.deep_empties >= 16); } self.ahead_f_b(a, n) } _ => self.ahead_f_b(a, n) } }
    #[inline(always)] fn ahead_f_b(&self, a: Board, n: usize) -> f64 { let skip4 = self.tiles_ahead + 1 - n.min(self.tiles_ahead) >= self.no4;
        if n <= 1 || count_empty(a) as u64 > self.deep_empties { return self.leaf(a, skip4); }
        let sp = self.t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);
        let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] };
        for i in 0..16 { if cell(a, i) != 0 { continue; } for &(e, w) in tiles { let b2 = a | e << (4 * i); tot += w;
            let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }
            let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; best = f64::max(best, self.ahead_f(x[d], n - 1)); }
            sum += w * if nr == 0 { self.off * best } else if nr == 1 { self.off1 * best } else { best }; } }
        if tot > 0.0 { sum / tot } else { self.score4(a) } }
    // the look-ahead of a move with the depth and the cutoff of the schedule (--carries); the usual call when they are those of the command line
    fn ahead_s(&self, a: Board, tiles: usize, pcut: f64) -> f64 {
        if tiles == self.tiles_ahead && pcut == self.pcut { return self.ahead(a, tiles); }
        g2048::fastline::ahead_pcut(&self.t, &|x| self.score4(x), &|x, s4| self.leaf(x, s4), pcut, tiles, self.no4, self.deep_empties, (self as *const Player as u64) ^ (tiles as u64) << 56, a, tiles, 1.0) }
    fn ahead(&self, a: Board, n: usize) -> f64 {
        // --pcut P (versions 30 and 31): a path of probability under P is valued by its score at once (src/fastline.rs)
        if self.pcut > 0.0 && self.v >= 30 { return g2048::fastline::ahead_pcut(&self.t, &|x| self.score4(x), &|x, s4| self.leaf(x, s4), self.pcut, self.tiles_ahead, self.no4, self.deep_empties, self as *const Player as u64, a, n, 1.0); }
        if self.fast { return self.ahead_f(a, n); }
        if n <= 1 || empties(a) > self.deep_empties { return self.answered(a); }
        let (mut sum, mut tot) = (0f64, 0f64);
        for i in 0..16 { if cell(a, i) != 0 { continue; } for (e, w) in [(1u64, 0.9), (2u64, 0.1)] { let b2 = a | e << (4 * i); tot += w;
            let al = self.allowed(b2); if al.is_empty() { continue; }
            let rails = al.iter().any(|&(d, x)| d == UP || d == LEFT || x & 0xFFFF == b2 & 0xFFFF);
            let nr = al.iter().filter(|&&(d, x)| d == UP || d == LEFT || x & 0xFFFF == b2 & 0xFFFF).count();
            let best = al.iter().map(|&(_, x)| self.ahead(x, n - 1)).fold(f64::MIN, f64::max); sum += w * if !rails { self.off * best } else if nr == 1 { self.off1 * best } else { best }; } }
        if tot > 0.0 { sum / tot } else { self.score(a) } }
    fn answered(&self, a: Board) -> f64 { let (mut sum, mut tot) = (0f64, 0f64);
        for i in 0..16 { if cell(a, i) != 0 { continue; } for (e, w) in [(1u64, 0.9), (2u64, 0.1)] { let b2 = a | e << (4 * i); tot += w;
            let al = self.allowed(b2); if al.is_empty() { continue; }
            // a reply outside the rails (the top row moves) is worth half
            let rails = al.iter().any(|&(d, x)| d == UP || d == LEFT || x & 0xFFFF == b2 & 0xFFFF);
            let nr = al.iter().filter(|&&(d, x)| d == UP || d == LEFT || x & 0xFFFF == b2 & 0xFFFF).count();
            let best = al.iter().map(|&(_, x)| self.score(x)).fold(f64::MIN, f64::max); sum += w * if !rails { self.off * best } else if nr == 1 { self.off1 * best } else { best }; } }
        if tot > 0.0 { sum / tot } else { self.score(a) } }
    /// technique 10, the combination: from a board, the best line of up to n moves in which every move merges something
    /// (new tiles are not counted: a combination is short). Returns the technique score at the end of the best line.
    fn combo(&self, a: Board, n: usize) -> f64 { let base = self.score(a); if n == 0 { return base; }
        let mut best = base;
        for d in 0..4 { let (x, r) = self.t.mv(a, d); if x == a || r == 0 { continue; } let v = self.cdisc * self.combo(x, n - 1); if v > best { best = v; } }
        best }
    fn choose(&self, b: Board) -> Option<usize> { if self.pcut > 0.0 { g2048::fastline::pcut_move(); }
        // --carries (runs/speed_apply_sched.py): the depth and the cutoff of this move, by the place of the board in its band of tile sum
        let (ska, spc) = if self.v == 31 && self.pcut > 0.0 { g2048::fastline::sched_pick(b, self.tiles_ahead, self.pcut) } else { (self.tiles_ahead, self.pcut) };
        let legal: Vec<(usize, Board)> = [UP, LEFT, RIGHT, DOWN].iter().map(|&d| (d, self.t.mv(b, d).0)).filter(|x| x.1 != b).collect();
        if legal.is_empty() { return None; }
        // technique 0, the rails: which moves are allowed
        // technique 3, the valve: right may only move the working rows. With v >= 3 it must leave the two upper rows as they are
        // (a row that slides to the right opens its head cell, and a small tile takes it).
        let rows01 = |x: Board| x & 0xFFFF_FFFF;
        // technique 4, the snake rails: the second row runs back under the top row. Any move is allowed that leaves the top row
        // as it is or only merges inside it toward the corner (up and left always; right and down only if the top row stays).
        let row0 = |x: Board| x & 0xFFFF;
        let allowed: Vec<(usize, Board)> = legal.iter().copied().filter(|&(d, a)| if self.v >= 4 { d == UP || d == LEFT || row0(a) == row0(b) } else { d == UP || d == LEFT || (d == RIGHT && if self.v >= 3 { rows01(a) == rows01(b) } else { row_locked(b, 0) }) }).collect();
        // technique 19, the reopening: the top row has open cells behind its tiles and up fills at least one of them with a tile
        // that keeps the row in order: press up at once (every other move lets a small new tile take the cell).
        if self.reopen { let ordered = |x: Board| { let mut prev = 16u32; let mut ok = true; for i in 0..4 { let e = cell(x, i); if e == 0 { continue; } if e > prev { ok = false; } prev = e; } ok };
            let n0 = (0..4).filter(|&i| cell(b, i) != 0).count();
            if n0 < 4 && cell(b, 0) != 0 && ordered(b) { if let Some(&(d, a)) = legal.iter().find(|x| x.0 == UP) {
                let n1 = (0..4).filter(|&i| cell(a, i) != 0).count(); let lifted_min = (0..4).filter(|&i| cell(b, i) == 0 && cell(a, i) != 0).map(|i| cell(a, i)).min().unwrap_or(0);
                if n1 > n0 && ordered(a) && lifted_min >= self.reopen_min { return Some(d); } } } }
        // technique 27, close the turn at once: the top row is full, the cell under its end is empty and the second row holds
        // tiles: slide the second row to the turn now (right), before a small tile takes the turn cell.
        if self.turnfill && (0..4).all(|i| cell(b, i) != 0) && cell(b, 7) == 0 && (4..7).any(|i| cell(b, i) != 0) {
            if let Some(&(d, a)) = legal.iter().find(|x| x.0 == RIGHT) { if a & 0xFFFF == b & 0xFFFF && cell(a, 7) != 0 && cell(a, 7) <= cell(b, 3).max(self.tf_any) { return Some(d); } } }
        // technique 15, the reversible slide: when the top row is in order and every rail move would put a tile into it out of
        // order (or no rail move exists), slide the top row to the right instead. The row keeps its order, the next left
        // brings it back, and only a new tile on the corner cell (one chance in the number of empty cells) can spoil it.
        if self.v >= 15 && self.v < 20 { let ordered = |x: Board| { let mut prev = 16u32; let mut ok = true; for i in 0..4 { let e = cell(x, i); if e == 0 { continue; } if e > prev { ok = false; } prev = e; } ok };
            let rail: Vec<(usize, Board)> = legal.iter().copied().filter(|&(d, a)| d == UP || d == LEFT || a & 0xFFFF == b & 0xFFFF).collect();
            if ordered(b) && cell(b, 0) != 0 && rail.iter().all(|&(_, a)| !ordered(a)) {
                if let Some(&(d, a)) = legal.iter().find(|&&(d, a)| d == RIGHT && ordered(a) && (0..4).filter(|&i| cell(a, i) != 0).count() == (0..4).filter(|&i| cell(b, i) != 0).count()) { let _ = a; return Some(d); } } }
        let al13 = self.allowed(b); let cand = if self.v >= 13 { &al13 } else if allowed.is_empty() { &legal } else { &allowed };
        let mut best = cand[0]; let mut bs = f64::MIN;
        if self.v >= 10 {
            // every legal move is a candidate: a rail move by its usual value or by a combination that starts with it, a move
            // off the rails (a drop, a slide of the top row) only by the combination it starts
            // the rail moves by their usual value; a move off the rails (a drop, a slide of the top row) only on a crowded board
            // (at most `cwhen` empty cells) and only if the combination it starts ends better than the best rail move
            for &(d, a) in cand { let s = self.ahead_s(a, ska, spc); if s > bs { bs = s; best = (d, a); } }
            if !allowed.is_empty() && empties(b) <= self.cwhen { for &(d, a) in &legal { if cand.iter().any(|x| x.0 == d) { continue; }
                // technique 31 (--dropk): a drop opens cells of the top row and the new tile may take one before the lift: the
                // combination counts only for the share of new tiles that land elsewhere (on a full board with one merge: none)
                let hk = if self.dropk { let h = (0..4).filter(|&q| cell(a, q) == 0).count() as f64; 1.0 - h / (empties(a) as f64).max(1.0) } else { 1.0 };
                let c = hk * self.coff * self.combo(a, self.clen); if c > bs { bs = c; best = (d, a); } } }
            return Some(best.0); }
        for &(d, a) in cand { let mut s = if self.v >= 5 { self.ahead_s(a, ska, spc) } else { self.score(a) };
            // technique 1, the forced move: a new tile must not leave me without a move that keeps the rails.
            // Share of the new tiles (2 or 4 on each empty cell) after which neither up nor left (nor right on a locked row) moves.
            if self.v >= 1 && self.v < 5 { let (mut bad, mut tot) = (0f64, 0f64);
                for i in 0..16 { if cell(a, i) != 0 { continue; } for (e, w) in [(1u64, 0.9), (2u64, 0.1)] { let b2 = a | e << (4 * i); tot += w;
                    let ok = self.t.mv(b2, UP).0 != b2 || self.t.mv(b2, LEFT).0 != b2 || (row_locked(b2, 0) && self.t.mv(b2, RIGHT).0 != b2)
                        || (self.v >= 4 && [RIGHT, DOWN].iter().any(|&d2| { let a2 = self.t.mv(b2, d2).0; a2 != b2 && a2 & 0xFFFF == b2 & 0xFFFF })); if !ok { bad += w; } } }
                if tot > 0.0 { s -= 4.0 * val(max_exp(a)) as f64 * bad / tot; } }
            if s > bs { bs = s; best = (d, a); } }
        Some(best.0)
    }
}

static PST: [std::sync::atomic::AtomicU64; 6] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static CAUSE: [std::sync::atomic::AtomicU64; 6] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static SHP: [std::sync::atomic::AtomicU64; 5] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static ONS: [std::sync::atomic::AtomicU64; 8] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static RFL: [std::sync::atomic::AtomicU64; 6] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static OPN: [std::sync::atomic::AtomicU64; 4] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static TINV: [std::sync::atomic::AtomicU64; 8] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static DUMP: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
static FORCED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static GF: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); static LATE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn main() { let _pcut_report = g2048::fastline::PcutReport; g2048::fastline::sched_init_args();
    let a: Vec<String> = std::env::args().collect(); let games: usize = a[1].parse().unwrap(); let seed: u64 = a[2].parse().unwrap();
    let opt = |n: &str| a.iter().rposition(|s| s == n).map(|i| a[i + 1].clone());   // the LAST occurrence wins, so a variant overrides a flag of the base (2026-11-18: a race of --msmooth was void because the first won)
    let v: usize = opt("--v").map_or(0, |x| x.parse().unwrap()); let deaths: usize = opt("--deaths").map_or(0, |x| x.parse().unwrap());
    let keep: usize = opt("--hist").map_or(6, |x| x.parse().unwrap()); let watch: usize = opt("--watch").map_or(0, |x| x.parse().unwrap()); let wtop = a.iter().any(|x| x == "--wtop"); let wlast = a.iter().any(|x| x == "--wlast"); let wonset: usize = opt("--wonset").map_or(0, |x| x.parse().unwrap()); let oncond: usize = opt("--oncond").map_or(0, |x| x.parse().unwrap());
    // --pool FILE [--poolmax E] [--poolmin E]: game g starts from a board of FILE (u64 boards, for example a --dumpboards file) instead of
    // an empty board; only boards whose largest tile is between 2^poolmin and 2^poolmax are used, spread evenly over the file.
    // For readings of the late game at a fraction of the cost: the shares "reach" are then shares of these start boards.
    let spool: Vec<Board> = opt("--pool").map_or(Vec::new(), |f| { let (lo, hi): (u32, u32) = (opt("--poolmin").map_or(0, |x| x.parse().unwrap()), opt("--poolmax").map_or(16, |x| x.parse().unwrap()));
        std::fs::read(&f).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| max_exp(b) >= lo && max_exp(b) <= hi).collect() });
    let spstep = if spool.is_empty() { 1 } else { (spool.len() / games.max(1) as usize).max(1) };
    if !spool.is_empty() { println!("   games start from {} boards of the pool (every {}th)", spool.len(), spstep); }
    // --dumpboards FILE [--dumpevery K] [--dumpmin E]: write every K-th board to move of the games (largest tile at least 2^E) as u64, for the restarts of a trainer
    let dumpevery: u64 = if opt("--dumpboards").is_some() { opt("--dumpevery").map_or(20, |x| x.parse().unwrap()) } else { 0 }; let dumpmin: u32 = opt("--dumpmin").map_or(10, |x| x.parse().unwrap()); let wopen: u32 = opt("--wopen").map_or(0, |x| x.parse().unwrap()); let wfatal: usize = opt("--wfatal").map_or(0, |x| x.parse().unwrap());
    let slow = std::env::args().any(|x| x == "--slow");
    // --stmax E: the statistics of the top row's openings and refills only count boards whose largest tile is at most 2^E
    if let Some(i) = std::env::args().position(|x| x == "--stmax") { STMAX.store(std::env::args().nth(i + 1).unwrap().parse().unwrap(), std::sync::atomic::Ordering::Relaxed); }
    let ml = line_table(opt("--mempty").map_or(164.4, |x| x.parse().unwrap()), opt("--mmerge").map_or(1150.0, |x| x.parse().unwrap()), opt("--mmono").map_or(22.51, |x| x.parse().unwrap()), opt("--msum").map_or(15.31, |x| x.parse().unwrap()),
        opt("--mpow").map_or(4.0, |x| x.parse().unwrap()), opt("--mspow").map_or(3.5, |x| x.parse().unwrap()), opt("--mlost").map_or(200000.0, |x| x.parse().unwrap()), opt("--msmooth").map_or(365.3, |x| x.parse().unwrap()), opt("--mstep").map_or(0.0, |x| x.parse().unwrap()));
    let lstages: Vec<u32> = opt("--lstages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let lsums: Vec<u64> = opt("--lsums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());   // stages by the tile sum (runs/speed_apply_lsums.py)
    assert!(lsums.is_empty() || opt("--lshapes").is_some(), "--lsums needs --lshapes");
    let lshapes: Option<String> = opt("--lshapes");
    let ml30: Vec<f64> = if opt("--lhand").is_some() { ml.clone() } else { Vec::new() };   // version 30's line table, for --lhand
    let (ml, sq) = if let Some(f) = opt("--ltab").filter(|_| lshapes.is_none()) { let raw = std::fs::read(&f).unwrap(); let x: Vec<f64> = raw.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64).collect();
        if lstages.is_empty() { assert!(x.len() == 65536 || x.len() == 131072, "--ltab: the file must hold 65,536 or 131,072 f32"); (x[..65536].to_vec(), x[65536..].to_vec()) }
        else { let ns = lstages.len() + 1; assert!(x.len() == ns * 131072, "--ltab with --lstages: the file must hold {} f32 (lines then squares per stage)", ns * 131072);
            let (mut l, mut q) = (Vec::new(), Vec::new()); for k in 0..ns { l.extend_from_slice(&x[k * 131072..k * 131072 + 65536]); q.extend_from_slice(&x[k * 131072 + 65536..(k + 1) * 131072]); } (l, q) } } else { (ml, Vec::new()) };
    let p = Player { hand: None, lhand: 99, spec: 0, pcut: opt("--pcut").map_or(0.0, |x| x.parse().unwrap()), lt: None, lsh: None, rf: row_feats(), ml, sq, lstages, fast: false, need_mx: true, no4: opt("--no4").map_or(99, |x| x.parse().unwrap()), feed: opt("--feed").map_or(0, |x| x.parse().unwrap()), lift: a.iter().any(|x| x == "--lift"), wdef: opt("--wdef").map_or(0.0, |x| x.parse().unwrap()), dropk: a.iter().any(|x| x == "--dropk"), soft: opt("--soft").map_or(0.0, |x| x.parse().unwrap()), wto: opt("--wto").map_or(0.0, |x| x.parse().unwrap()), wst: opt("--wst").map_or(0.5, |x| x.parse().unwrap()), wst3: opt("--wst3").map_or(0.0, |x| x.parse().unwrap()), wcorner: opt("--wcorner").map_or(0.0, |x| x.parse().unwrap()), par: opt("--par").map_or(0, |x| x.parse().unwrap()), wdiag: opt("--wdiag").map_or(0.0, |x| x.parse().unwrap()), wsh: opt("--wsh").map_or(0.0, |x| x.parse().unwrap()), v, t: Tables::new(), w2: opt("--w2").map_or(0.5, |x| x.parse().unwrap()), w6: opt("--w6").map_or(0.0, |x| x.parse().unwrap()), w7: opt("--w7").map_or(0.0, |x| x.parse().unwrap()), w8: opt("--w8").map_or(1.0, |x| x.parse().unwrap()), w9: opt("--w9").map_or(0.0, |x| x.parse().unwrap()), w11: opt("--w11").map_or(1.0, |x| x.parse().unwrap()), w14: opt("--w14").map_or(1.0, |x| x.parse().unwrap()), down_ok: !a.iter().any(|x| x == "--nodown"), wv: opt("--wv").map_or(2.0, |x| x.parse().unwrap()), wh: opt("--wh").map_or(1.0, |x| x.parse().unwrap()), we: opt("--we").map_or(0.25, |x| x.parse().unwrap()), w16: opt("--w16").map_or(0.0, |x| x.parse().unwrap()), w17: opt("--w17").map_or(0.0, |x| x.parse().unwrap()), w18: opt("--w18").map_or(0.0, |x| x.parse().unwrap()), h1: opt("--h1").map_or(0.6, |x| x.parse().unwrap()), wfeed: opt("--wfeed").map_or(1.0, |x| x.parse().unwrap()), reopen: a.iter().any(|x| x == "--reopen"), reopen_min: opt("--rmin").map_or(1, |x| x.parse().unwrap()), w23: opt("--w23").map_or(0.0, |x| x.parse().unwrap()), gamma: opt("--gamma").map_or(0.5, |x| x.parse().unwrap()), hole_breaks: a.iter().any(|x| x == "--holebreaks"), reg: opt("--reg").map_or(0, |x| x.parse().unwrap()), turnfill: a.iter().any(|x| x == "--turnfill"), tf_any: if a.iter().any(|x| x == "--tfany") { 16 } else { 0 }, off1: opt("--off1").map_or(1.0, |x| x.parse().unwrap()), wemp: opt("--wemp").map_or(0.0, |x| x.parse().unwrap()), wpair: opt("--wpair").map_or(0.5, |x| x.parse().unwrap()), wempabs: opt("--wempabs").map_or(8.0, |x| x.parse().unwrap()), cdisc: opt("--cdisc").map_or(0.97, |x| x.parse().unwrap()), coff: opt("--coff").map_or(0.9, |x| x.parse().unwrap()), clen: opt("--clen").map_or(3, |x| x.parse().unwrap()), cwhen: opt("--cwhen").map_or(0, |x| x.parse().unwrap()), margin: opt("--margin").map_or(0.1, |x| x.parse().unwrap()), off: opt("--off").map_or(0.5, |x| x.parse().unwrap()), tiles_ahead: opt("--ahead").map_or(1, |x| x.parse().unwrap()), deep_empties: opt("--when").map_or(16, |x| x.parse().unwrap()) };
    // the fast path gives the same numbers as the reference code for the snake versions without techniques 6, 7, 17 and 23; --slow forces the reference code
    let p = { let mut p = p; p.fast = p.v >= 30 || !slow && p.v >= 4 && p.v < 20 && (p.v < 6 || p.w6 == 0.0) && (p.v < 7 || p.w7 == 0.0) && p.w17 == 0.0 && p.w23 == 0.0;
        p.need_mx = p.wemp != 0.0 || (p.v >= 11 && p.w11 != 0.0) || (p.v >= 14 && p.w14 != 0.0) || p.w16 != 0.0 || p.w18 != 0.0; if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); } if let Some(names) = &lshapes { assert!(p.v == 31, "--lshapes needs --v 31"); p.lt = None; p.lsh = Some(g2048::fastline::Shapes::load_sums(&opt("--ltab").expect("--lshapes needs --ltab FILE"), names, &p.lstages, &lsums, &opt("--llayout").unwrap_or("eval/tdlines_layout.txt".to_string())).unwrap_or_else(|e| panic!("--lshapes: {e}"))); } p.spec = if p.fast && !std::env::args().any(|x| x == "--nospec") { p.spec_pick() } else { 0 }; p };
    // --lhand E (runs/speed_apply_lhand.py): from a largest tile of 2^E on the move is chosen by version 30 with the same options
    // (its line scores with the weights of the command line), before it by the learned tables. The board to move decides.
    let p = { let mut p = p; if let Some(e) = opt("--lhand") { assert!(p.v == 31, "--lhand needs --v 31 (learned tables before 2^E, version 30 from it on)");
        let mut h = Player { v: 30, hand: None, spec: 0, lt: None, lsh: None, rf: row_feats(), ml: ml30.clone(), sq: Vec::new(), lstages: Vec::new(), t: Tables::new(), ..p };
        // --lhpcut P, --lhahead K: the hand-set part of the hybrid looks ahead with its own cutoff and depth (its leaf is cheap,
        // so it can afford the finer cutoff that the learned part cannot)
        if let Some(x) = opt("--lhpcut") { h.pcut = x.parse().unwrap(); } if let Some(x) = opt("--lhahead") { h.tiles_ahead = x.parse().unwrap(); }
        h.fast = true; h.need_mx = h.wemp != 0.0 || (h.v >= 11 && h.w11 != 0.0) || (h.v >= 14 && h.w14 != 0.0) || h.w16 != 0.0 || h.w18 != 0.0;
        h.spec = if !std::env::args().any(|x| x == "--nospec") { h.spec_pick() } else { 0 };
        p.lhand = e.parse().unwrap(); p.hand = Some(Box::new(h)); } p };
    // --eval HEX: the value the techniques give to each move of one board (cells in reading order, low nibble first in the hex word)
    if let Some(h) = opt("--eval") { let b = u64::from_str_radix(&h, 16).unwrap(); println!("board {}", fmt(b));
        for d in [LEFT, RIGHT, UP, DOWN] { let a = p.t.mv(b, d).0; if a == b { continue; }
            println!("   {:5}: after {}   one tile ahead {:.1}   {} tiles ahead {:.1}   rail move: {}", ["left", "right", "up", "down"][d], fmt(a), p.answered(a), p.tiles_ahead, p.ahead(a, p.tiles_ahead), p.allowed(b).iter().any(|x| x.0 == d)); }
        println!("   chosen: {:?}", p.choose(b).map(|d| ["left", "right", "up", "down"][d])); return; }
    // --imitate FILE [--igames N] [--show K] [--phase E]: read the games of a master (boards as u64, games separated by a zero word),
    // turn each board so that its chain runs along the top row from the top left corner, and compare the move of the
    // techniques with the master's move. Prints the agreement by stage of the game and K boards of stage E where they differ.
    if let Some(f) = opt("--imitate") { let raw: Vec<u64> = std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let ig: usize = opt("--igames").map_or(200, |x| x.parse().unwrap()); let show: usize = opt("--show").map_or(0, |x| x.parse().unwrap()); let phase: u32 = opt("--phase").map_or(0, |x| x.parse().unwrap());
        use g2048::blkt::fsym; let names = ["left", "right", "up", "down"];
        // direction map: the move d on a board is the move dm[k][d] on the board turned by k
        let tb = &p.t; let test: Board = 0x0123_4012_3401_2340; let mut dm = [[9usize; 4]; 8];
        for k in 0..8 { for d in 0..4 { let want = fsym(tb.mv(test, d).0, k); for d2 in 0..4 { if tb.mv(fsym(test, k), d2).0 == want { dm[k][d] = d2; } } assert!(dm[k][d] < 4); } }
        let (mut agree, mut tot) = ([0u64; 16], [0u64; 16]); let mut conf = [[0u64; 4]; 4]; let mut shown = 0; let (mut g, mut i) = (0usize, 0usize);
        let feats: Vec<(&str, Box<dyn Fn(Board) -> f64>)> = vec![
            ("more empty cells", Box::new(|a| empties(a) as f64)),
            ("the largest tile stays in the corner", Box::new(|a| (cell(a, 0) == max_exp(a)) as u8 as f64)),
            ("the top row stays as it is or merges", Box::new(|a| -(register_top_disorder(a) as f64))),
            ("more mass in order along the top row", Box::new(|a| { let mut m = 0u64; let mut prev = 16u32; for i in 0..4 { let e = cell(a, i); if e == 0 || e > prev { break; } m += val(e); prev = e; } m as f64 })),
            ("more mass in order along the snake", Box::new(|a| snake_mass(a) as f64)),
            ("more mass in order along parallel rows", Box::new(|a| chain_mass(a) as f64)),
            ("less disorder in rows and columns", Box::new(|a| -(disorder(a) as f64))),
            ("less disorder along the snake", Box::new(|a| -(snake_disorder(a) as f64))),
            ("the large end of the second row at the turn", Box::new(|a| -(turn_gap(a) as f64))),
            ("the second row packed to the right", Box::new(|a| -(loose_second_row(a) as f64))),
            ("the second row packed to the left", Box::new(|a| { let mut n = 0; let mut hole = false; for c in 4..8 { if cell(a, c) == 0 { hole = true; } else if hole { n += 1; } } -(n as f64) })),
            ("more twins side by side or one over the other", Box::new(|a| pairs(a) as f64)),
            ("more tiles standing under their twin", Box::new(|a| { let mut v = 0u64; for r in 0..3 { for c in 0..4 { let e = cell(a, 4 * r + c); if e != 0 && cell(a, 4 * r + 4 + c) == e { v += val(e); } } } v as f64 })),
            ("the top row full", Box::new(|a| (0..4).filter(|&i| cell(a, i) != 0).count() as f64)),
            ("the left column full", Box::new(|a| (0..4).filter(|&r| cell(a, 4 * r) != 0).count() as f64)),
            ("the bottom row not empty", Box::new(|a| ((12..16).any(|i| cell(a, i) != 0)) as u8 as f64)),
            ("the largest merge made now", Box::new(|a| { let mut c = [0u8; 16]; for i in 0..16 { c[cell(a, i) as usize] += 1; } (1..16).rev().find(|&e| c[e] > 0).unwrap_or(0) as f64 * 0.0 + max_exp(a) as f64 })),
        ];
        let mut fstat: Vec<(u64, u64, f64)> = vec![(0, 0, 0.0); feats.len()]; let mut mst = [0u64; 6]; let mut msh = [0u64; 6]; let mut mrf = [0u64; 6]; let mut mop = [0u64; 4]; let mboards: usize = opt("--mboards").map_or(0, |x| x.parse().unwrap()); let mut mbshown = 0usize; let mut mts = [0u64; 2];
        let episodes: usize = opt("--episodes").map_or(0, |x| x.parse().unwrap()); let mut ep: Vec<(Board, usize)> = Vec::new(); let (mut epn, mut epshown) = (0usize, 0usize); let mut eplen: Vec<usize> = Vec::new(); let mut ephow = [0usize; 3];
        // the master's move by the state of the two upper rows (locked = full, no equal neighbours) and by which moves would change them
        let mut by: std::collections::BTreeMap<String, [u64; 4]> = std::collections::BTreeMap::new(); let showdown: usize = opt("--showdown").map_or(0, |x| x.parse().unwrap()); let mut downs = 0usize;
        while i + 1 < raw.len() && g < ig { let (b, b2) = (raw[i], raw[i + 1]); i += 1; if b == 0 { continue; } if b2 == 0 { g += 1; continue; }
            // the master's move: the move after which b2 is the board plus one new tile
            let md = (0..4).find(|&d| { let a = tb.mv(b, d).0; a != b && { let x = a ^ b2; x != 0 && (a & b2) == a && { let j = x.trailing_zeros() / 4; (x >> (4 * j)) <= 2 && (a >> (4 * j)) & 15 == 0 } } });
            let Some(md) = md else { continue };
            let k = (0..8).max_by_key(|&k| (if v >= 4 { snake_mass(fsym(b, k)) } else { chain_mass(fsym(b, k)) }, 8 - k)).unwrap(); let nb = fsym(b, k); let mdn = dm[k][md];
            // --episodes K: the master's play while the end of its full top row is 4 times or more smaller than a tile of the second
            // row (the end tile is in the way of the chain). How long it lasts, how it ends, and the first K episodes move by move.
            { let inn = max_exp(nb) >= 9.max(phase) && cell(nb, 0) == max_exp(nb) && (0..4).all(|q| cell(nb, q) != 0) && shape(nb)[1];
              if inn { ep.push((nb, mdn)); } else if !ep.is_empty() { let (b0, bl) = (ep[0].0, ep[ep.len() - 1].0); epn += 1; eplen.push(ep.len());
                  let how = if !(0..4).all(|q| cell(nb, q) != 0) { 0 } else if cell(nb, 3) > cell(bl, 3) { 1 } else { 2 }; ephow[how] += 1; let _ = b0;
                  if epshown < episodes && ep.len() >= 8 && epn % 37 == 0 { epshown += 1; println!("   episode of {} moves, ends by: {}", ep.len(), ["the top row opens", "the end tile grows", "the second row changes"][how]);
                      for (q, (x, d)) in ep.iter().enumerate() { if q < 16 || q + 3 >= ep.len() { println!("      {}   {}", fmt(*x), names[*d]); } else if q == 16 { println!("      ..."); } }
                      println!("      {}   (after)", fmt(nb)); }
                  ep.clear(); } }
            // --mboards K: print every 997th board of the master with the largest tile 2^phase (K boards), as it stands before its move
            if mboards > 0 && max_exp(nb) == phase && i % 997 == 0 && mbshown < mboards { mbshown += 1; println!("   master: {}   {}", fmt(nb), names[mdn]); }
            { let am = tb.mv(nb, mdn).0; if let Some(c) = opening(nb, mdn, am) { mop[c] += 1; } if let Some(c) = refill(nb, am, fsym(b2, k)) { mrf[c] += 1; } if max_exp(nb) >= 9 && max_exp(nb) <= STMAX.load(std::sync::atomic::Ordering::Relaxed) && cell(nb, 0) == max_exp(nb) { mrf[4] += 1; if (1..4).any(|q| cell(nb, q) == 0) { mrf[5] += 1; } } }
            if mdn == DOWN && row_locked(nb, 0) && max_exp(nb) >= 10 && downs < showdown { downs += 1; println!("   master drops: {}  ->  {}", fmt(nb), fmt(tb.mv(nb, DOWN).0)); }
            // which principle does the master obey: for each feature, among the boards where the legal moves differ on it, how often
            // the master's move is (one of) the best for it
            if max_exp(nb) >= 9 { let afters: Vec<(usize, Board)> = (0..4).map(|d| (d, tb.mv(nb, d).0)).filter(|x| x.1 != nb).collect();
                if afters.len() >= 2 { for (fi, f) in feats.iter().enumerate() { let vals: Vec<(usize, f64)> = afters.iter().map(|&(d, a)| (d, (f.1)(a))).collect();
                    let (mn, mxv) = vals.iter().fold((f64::MAX, f64::MIN), |acc, x| (acc.0.min(x.1), acc.1.max(x.1))); if mxv - mn < 1e-9 { continue; }
                    fstat[fi].1 += 1; if vals.iter().any(|x| x.0 == mdn && x.1 >= mxv - 1e-9) { fstat[fi].0 += 1; }
                    // chance level: share of the legal moves that are best
                    fstat[fi].2 += vals.iter().filter(|x| x.1 >= mxv - 1e-9).count() as f64 / vals.len() as f64; } } }
            if max_exp(nb) >= 9 { mst[0] += 1; let full = (0..4).all(|i| cell(nb, i) != 0); if full { mst[1] += 1; if row_locked(nb, 0) { mst[2] += 1; } }
                if (4..8).all(|i| cell(nb, i) != 0) { mst[3] += 1; } mst[4] += empties(nb); if cell(nb, 0) == max_exp(nb) { mst[5] += 1; }
                if full { msh[5] += 1; let sh = shape(nb); for k in 0..5 { if sh[k] { msh[k] += 1; } } if max_exp(nb) <= STMAX.load(std::sync::atomic::Ordering::Relaxed) { mts[0] += 1; if turn_small(nb) { mts[1] += 1; } } } }
            let Some(rd) = p.choose(nb) else { continue }; let e = max_exp(b) as usize; tot[e] += 1; conf[rd][mdn] += 1;
            if max_exp(b) >= 10 { let l0 = row_locked(nb, 0); let l1 = row_locked(nb, 1);
                let ch = |d: usize, r: usize| { let a = tb.mv(nb, d).0; a != nb && (a >> (16 * r)) & 0xFFFF != (nb >> (16 * r)) & 0xFFFF };
                let key = format!("top row {} | second row {} | left would move the second row: {} | right would: {}", if l0 { "locked" } else { "open  " }, if l1 { "locked" } else { "open  " }, if ch(LEFT, 1) { "yes" } else { "no " }, if ch(RIGHT, 1) { "yes" } else { "no " });
                by.entry(key).or_insert([0; 4])[mdn] += 1; }
            if rd == mdn { agree[e] += 1; } else if shown < show && (phase == 0 || e as u32 == phase) { shown += 1; println!("   {}   techniques: {}, master: {}", fmt(nb), names[rd], names[mdn]); } }
        let (ta, tt): (u64, u64) = (agree.iter().sum(), tot.iter().sum()); println!("rails v{} against the master's moves ({} games, {} moves): the same move in {:.2}%", v, g, tt, 100.0 * ta as f64 / tt as f64);
        for e in 6..15 { if tot[e] > 0 { println!("   largest tile {:5}: {:6.2}% of {} moves", 1u64 << e, 100.0 * agree[e] as f64 / tot[e] as f64, tot[e]); } }
        println!("   the master's boards with a 512 or more: top row full {:.1}%, full and locked {:.1}%, second row full {:.1}%, largest tile in the corner {:.1}%, empty cells {:.2} on average",
            100.0 * mst[1] as f64 / mst[0] as f64, 100.0 * mst[2] as f64 / mst[0] as f64, 100.0 * mst[3] as f64 / mst[0] as f64, 100.0 * mst[5] as f64 / mst[0] as f64, mst[4] as f64 / mst[0] as f64);
        if epn > 0 { eplen.sort(); println!("   episodes with the end of the top row 4 times or more under a tile of the second row: {:.1} per game, length median {} moves, ninetieth {} | they end by: the top row opens {:.0}%, the end tile grows {:.0}%, the second row changes {:.0}%",
            epn as f64 / g.max(1) as f64, eplen[eplen.len() / 2], eplen[eplen.len() * 9 / 10], 100.0 * ephow[0] as f64 / epn as f64, 100.0 * ephow[1] as f64 / epn as f64, 100.0 * ephow[2] as f64 / epn as f64); }
        { let t = (mrf[0] + mrf[1] + mrf[2] + mrf[3]).max(1) as f64; println!("   the master's open cells in the top row's tail: open on {:.1}% of the boards; {:.1} refills per 1,000 moves; filled by a new tile {:.1}% | by the largest tile left below {:.1}% | by a smaller tile {:.1}% | by a slide of the top row {:.1}%",
            100.0 * mrf[5] as f64 / mrf[4].max(1) as f64, 1000.0 * t / mrf[4].max(1) as f64, 100.0 * mrf[0] as f64 / t, 100.0 * mrf[1] as f64 / t, 100.0 * mrf[2] as f64 / t, 100.0 * mrf[3] as f64 / t); }
        println!("   the master's boards with a full top row (largest tile up to 2^--stmax): a smaller tile at the turn in front of a larger one of the second row {:.1}%", 100.0 * mts[1] as f64 / mts[0].max(1) as f64);
        println!("   the master opens its full top row, per 1,000 moves: by the carry (the row held the four largest tiles) {:.2} | by a merge along the row while a larger tile stood below {:.2} | by a drop {:.2} | by a slide to the right {:.2}",
            1000.0 * mop[0] as f64 / mrf[4].max(1) as f64, 1000.0 * mop[1] as f64 / mrf[4].max(1) as f64, 1000.0 * mop[2] as f64 / mrf[4].max(1) as f64, 1000.0 * mop[3] as f64 / mrf[4].max(1) as f64);
        println!("   the master's boards with a 512 or more and a full top row: the end of the top row smaller than a tile of the second row {:.1}% (by 4 times or more {:.1}%), the largest tile of the second row at the turn {:.1}%, under the corner {:.1}%, the top row holds the four largest tiles {:.1}%",
            100.0 * msh[0] as f64 / msh[5] as f64, 100.0 * msh[1] as f64 / msh[5] as f64, 100.0 * msh[2] as f64 / msh[5] as f64, 100.0 * msh[3] as f64 / msh[5] as f64, 100.0 * msh[4] as f64 / msh[5] as f64);
        println!("   which principle the master obeys (boards with a 512 or more, only where the legal moves differ on it): its move is best for the principle | a random legal move would be");
        let mut order: Vec<usize> = (0..feats.len()).collect(); order.sort_by(|&x, &y| { let (a, b) = (fstat[x], fstat[y]); (b.0 as f64 / b.1.max(1) as f64 - b.2 / b.1.max(1) as f64).partial_cmp(&(a.0 as f64 / a.1.max(1) as f64 - a.2 / a.1.max(1) as f64)).unwrap() });
        for fi in order { let x = fstat[fi]; if x.1 > 0 { println!("     {:48} {:5.1}% | {:5.1}%   (on {:.1}% of the boards)", feats[fi].0, 100.0 * x.0 as f64 / x.1 as f64, 100.0 * x.2 / x.1 as f64, 100.0 * x.1 as f64 / tot.iter().sum::<u64>().max(1) as f64); } }
        println!("   the master's move by the state of the upper rows (share of left, right, up, down; boards with a 1024 or more):");
        for (k, c) in &by { let t: u64 = c.iter().sum(); if t > 2000 { println!("     {} : {:5.1}% {:5.1}% {:5.1}% {:5.1}%  ({} moves)", k, 100.0 * c[0] as f64 / t as f64, 100.0 * c[1] as f64 / t as f64, 100.0 * c[2] as f64 / t as f64, 100.0 * c[3] as f64 / t as f64, t); } }
        println!("   techniques' move (rows) against the master's move (columns: left right up down):");
        for r in 0..4 { println!("     {:5} {:8} {:8} {:8} {:8}", names[r], conf[r][0], conf[r][1], conf[r][2], conf[r][3]); }
        return; }
    // --line HEX WEIGHTS ARCH [--n N]: the master (network, 3-ply) plays N moves from the board, with the new tiles of this seed
    if let Some(i) = a.iter().position(|s| s == "--line") { let mut b = u64::from_str_radix(&a[i + 1], 16).unwrap(); let net = g2048::net::Net::load(&a[i + 2], &a[i + 3]); let tb = Tables::new();
        let s = g2048::search::Search::new(&net, &tb); let n: usize = opt("--n").map_or(14, |x| x.parse().unwrap()); let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) + 7);
        for _ in 0..n { let sc = s.scores(b, 3); let (mut bd, mut bs) = (4usize, f32::MIN); for q in 0..4 { if let Some(v) = sc[q] { if v > bs { bs = v; bd = q; } } }
            if bd == 4 { println!("      {}   dead", fmt(b)); break; }
            println!("      {}   {}   (techniques: {})", fmt(b), ["left", "right", "up", "down"][bd], p.choose(b).map_or("-", |d| ["left", "right", "up", "down"][d])); b = spawn(tb.mv(b, bd).0, &mut rng); }
        return; }
    // --coach WEIGHTS ARCH [--cply P] [--cmin E] [--cshow K]: a master (the network with a P-ply search) watches the games of the
    // techniques and marks every move by what it loses against the master's own choice (in the master's points). Prints
    // the K worst moves on boards whose largest tile is 2^E or more: the board, the move played, the master's move.
    if let Some(i) = a.iter().position(|s| s == "--coach") { let net = g2048::net::Net::load(&a[i + 1], &a[i + 2]); let tb = Tables::new();
        let cply: u32 = opt("--cply").map_or(2, |x| x.parse().unwrap()); let cmin: u32 = opt("--cmin").map_or(9, |x| x.parse().unwrap()); let cshow: usize = opt("--cshow").map_or(20, |x| x.parse().unwrap()); let cemp: u64 = opt("--cemp").map_or(0, |x| x.parse().unwrap());
        let names = ["left", "right", "up", "down"];
        // --cdump FILE [--cevery K]: for every K-th board of the player's games (largest tile at least 2^cmin), one line per legal
        // move: game, board number, largest exponent, tile sum, move, the master's value of the move (cply plies), then the
        // features of the board after the move. For fitting the worth of each technique term on the master's judgement.
        if let Some(df) = opt("--cdump") { let every: u64 = opt("--cevery").map_or(5, |x| x.parse().unwrap());
            let lines: Vec<String> = (0..games).into_par_iter().map(|g| { let s = g2048::search::Search::new(&net, &tb); let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(g as u64 * 0x2545F4914F6CDD1D + 1));
                let mut b = new_game(&mut rng); let mut out = String::new(); let mut mvn = 0u64;
                loop { let Some(d) = p.choose(b) else { break }; mvn += 1;
                    if max_exp(b) >= cmin && mvn % every == 0 { let sc = s.scores(b, cply);
                        for q in 0..4 { if let Some(v) = sc[q] { let (x, r) = p.t.mv(b, q);
                            let soft = { let (mut m, mut w, mut prev) = (0f64, 1f64, 16u32); for &i in &SNAKE { let e = cell(x, i); if e == 0 { break; } if e > prev { w *= (0.5f64).powi((e - prev) as i32); } m += w * val(e) as f64; prev = e; } m };
                            let topopen = if cell(x, 0) != 0 { (0..4).filter(|&i| cell(x, i) == 0).count() } else { 0 };
                            let deficit = if (0..4).all(|i| cell(x, i) != 0) { let m = (0..4).map(|i| cell(x, i)).min().unwrap(); (4..16).map(|i| cell(x, i)).filter(|&e| e > m).map(|e| val(e) - val(m)).sum::<u64>() } else { 0 };
                            let under = (0..4).filter(|&c| cell(x, c) != 0 && cell(x, c) == cell(x, 4 + c)).map(|c| val(cell(x, c))).sum::<u64>();
                            let row2 = (4..8).filter(|&i| cell(x, i) != 0).count(); let topmass: u64 = (0..4).map(|i| val(cell(x, i))).sum(); let row2mass: u64 = (4..8).map(|i| val(cell(x, i))).sum();
                            out.push_str(&format!("{} {} {} {} {} {} {} {} {:.2} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", g, mvn, max_exp(b), g2048::blku::tile_sum(b), q, (q == d) as u8, v, r,
                                soft, snake_mass(x), snake_disorder(x), pairs(x), empties(x), turn_gap(x), topopen, deficit, register_break(x), blocked(x), loose_second_row(x), turn_inverted(x), row2, under, topmass * 1000 + row2mass / 4)); } } }
                    b = spawn(p.t.mv(b, d).0, &mut rng); }
                out }).collect();
            std::fs::write(&df, lines.concat()).unwrap(); println!("rails: features and the master's values written to {df}"); return; }
        let all: Vec<Vec<(f32, Board, usize, usize)>> = (0..games).into_par_iter().map(|g| { let s = g2048::search::Search::new(&net, &tb); let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(g as u64 * 0x2545F4914F6CDD1D + 1));
            let mut b = new_game(&mut rng); let mut out = Vec::new();
            loop { let Some(d) = p.choose(b) else { break };
                if max_exp(b) >= cmin && empties(b) >= cemp { let sc = s.scores(b, cply); let (mut bd, mut bs) = (d, f32::MIN); for q in 0..4 { if let Some(v) = sc[q] { if v > bs { bs = v; bd = q; } } }
                    if let Some(v) = sc[d] { if bd != d { out.push((bs - v, b, d, bd)); } } }
                b = spawn(p.t.mv(b, d).0, &mut rng); }
            out.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap()); out.truncate(40); out }).collect();
        let mut flat: Vec<(f32, Board, usize, usize)> = all.into_iter().flatten().collect(); flat.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
        println!("rails v{}: the {} moves the master marks worst (loss in the master's points), boards with a tile of {} or more:", v, cshow, 1u64 << cmin);
        for x in flat.iter().take(cshow) { println!("   {:9.0}   {}   played {}, master {}", x.0, fmt(x.1), names[x.2], names[x.3]); }
        return; }
    // direction map: the move d on a board is the move dm[k][d] on the board turned by k
    let dm: [[usize; 4]; 8] = { let test: Board = 0x0123_4012_3401_2340; let mut m = [[9usize; 4]; 8];
        for k in 0..8 { for d in 0..4 { let want = g2048::blkt::fsym(p.t.mv(test, d).0, k); for d2 in 0..4 { if p.t.mv(g2048::blkt::fsym(test, k), d2).0 == want { m[k][d] = d2; } } assert!(m[k][d] < 4); } } m };
    // --gamelist, --lwin, --gluck2, --stopat, --arrivals, --poolrep (runs/speed_apply_rluck.py): readings with fewer games
    let glist: Option<String> = opt("--gamelist"); let lwin: u32 = opt("--lwin").map_or(14, |x| x.parse().unwrap()); let gluck2 = std::env::args().any(|x| x == "--gluck2");
    let stopat: u32 = opt("--stopat").map_or(99, |x| x.parse().unwrap()); let poolrep: usize = opt("--poolrep").map_or(0, |x| x.parse().unwrap()); let stopsum: u64 = opt("--stopsum").map_or(0, |x| x.parse().unwrap());
    let gl: std::sync::Mutex<Vec<(usize, bool, u64, u32, Board, [[f64; 64]; 2])>> = std::sync::Mutex::new(Vec::new());
    let res: Vec<(u32, u64, Vec<Board>)> = (0..games).into_par_iter().map(|g| { let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(g as u64 * 0x2545F4914F6CDD1D + 1));
        let mut b = if spool.is_empty() { new_game(&mut rng) } else if poolrep > 0 { spool[(g as usize / poolrep) % spool.len()] } else { spool[(g as usize * spstep) % spool.len()] };
        let mut rl = [[0f64; 64]; 2]; let mut arrived = false; let mut hist: Vec<Board> = Vec::new(); let mut moves = 0u64; let (mut forced, mut first_forced) = (0u64, 0u64); let mut recent: Vec<(Board, usize)> = Vec::new(); let mut seen: Option<Vec<(Board, usize)>> = None; let mut frame = 0usize; let mut cause = 5usize; let mut cause_exp = 0u32; let mut since = 99usize; let mut fatal: Option<(Board, usize, usize, bool)> = None; let mut onsets = 0u64; let mut onset: Option<(Board, usize, Board, usize)> = None; let mut dumped: Vec<Board> = Vec::new();
        loop { let p: &Player = match &p.hand { Some(h) if max_exp(b) >= p.lhand => &**h, _ => &p };   // --lhand: the player of this move
            hist.push(b); if hist.len() > keep { hist.remove(0); }
            if max_exp(b) >= stopat || (stopsum > 0 && (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0u64 } else { 1u64 << e } }).sum::<u64>() >= stopsum) { arrived = true; break; }   // --stopat, --stopsum
            // technique 12, read the board from its best corner: the rails are laid from the corner and along the edge where the
            // board is in the best order (the master re-forms after every big merge). The frame changes only for a clear gain.
            if p.v >= 12 { let cur = p.score(g2048::blkt::fsym(b, frame)); let (mut bk, mut bv) = (frame, cur);
                for k in 0..8 { let v = p.score(g2048::blkt::fsym(b, k)); if v > bv { bv = v; bk = k; } }
                if bv > cur * (1.0 + p.margin) + 1.0 { frame = bk; } }
            let fb = if p.v >= 12 { g2048::blkt::fsym(b, frame) } else { b };
            let Some(fd) = p.choose(fb) else { break }; let d = if p.v >= 12 { (0..4).find(|&q| dm[frame][q] == fd).unwrap() } else { fd };
            let a = p.t.mv(b, d).0;
            { let fa = if p.v >= 12 { g2048::blkt::fsym(a, frame) } else { a };
              let topbad = |x: Board| max_exp(x) >= 9 && (cell(x, 0) < cell(x, 1) || cell(x, 1) < cell(x, 2) || (cell(x, 2) < cell(x, 3) && cell(x, 3) >= 6));
              if topbad(fa) && !topbad(fb) { let railmove = p.allowed(fb).iter().any(|x| x.0 == UP || x.0 == LEFT || x.1 & 0xFFFF == fb & 0xFFFF);
                  cause = if !railmove { 0 } else if fd == UP { 1 } else if fd == LEFT { 2 } else if fd == DOWN { 3 } else { 4 }; cause_exp = max_exp(b);
                  let nal = p.allowed(fb).len(); fatal = Some((fb, fd, nal, railmove)); } }
            if watch > 0 && g < watch && seen.is_none() && !wlast { recent.push((b, d)); if recent.len() > 7 { recent.remove(0); }
                let topbad = |x: Board| max_exp(x) >= 9 && (cell(x, 0) < cell(x, 1) || cell(x, 1) < cell(x, 2));
                if (wtop && topbad(a) && !topbad(b)) || (!wtop && register_break(a) >= 64 && register_break(b) < 64) { let mut w = recent.clone(); w.push((a, 4)); seen = Some(w); } }
            // --wlast: the same watch, but keep the LAST time the top row went out of order (the one the game never repaired)
            if watch > 0 && g < watch && wlast { recent.push((b, d)); if recent.len() > 9 { recent.remove(0); }
                let topbad = |x: Board| max_exp(x) >= 9 && (cell(x, 0) < cell(x, 1) || cell(x, 1) < cell(x, 2) || cell(x, 2) < cell(x, 3) && cell(x, 3) >= 6);
                if topbad(a) && !topbad(b) { let mut w = recent.clone(); w.push((a, 4)); seen = Some(w); } } if d != UP && d != LEFT && a & 0xFFFF != b & 0xFFFF { forced += 1; if first_forced == 0 { first_forced = moves + 1; } }
            // --wopen E: print the boards of the first games from the moment a tile 2^E is made
            if wopen > 0 && g < 3 { if max_exp(a) == wopen && max_exp(b) < wopen { since = 0; println!("  game {}: the {} is made", g, 1u64 << wopen); }
                if since < 16 { println!("      {}   {}   frame {}", fmt(b), ["left", "right", "up", "down"][d], frame); since += 1; } }
            if max_exp(b) >= 9 { let fbb = if p.v >= 12 { g2048::blkt::fsym(b, frame) } else { b }; PST[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if (0..4).all(|i| cell(fbb, i) != 0) { PST[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed); if row_locked(fbb, 0) { PST[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                    let sh = shape(fbb); for k in 0..5 { if sh[k] { SHP[k].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
                    if max_exp(fbb) <= STMAX.load(std::sync::atomic::Ordering::Relaxed) { TINV[6].fetch_add(1, std::sync::atomic::Ordering::Relaxed); if turn_small(fbb) { TINV[7].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } } }
                if (4..8).all(|i| cell(fbb, i) != 0) { PST[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } PST[4].fetch_add(empties(fbb), std::sync::atomic::Ordering::Relaxed);
                if cell(fbb, 0) == max_exp(fbb) { PST[5].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
            if dumpevery > 0 && moves % dumpevery == 0 && max_exp(b) >= dumpmin { dumped.push(b); }
            b = spawn(a, &mut rng); moves += 1;
            if glist.is_some() {   // the luck of the tile that came: U(the board that came) - the mean of U over the boards that could have come
                let (af, bf) = if p.v >= 12 { (g2048::blkt::fsym(a, frame), g2048::blkt::fsym(b, frame)) } else { (a, b) };
                let band = (((0..16).map(|i| { let e = (a >> (4 * i)) & 15; if e == 0 { 0u64 } else { 1u64 << e } }).sum::<u64>()) >> 10).min(63) as usize;
                for k in 0..(if gluck2 { 2 } else { 1 }) {
                    let u = |y: Board| -> f64 { let (mut m, mut any) = (f64::MIN, false); for d in 0..4 { let z = p.t.mv(y, d).0; if z != y { any = true; m = f64::max(m, if k == 0 { p.score4(z) } else { p.leaf(z, false) }); } } if any { m } else { 0.0 } };
                    let (mut sum, mut tot) = (0f64, 0f64); for i in 0..16 { if (af >> (4 * i)) & 15 != 0 { continue; } for (tile, w) in [(1u64, 0.9f64), (2, 0.1)] { tot += w; sum += w * u(af | tile << (4 * i)); } }
                    rl[k][band] += u(bf) - sum / tot; } }
            // onset of the blocked end: the top row is full, its end is 4 times or more under a tile of the second row, and it was
            // not so on the board before. Who did it: the move itself (its direction) or the new tile.
            if max_exp(b) >= 9 { let fa = if p.v >= 12 { g2048::blkt::fsym(a, frame) } else { a }; let fn_ = if p.v >= 12 { g2048::blkt::fsym(b, frame) } else { b };
                if let Some(c) = refill(fb, fa, fn_) { RFL[c].fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                if let Some(c) = opening(fb, fd, fa) { OPN[c].fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                if cell(fb, 0) == max_exp(fb) && max_exp(fb) >= 9 && max_exp(fb) <= STMAX.load(std::sync::atomic::Ordering::Relaxed) { RFL[4].fetch_add(1, std::sync::atomic::Ordering::Relaxed); if (1..4).any(|q| cell(fb, q) == 0) { RFL[5].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
                let bad = |x: Board| if oncond == 1 { cell(x, 7) != 0 && cell(x, 6) > cell(x, 7) && max_exp(x) <= STMAX.load(std::sync::atomic::Ordering::Relaxed) } else { (0..4).all(|q| cell(x, q) != 0) && shape(x)[1] };
                if bad(fn_) && !bad(fb) { onsets += 1;
                    // what changed: the end tile is new or smaller (who put it there), or the second row got a larger tile
                    let c = if bad(fa) { if oncond == 0 && cell(fa, 3) == cell(fb, 3) && (0..4).all(|q| cell(fb, q) != 0) { 5 } else { 1 + fd } } else { 0 };
                    TINV[c].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    onset = Some((fb, fd, fn_, c)); } } }
        if watch > 0 && g < watch { if let Some(w) = &seen { let mut o = format!("  game {}: the register breaks (a tile of 64 or more behind a smaller one in the two upper rows)\n", g); for (h, m) in w { o += &format!("      {}   {}\n", fmt(*h), ["left", "right", "up", "down", ""][*m]); } print!("{}", o); } }
        FORCED.fetch_add(forced, std::sync::atomic::Ordering::Relaxed); if forced > 0 { GF.fetch_add(1, std::sync::atomic::Ordering::Relaxed); LATE.fetch_add(moves - first_forced, std::sync::atomic::Ordering::Relaxed); }
        CAUSE[cause].fetch_add(1, std::sync::atomic::Ordering::Relaxed); let _ = cause_exp;
        if !dumped.is_empty() { DUMP.lock().unwrap().extend_from_slice(&dumped); }
        ONS[6].fetch_add(onsets, std::sync::atomic::Ordering::Relaxed);
        if let Some((ob, od, on, oc)) = onset { ONS[oc].fetch_add(1, std::sync::atomic::Ordering::Relaxed); ONS[7].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if wonset > 0 && g < wonset { println!("   last onset ({}): {}   played {}   then {}", ["new tile", "left", "right", "up", "down", "the second row grew"][oc], fmt(ob), ["left", "right", "up", "down"][od], fmt(on)); } }
        if wfatal > 0 && g < wfatal { if let Some((fb, fd, nal, rm)) = fatal { println!("   fatal: {}   played {}   ({} rail moves{})", fmt(fb), ["left", "right", "up", "down"][fd], if rm { nal } else { 0 }, if rm { "" } else { ", forced" }); } }
        if glist.is_some() || stopat < 99 || stopsum > 0 { gl.lock().unwrap().push((g as usize, arrived, moves, max_exp(b), b, rl)); }
        (max_exp(b), moves, hist) }).collect();
    { let mut v = gl.into_inner().unwrap(); v.sort_by_key(|x| x.0);
      if let Some(f) = &glist { use std::fmt::Write as _; let mut o = String::new();
          for x in &v { let z = if stopat < 99 || stopsum > 0 { x.1 } else { x.3 >= lwin }; write!(o, "{} 1 {} {}", z as u32, x.2, x.3).unwrap(); for k in 0..2 { for j in 0..64 { if x.5[k][j] == 0.0 { o.push_str(" 0"); } else { write!(o, " {:.6e}", x.5[k][j]).unwrap(); } } } o.push('\n'); }
          std::fs::write(f, o).unwrap(); }
      if let Some(f) = opt("--arrivals") { let mut bytes: Vec<u8> = Vec::new(); for x in v.iter().filter(|x| x.1) { bytes.extend_from_slice(&x.4.to_le_bytes()); } std::fs::write(&f, &bytes).unwrap();
          println!("   --stopat {} --stopsum {}: {} of {} games arrived; their boards are in {}", stopat, stopsum, v.iter().filter(|x| x.1).count(), v.len(), f); } }
    { let c: Vec<u64> = CAUSE.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect(); let t: u64 = c.iter().sum();
      println!("   the last time the top row went out of order (never repaired): no rail move was left {:.1}% | an up move {:.1}% | a left move {:.1}% | a down move {:.1}% | a right move {:.1}% | the top row was in order at the end {:.1}%",
        100.0 * c[0] as f64 / t as f64, 100.0 * c[1] as f64 / t as f64, 100.0 * c[2] as f64 / t as f64, 100.0 * c[3] as f64 / t as f64, 100.0 * c[4] as f64 / t as f64, 100.0 * c[5] as f64 / t as f64); }
    { let q: Vec<f64> = PST.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect();
      println!("   the player's boards with a 512 or more: top row full {:.1}%, full and locked {:.1}%, second row full {:.1}%, largest tile in the corner {:.1}%, empty cells {:.2} on average", 100.0 * q[1] / q[0], 100.0 * q[2] / q[0], 100.0 * q[3] / q[0], 100.0 * q[5] / q[0], q[4] / q[0]);
      let h: Vec<f64> = SHP.iter().map(|x| 100.0 * x.load(std::sync::atomic::Ordering::Relaxed) as f64 / q[1]).collect();
      println!("   the player's boards with a 512 or more and a full top row: the end of the top row smaller than a tile of the second row {:.1}% (by 4 times or more {:.1}%), the largest tile of the second row at the turn {:.1}%, under the corner {:.1}%, the top row holds the four largest tiles {:.1}%", h[0], h[1], h[2], h[3], h[4]); }
    { let o: Vec<f64> = ONS.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); let n = o[7].max(1.0);
      println!("   the end of the top row falls 4 times or more under a tile of the second row {:.1} times per game; the last time (never repaired) it came from: a new tile {:.1}% | a left {:.1}% | a right {:.1}% | an up {:.1}% | a down {:.1}% | the second row grew past the end tile {:.1}%",
          o[6] / games as f64, 100.0 * o[0] / n, 100.0 * o[1] / n, 100.0 * o[2] / n, 100.0 * o[3] / n, 100.0 * o[4] / n, 100.0 * o[5] / n); }
    { let r: Vec<f64> = RFL.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); let t = (r[0] + r[1] + r[2] + r[3]).max(1.0);
      println!("   the player's open cells in the top row's tail: open on {:.1}% of the boards; {:.1} refills per 1,000 moves; filled by a new tile {:.1}% | by the largest tile left below {:.1}% | by a smaller tile {:.1}% | by a slide of the top row {:.1}%",
          100.0 * r[5] / r[4].max(1.0), 1000.0 * t / r[4].max(1.0), 100.0 * r[0] / t, 100.0 * r[1] / t, 100.0 * r[2] / t, 100.0 * r[3] / t); }
    { let o: Vec<f64> = OPN.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); let n = (RFL[4].load(std::sync::atomic::Ordering::Relaxed) as f64).max(1.0);
      println!("   the player opens its full top row, per 1,000 moves: by the carry (the row held the four largest tiles) {:.2} | by a merge along the row while a larger tile stood below {:.2} | by a drop {:.2} | by a slide to the right {:.2}", 1000.0 * o[0] / n, 1000.0 * o[1] / n, 1000.0 * o[2] / n, 1000.0 * o[3] / n); }
    { let o: Vec<f64> = TINV.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); let n = (o[0] + o[1] + o[2] + o[3] + o[4] + o[5]).max(1.0);
      println!("   every onset of the watched state (--oncond {}): by a new tile {:.1}% | a left {:.1}% | a right {:.1}% | an up {:.1}% | a down {:.1}% | other {:.1}%", oncond, 100.0 * o[0] / n, 100.0 * o[1] / n, 100.0 * o[2] / n, 100.0 * o[3] / n, 100.0 * o[4] / n, 100.0 * o[5] / n); }
    println!("   the player's boards with a full top row (largest tile up to 2^--stmax): a smaller tile at the turn in front of a larger one of the second row {:.1}%", 100.0 * TINV[7].load(std::sync::atomic::Ordering::Relaxed) as f64 / (TINV[6].load(std::sync::atomic::Ordering::Relaxed) as f64).max(1.0));
    if let Some(f) = opt("--dumpboards") { let d = DUMP.lock().unwrap(); let mut raw = Vec::with_capacity(d.len() * 8); for b in d.iter() { raw.extend_from_slice(&b.to_le_bytes()); } std::fs::write(&f, raw).unwrap(); println!("   {} boards written to {f}", d.len()); }
    println!("   moves that broke the top row (forced, no rail move was left): {:.2} per game, in {:.1}% of the games; those games last {:.0} more moves after the first one",
        FORCED.load(std::sync::atomic::Ordering::Relaxed) as f64 / games as f64, 100.0 * GF.load(std::sync::atomic::Ordering::Relaxed) as f64 / games as f64, LATE.load(std::sync::atomic::Ordering::Relaxed) as f64 / GF.load(std::sync::atomic::Ordering::Relaxed).max(1) as f64);
    let n = res.len() as f64; println!("rails v{}: {} games, mean length {:.0} moves", v, games, res.iter().map(|x| x.1 as f64).sum::<f64>() / n);
    for e in 9..=15 { let c = res.iter().filter(|x| x.0 >= e).count(); println!("   reach {:5}: {:6.2}%", 1u64 << e, 100.0 * c as f64 / n); }
    // where the order of the snake first breaks on the last board of each game (0 to 15 = position along the snake, 16 = whole)
    { let mut at = [0u64; 5]; for x in &res { let b = *x.2.last().unwrap(); let mut prev = 16u32; let mut i = 0; while i < 16 { let e = cell(b, SNAKE[i]); if e == 0 || e > prev { break; } prev = e; i += 1; } at[(i / 4).min(4)] += 1; }
      println!("   last board: the snake is in order up to the top row {:.1}%, second row {:.1}%, third row {:.1}%, bottom row {:.1}%, all sixteen cells {:.1}%", 100.0 * at[0] as f64 / n, 100.0 * at[1] as f64 / n, 100.0 * at[2] as f64 / n, 100.0 * at[3] as f64 / n, 100.0 * at[4] as f64 / n); }
    // tile sum at the death, by largest tile reached: how far into the next stage the games get
    { for e in 10..14u32 { let mut v: Vec<u64> = res.iter().filter(|x| x.0 == e).map(|x| { let b = *x.2.last().unwrap(); (0..16).map(|i| val(cell(b, i))).sum::<u64>() }).collect(); if v.len() < 20 { continue; } v.sort();
        println!("   games that end with a largest tile of {:5} ({} games): tile sum at the death: tenth {}, median {}, ninetieth {} (the next tile needs {})", 1u64 << e, v.len(), v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10], 2u64 << e); } }
    if deaths > 0 { let mut r: Vec<&(u32, u64, Vec<Board>)> = res.iter().collect(); r.sort_by_key(|x| x.1); let step = (r.len() / deaths).max(1);
        for x in r.iter().step_by(step).take(deaths) { println!("  a game of {} moves, largest tile {}:", x.1, 1u64 << x.0); for h in &x.2 { println!("      {}", fmt(*h)); } } }
}
