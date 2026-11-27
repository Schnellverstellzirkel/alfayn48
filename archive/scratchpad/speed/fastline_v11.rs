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
#[inline(always)] fn lvc_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("G2048_LVC").map_or(true, |v| v != "0")) }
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
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 { let l: &[f64; 65536] = (&ml[..65536]).try_into().unwrap(); /* rails reads the first 65,536 numbers for v == 30 */ leaf_lines::<false, f64>(t, l, l, a, skip4, std::ptr::null_mut()) }
/// `Player::leaf_b` for v == 31 with the table of the squares (`sq`, 65,536 numbers): the line sum, then the nine squares.
pub fn leaf31(t: &Tables, ml: &[f64], sq: &[f64], a: Board, skip4: bool) -> f64 { leaf_lines::<true, f64>(t, ml.try_into().unwrap(), sq.try_into().unwrap(), a, skip4, std::ptr::null_mut()) }
/// `vt`: a table of 2^LVBITS board values of this thread for these tables (the value of a board after a new tile and a
/// move, a function of the board alone), or null for none
#[inline(always)] fn leaf_lines<const SQ: bool, T: Val>(t: &Tables, l: &[T; 65536], q: &[T; 65536], a: Board, skip4: bool, vt: *mut (u64, f64)) -> f64 {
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
    let (o0, tf0, ot0, f0) = dir!(a, &t.pk_left); let (o1, tf1, ot1, f1) = dir!(a, &t.pk_right);
    let (o2, tf2, ot2, f2) = dir!(ta, &t.pk_left); let (o3, tf3, ot3, f3) = dir!(ta, &t.pk_right);
    // the score of the board after one move: `line` is the line with the new tile (row j for $own_first, column j else)
    macro_rules! mv { ($tab:expr, $line:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $f:expr, $own_first:expr) => { {
        let line: usize = $line; let j: usize = $j; let delta = ($tab[line] & 0xFFFF) as usize; let moved = line ^ delta;
        let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j);
        if delta as u32 | ($ot & !(1u32 << j)) == 0 { f64::MIN } else {   // f64::MIN: no line moves, the move is not legal
            // the moved board itself: the moved afterstate with line j replaced (rows), or `cross` (columns)
            let x: u64 = if $own_first { ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j) } else { cross };
            let ve = if vt.is_null() { vt } else { unsafe { vt.add((x.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - LVBITS)) as usize) } };
            if !ve.is_null() && unsafe { (*ve).0 } == x { unsafe { (*ve).1 } } else {
                let cr = rows(cross); let mut o: [f64; 4] = $o; o[j] = l[moved].f();
                let v = if $own_first { o[0] + o[1] + o[2] + o[3] + l[cr[0]].f() + l[cr[1]].f() + l[cr[2]].f() + l[cr[3]].f() } else { l[cr[0]].f() + l[cr[1]].f() + l[cr[2]].f() + l[cr[3]].f() + o[0] + o[1] + o[2] + o[3] };
                let v = if SQ { squares(q, x, v) } else { v };
                if !ve.is_null() { unsafe { *ve = (x, v); } }
                v } }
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
// Version 31 with stages (2026-11-18, cycle 8). The stage of a board is given by its largest tile. A move after a new
// tile raises the largest tile only by merging two of them (or, on a board of tiles 2 and 4, with the new tile). So
// every board of a leaf is at the stage of its afterstate, unless the afterstate holds its largest tile twice and the
// next size starts a stage: those leaves, a few percent, are scored board by board with the stage of each board.

/// the tables of rails --v 31 --ltab per stage: lines, squares (the f64 of rails)
pub struct Tab31 { l: Vec<f64>, q: Vec<f64>, l32: Vec<f32>, q32: Vec<f32>, stage_of: [u8; 17], id: u64 }
const LVBITS: u32 = 12;
thread_local! { static LVC: std::cell::RefCell<(u64, Vec<(u64, f64)>)> = const { std::cell::RefCell::new((0, Vec::new())) }; }
static TID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
impl Tab31 {
    /// None when the tables are not one line table and one square table of 65,536 numbers per stage (stages = the listed
    /// exponents, as rails --lstages; no stage: one pair)
    pub fn new(ml: &[f64], sq: &[f64], stages: &[u32]) -> Option<Tab31> {
        let ns = stages.len() + 1;
        if ml.len() != ns * 65536 || sq.len() != ns * 65536 || ns > 255 { return None; }
        let mut stage_of = [0u8; 17]; for m in 0..17u32 { stage_of[m as usize] = stages.iter().filter(|&&e| m >= e).count() as u8; }
        // G2048_LT32=1: the file of --ltab holds f32 and rails widens them, so the same numbers can be kept as f32 here
        // (half the cache) and widened at the read: the same f64. Measured on 2 cores: 3% slower than the f64 (the
        // widening costs what the cache gains), so it is not the default.
        let narrow = std::env::var("G2048_LT32").map_or(false, |v| v == "1") && ml.iter().chain(sq.iter()).all(|&x| (x as f32) as f64 == x);
        let (l32, q32) = if narrow { (ml.iter().map(|&x| x as f32).collect(), sq.iter().map(|&x| x as f32).collect()) } else { (Vec::new(), Vec::new()) };
        Some(Tab31 { l: ml.to_vec(), q: sq.to_vec(), l32, q32, stage_of, id: TID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) })
    }
    #[inline(always)] fn tabs(&self, st: usize) -> (&[f64; 65536], &[f64; 65536]) {
        ((&self.l[st * 65536..(st + 1) * 65536]).try_into().unwrap(), (&self.q[st * 65536..(st + 1) * 65536]).try_into().unwrap()) }
    /// the score of rails for v == 31: the stage of the board, eight lines, nine squares, in that order
    pub fn full(&self, a: Board) -> f64 { let (l, q) = self.tabs(self.stage_of[crate::board::max_exp(a) as usize] as usize); squares(q, a, score30(l, a, transpose(a))) }
    /// `Player::leaf_b` of rails for v == 31: the mean over the new tiles of the best score after my reply (a dead board counts 0)
    pub fn leaf(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let m = crate::board::max_exp(a) as usize; let st = self.stage_of[m] as usize;
        if self.stage_of[(m + 1).min(16)] as usize != st {   // a tile one size up would change the stage: can a move make one?
            let twice = { let z = a ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
            if twice || m <= 2 { return self.leaf_stages(t, a, skip4); } }
        // the table of board values of this thread for these tables (G2048_LVC=0: none). Every board of such a leaf is at
        // the stage of the afterstate, so its value is the value of rails for that board whatever leaf asks for it.
        let vt = if lvc_on() { LVC.with(|c| { let mut c = c.borrow_mut(); if c.0 != self.id { c.0 = self.id; c.1.clear(); c.1.resize(1 << LVBITS, (0u64, 0f64)); } c.1.as_mut_ptr() }) } else { std::ptr::null_mut() };
        if !self.l32.is_empty() { let l: &[f32; 65536] = (&self.l32[st * 65536..(st + 1) * 65536]).try_into().unwrap(); let q: &[f32; 65536] = (&self.q32[st * 65536..(st + 1) * 65536]).try_into().unwrap();
            return leaf_lines::<true, f32>(t, l, q, a, skip4, vt); }
        let (l, q) = self.tabs(st); leaf_lines::<true, f64>(t, l, q, a, skip4, vt)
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

// ---------------------------------------------------------------------------------------------------------------------
// Any set of shapes, read band by band (2026-11-18, cycle 10; rails --v 31 --ltab FILE --lshapes lines,squares,L,T,S).
// Every placement of the trainer's shapes lies in two rows next to each other or in two columns next to each other. The
// board is cut into 6 bands: the pairs of rows (0,1), (1,2), (2,3), then the pairs of columns (0,1), (1,2), (2,3). A
// placement belongs to the first band that holds it (rows before columns). The value of a board is defined as
//     the sum over the bands, in that order, each added to a total that starts at 0f32, of
//     the band sum = the table entries of its placements, in the order of the shapes of the list and of their placements
//     in the layout, each added to a sum that starts at 0f32,
// with the tables of the stage of the board (by its largest tile). This is the order of src/fasttd.rs `Bands::v_sums`
// (the trainer's --evalsums), so the two readers give the same f32 on the same tables. A band sum depends on the 8 cells
// of its band and on the stage: it is kept in a table per thread, and a board costs 6 reads when its bands were seen.
// The table holds 2^16 band sums per thread (1 MB). Measured on lines, squares, L at 3 tiles, 4 games: 2^14 12.0 CPU s,
// 2^16 10.6 s, 2^18 11.8 s, 2^20 18.9 s.

#[cfg(target_feature = "bmi2")] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { unsafe { core::arch::x86_64::_pext_u64(cells, mask) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { let (mut o, mut k, mut m) = (0u64, 0, mask); while m != 0 { let b = m.trailing_zeros(); o |= ((cells >> b) & 1) << k; k += 1; m &= m - 1; } o }
/// one placement inside its band: its table (the place of its shape in the list) and the four nibbles of the band it reads
struct Sp { tab: usize, sh: [u8; 4], mask: u64 }
/// the tables of rails --lshapes: per stage one table of 65,536 f32 per shape, in the order of the list
pub struct Shapes { w: Vec<f32>, per: usize, stage_of: [u8; 17], band: [Vec<Sp>; 6], reads: usize, id: u64 }
const SBITS: u32 = 16;
thread_local! { static SBC: std::cell::RefCell<(u64, Vec<(u64, f32)>)> = const { std::cell::RefCell::new((0, Vec::new())) }; }
/// slots of the table of board values of a thread (as a power of two): the value of a board after a new tile and a move.
/// Counted on five shapes with four stages: 61% of these boards were valued among the last few thousand (two new tiles
/// in different lines commute with the moves along those lines, so the leaves of one look-ahead share their boards).
const VBITS: u32 = 12;
static SID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Shapes {
    /// `values`: the numbers of the file. `names`: the shapes whose tables the file holds per stage, in order
    /// ("lines,squares,L"). `stages`: the exponents of --lstages. `layout`: the text of eval/tdlines_layout.txt (for every
    /// shape "shape NAME placements N table K", then N lines of four cells, cell = 4 * row + column, in index order).
    pub fn new(values: Vec<f32>, names: &str, stages: &[u32], layout: &str) -> Result<Shapes, String> {
        let mut lists: Vec<(String, Vec<[usize; 4]>)> = Vec::new();
        for line in layout.lines() { let f: Vec<&str> = line.split_whitespace().collect();
            if f.is_empty() || f[0].starts_with('#') { continue; }
            if f[0] == "shape" { if f.len() < 2 { return Err("layout: a shape line without a name".into()); } lists.push((f[1].to_string(), Vec::new())); continue; }
            let c: Vec<usize> = f.iter().filter_map(|x| x.parse().ok()).collect();
            if c.len() != 4 || c.iter().any(|&x| x > 15) || lists.is_empty() { return Err(format!("layout: not a placement: {line}")); }
            lists.last_mut().unwrap().1.push([c[0], c[1], c[2], c[3]]); }
        let names: Vec<&str> = names.split(',').collect(); let nsh = names.len(); let ns = stages.len() + 1; let per = nsh * 65536;
        if values.len() != ns * per { return Err(format!("the file holds {} numbers, {} shapes and {} stages need {}", values.len(), nsh, ns, ns * per)); }
        let mut band: [Vec<Sp>; 6] = Default::default(); let mut reads = 0;
        for (tab, name) in names.iter().enumerate() {
            let places = &lists.iter().find(|l| l.0 == *name).ok_or(format!("the layout has no shape {name}"))?.1;
            for p in places { let rows = p.map(|c| c >> 2); let cols = p.map(|c| c & 3);
                let (r0, r1, c0, c1) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap(), *cols.iter().min().unwrap(), *cols.iter().max().unwrap());
                // a pair of rows k, k + 1 holds the cell (r, c) at nibble 4 (r - k) + c; a pair of columns at nibble 4 (c - k) + r (the transposed board)
                let (b, sh) = if r1 - r0 <= 1 { let k = r0.min(2); (k, [0, 1, 2, 3].map(|j| (4 * (4 * (rows[j] - k) + cols[j])) as u8)) }
                              else if c1 - c0 <= 1 { let k = c0.min(2); (3 + k, [0, 1, 2, 3].map(|j| (4 * (4 * (cols[j] - k) + rows[j])) as u8)) }
                              else { return Err(format!("a placement of {name} does not lie in two rows or two columns next to each other")); };
                // when the four nibbles come in rising order the index is one pext of the band
                let mask = if sh[0] < sh[1] && sh[1] < sh[2] && sh[2] < sh[3] { 15u64 << sh[0] | 15u64 << sh[1] | 15u64 << sh[2] | 15u64 << sh[3] } else { 0 };
                band[b].push(Sp { tab, sh, mask }); reads += 1; } }
        let mut stage_of = [0u8; 17]; for m in 0..17u32 { stage_of[m as usize] = stages.iter().filter(|&&e| m >= e).count() as u8; }
        Ok(Shapes { w: values, per, stage_of, band, reads, id: SID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) })
    }
    /// from the file of --ltab (f32 little endian) and the layout file
    pub fn load(file: &str, names: &str, stages: &[u32], layout_file: &str) -> Result<Shapes, String> {
        let raw = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?; let layout = std::fs::read_to_string(layout_file).map_err(|e| format!("{layout_file}: {e}"))?;
        Shapes::new(raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(), names, stages, &layout)
    }
    /// table reads per board without the band table
    pub fn reads(&self) -> usize { self.reads }
    #[inline(always)] fn band_sum(&self, base: usize, k: usize, cells: u64) -> f32 { let mut t = 0f32; debug_assert!(base + self.per <= self.w.len());
        let wp = unsafe { self.w.as_ptr().add(base) };   // base + tab * 65536 + index stays inside the tables of the stage
        for p in &self.band[k] {
            let i = if p.mask != 0 { pext4(cells, p.mask) } else { ((cells >> p.sh[0]) & 15) | (((cells >> p.sh[1]) & 15) << 4) | (((cells >> p.sh[2]) & 15) << 8) | (((cells >> p.sh[3]) & 15) << 12) };
            t += unsafe { *wp.add(p.tab * 65536 + (i & 0xFFFF) as usize) }; }
        t }
    #[inline(always)] fn cells(b: Board, tb: Board, k: usize) -> u64 { ((if k < 3 { b } else { tb }) >> (16 * (k % 3))) & 0xFFFF_FFFF }
    /// the value of a board, every band read from the tables (the definition; no table of band sums)
    pub fn full(&self, b: Board) -> f32 { let st = self.stage_of[crate::board::max_exp(b) as usize] as usize; let tb = transpose(b); let mut s = 0f32;
        for k in 0..6 { if self.band[k].is_empty() { continue; } s += self.band_sum(st * self.per, k, Self::cells(b, tb, k)); }
        s }
    /// the same number through the table of band sums of this thread
    pub fn value(&self, b: Board) -> f32 { let st = self.stage_of[crate::board::max_exp(b) as usize] as usize; let tb = transpose(b); let mut s = 0f32;
        SBC.with(|c| { let mut c = c.borrow_mut();
            if c.0 != self.id { c.0 = self.id; c.1.clear(); c.1.resize((1 << SBITS) + (1 << VBITS), (0u64, 0f32)); }   // other tables: nothing kept
            for k in 0..6 { if self.band[k].is_empty() { continue; } let cells = Self::cells(b, tb, k);
                let key = cells | (k as u64) << 32 | (st as u64) << 40 | 1 << 63;
                let e = unsafe { c.1.get_unchecked_mut((key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - SBITS)) as usize) };
                if e.0 != key { *e = (key, self.band_sum(st * self.per, k, cells)); }
                s += e.1; } });
        s }
    /// the band sum of the 8 cells `cells` of band k at stage st, through the table of band sums `tab` of this thread
    #[inline(always)] unsafe fn probe(&self, tab: *mut (u64, f32), st: usize, k: usize, cells: u64) -> f32 {
        let key = cells | (k as u64) << 32 | (st as u64) << 40 | 1 << 63;
        let e = tab.add((key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - SBITS)) as usize);
        if (*e).0 != key { self.fill(e, key, st, k, cells); }
        (*e).1 }
    #[cold] #[inline(never)] unsafe fn fill(&self, e: *mut (u64, f32), key: u64, st: usize, k: usize, cells: u64) { *e = (key, self.band_sum(st * self.per, k, cells)); }
    /// `Player::leaf_b` of rails with these tables: the mean over the new tiles of the best value after my reply (a dead
    /// board counts 0), cells, tiles and directions in the order of rails.
    /// A board after a new tile and a move is the moved afterstate with one line replaced: the 1 or 2 bands along that
    /// line and the 3 bands across it are asked again, the other band sums are those of the moved afterstate. A move
    /// raises the largest tile only by merging two of them, so a board of the leaf is at the stage of the afterstate
    /// unless it holds a tile one size above the afterstate's largest and that size starts a stage: such a board (looked
    /// for only when the afterstate holds its largest tile twice) is read in full at its own stage.
    pub fn leaf(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let m = crate::board::max_exp(a) as usize; let st = self.stage_of[m] as usize;
        let has_nib = |b: u64, v: u64| { let z = b ^ (v * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111) != 0 };
        let st_up = self.stage_of[(m + 1).min(16)] as usize; let up = (m as u64 + 1).min(15);
        // can a board of this leaf be at the next stage? only if two tiles of the largest size are there to merge
        let risky = st_up != st && { let z = a ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
        if m <= 2 && st_up != st { return self.leaf_plain(t, a, skip4); }   // the new tile itself can make the largest tile: board by board
        // the table of band sums, and behind it the table of board values (the value of a board depends on the board alone)
        let tab = SBC.with(|c| { let mut c = c.borrow_mut(); if c.0 != self.id { c.0 = self.id; c.1.clear(); c.1.resize((1 << SBITS) + (1 << VBITS), (0u64, 0f32)); } c.1.as_mut_ptr() });
        let vtab = unsafe { tab.add(1 << SBITS) };
        let ta = transpose(a); let has = [0, 1, 2, 3, 4, 5].map(|k| !self.band[k].is_empty());
        const M: u64 = 0x000F_000F_000F_000F;
        // per direction: the moved afterstate in its own orientation and transposed, which lines move, its 3 band sums along the lines
        macro_rules! dir { ($s:expr, $tab:expr, $rows:expr) => { { let s: u64 = $s; let pk: &[u32; 65536] = $tab; let r = rows(s);
            let e = [pk[r[0]] & 0xFFFF, pk[r[1]] & 0xFFFF, pk[r[2]] & 0xFFFF, pk[r[3]] & 0xFFFF];
            let full = e[0] as u64 | (e[1] as u64) << 16 | (e[2] as u64) << 32 | (e[3] as u64) << 48;
            let f = s ^ full; let tf = transpose(f); let (b, tb): (u64, u64) = if $rows { (f, tf) } else { (tf, f) };
            let mv = (e[0] != 0) as u32 | ((e[1] != 0) as u32) << 1 | ((e[2] != 0) as u32) << 2 | ((e[3] != 0) as u32) << 3;
            // only the bands along the moved lines are ever taken from the moved afterstate (the bands across are always read again)
            let mut base = [0f32; 6]; let k0 = if $rows { 0 } else { 3 }; for k in k0..k0 + 3 { if has[k] { base[k] = unsafe { self.probe(tab, st, k, Self::cells(b, tb, k)) }; } }
            (f, tf, mv, base) } } }
        let (f0, tf0, ot0, s0) = dir!(a, &t.pk_left, true); let (f1, tf1, ot1, s1) = dir!(a, &t.pk_right, true);
        let (f2, tf2, ot2, s2) = dir!(ta, &t.pk_left, false); let (f3, tf3, ot3, s3) = dir!(ta, &t.pk_right, false);
        // the value of the board after one move, or f64::MIN when no line moves. `line`: the line with the new tile (row j
        // when $rows, column j else). Bands 0 to 2 are pairs of rows, 3 to 5 pairs of columns.
        macro_rules! mv { ($pk:expr, $line:expr, $j:expr, $f:expr, $tf:expr, $ot:expr, $base:expr, $rows:expr) => { {
            let line: usize = $line & 0xFFFF; let j: usize = $j; let delta = ($pk[line] & 0xFFFF) as usize; let moved = line ^ delta;
            if delta as u32 | ($ot & !(1u32 << j)) == 0 { f64::MIN } else {
                let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j); let own = ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j);
                let (x, tx): (u64, u64) = if $rows { (own, cross) } else { (cross, own) };
                let ve = unsafe { vtab.add((x.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - VBITS)) as usize) };
                if unsafe { (*ve).0 } == x { unsafe { (*ve).1 as f64 } } else { let mut s = 0f32;
                // a board that made a tile of the next stage: all its bands at that stage
                let next = risky && has_nib(x, up); let stx = if next { st_up } else { st };
                // bands 0 to 2 lie along the rows of x, bands 3 to 5 along the rows of tx; a band along the moved line is
                // read again only when it holds line j
                macro_rules! term { ($k:literal, $b:expr, $sh:literal, $along:expr) => { if has[$k] {
                    s += if next || !$along || $k % 3 == j || $k % 3 + 1 == j { unsafe { self.probe(tab, stx, $k, ($b >> $sh) & 0xFFFF_FFFF) } } else { $base[$k] }; } } }
                term!(0, x, 0, $rows); term!(1, x, 16, $rows); term!(2, x, 32, $rows);
                term!(3, tx, 0, !$rows); term!(4, tx, 16, !$rows); term!(5, tx, 32, !$rows);
                unsafe { *ve = (x, s); }
                s as f64 } } } } }
        let nt = if skip4 { 1 } else { 2 }; let wt: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
        let (mut sum, mut tot) = (0f64, 0f64);
        let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
        while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
            let (rowa, cola) = (((a >> (16 * r)) & 0xFFFF) as usize, ((ta >> (16 * c)) & 0xFFFF) as usize);
            for te in 0..nt { let w = wt[te]; tot += w;
                let (hl, vl) = (rowa | (te + 1) << (4 * c), cola | (te + 1) << (4 * r));
                let mut best = f64::max(f64::MIN, mv!(t.pk_left, hl, r, f0, tf0, ot0, s0, true));
                best = f64::max(best, mv!(t.pk_right, hl, r, f1, tf1, ot1, s1, true));
                best = f64::max(best, mv!(t.pk_left, vl, c, f2, tf2, ot2, s2, false));
                best = f64::max(best, mv!(t.pk_right, vl, c, f3, tf3, ot3, s3, false));
                if best == f64::MIN { continue; }   // no move is legal: a dead board counts 0
                sum += w * best; } }
        if tot > 0.0 { sum / tot } else { self.value(a) as f64 }
    }
    /// the same leaf, every board valued in full at its own stage
    #[inline(never)] pub fn leaf_plain(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] }; let sp = t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);
        let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
        while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1;
            for &(e, w) in tiles { let b2 = a | e << (4 * i); tot += w; let (x, _) = t.mv4(&sp, i, e); let (mut best, mut any) = (f64::MIN, false);
                for d in 0..4 { if x[d] != b2 { best = f64::max(best, self.value(x[d]) as f64); any = true; } }
                if any { sum += w * best; } } }
        if tot > 0.0 { sum / tot } else { self.value(a) as f64 }
    }
}
