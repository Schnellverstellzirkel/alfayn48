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
pub fn leaf30(t: &Tables, ml: &[f64], a: Board, skip4: bool) -> f64 { let l: &[f64; 65536] = (&ml[..65536]).try_into().unwrap(); /* rails reads the first 65,536 numbers for v == 30 */ leaf_lines::<false, f64>(t, l, l, a, skip4) }
/// `Player::leaf_b` for v == 31 with the table of the squares (`sq`, 65,536 numbers): the line sum, then the nine squares.
pub fn leaf31(t: &Tables, ml: &[f64], sq: &[f64], a: Board, skip4: bool) -> f64 { leaf_lines::<true, f64>(t, ml.try_into().unwrap(), sq.try_into().unwrap(), a, skip4) }
#[inline(always)] fn leaf_lines<const SQ: bool, T: Val>(t: &Tables, l: &[T; 65536], q: &[T; 65536], a: Board, skip4: bool) -> f64 {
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
pub struct Tab31 { l: Vec<f64>, q: Vec<f64>, l32: Vec<f32>, q32: Vec<f32>, stage_of: [u8; 17] }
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
        Some(Tab31 { l: ml.to_vec(), q: sq.to_vec(), l32, q32, stage_of })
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
        if !self.l32.is_empty() { let l: &[f32; 65536] = (&self.l32[st * 65536..(st + 1) * 65536]).try_into().unwrap(); let q: &[f32; 65536] = (&self.q32[st * 65536..(st + 1) * 65536]).try_into().unwrap();
            return leaf_lines::<true, f32>(t, l, q, a, skip4); }
        let (l, q) = self.tabs(st); leaf_lines::<true, f64>(t, l, q, a, skip4)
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
// (With entries of 16 bytes, 1 MB per thread.) Measured on lines, squares, L at 3 tiles, 4 games: 2^14 12.0 CPU s,
// 2^16 10.6 s, 2^18 11.8 s, 2^20 18.9 s.

#[cfg(target_feature = "bmi2")] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { unsafe { core::arch::x86_64::_pext_u64(cells, mask) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { let (mut o, mut k, mut m) = (0u64, 0, mask); while m != 0 { let b = m.trailing_zeros(); o |= ((cells >> b) & 1) << k; k += 1; m &= m - 1; } o }
/// one placement inside its band: where its table starts in the numbers of the file, its count of cells (4, 5 or 6) and
/// the masks of its index. `m1` takes the nibbles it reads in rising order of their place in the band. For 4 cells the
/// product by COPIES16 holds four copies of them and `m2` takes from copy j the nibble that is cell j. For 5 and 6 cells
/// the value and a shifted copy of it are read by pairs of cells: `m2`, `m3`, `m4` take cells (0, 1), (2, 3), (4, 5).
struct Sp { off: usize, n: u32, m1: u64, m2: u64, m3: u64, m4: u64 }
/// The placements of a band in groups for the vector index (AVX-512 with VBMI; 2026-11-19). A group holds up to 16
/// placements of 4 cells, or up to 8 placements of 5 or 6 cells (`wide`), that follow each other in the band. `ctl`: for
/// each placement 4 bytes (8 when wide), byte j = the place in the band (0 to 7) of its cell j, or 8 (a zero byte) past
/// its last cell. `off`: where the table of each placement starts (wide: in the even lanes). The band sum goes through
/// the groups and their placements in the order of the band, so the f32 additions are those of the scalar loop.
#[repr(C, align(64))] #[derive(Clone, Copy)]
struct Grp { ctl: [u8; 64], off: [u32; 16], wide: u32, cnt: u32 }
/// the most placements a band may hold for the vector index (the buffer of indices of a band sum)
const IXN: usize = 240;
/// four copies of a 16-bit value in 64 bits
const COPIES16: u64 = 0x0001_0001_0001_0001;
/// The entry of index i of a table stands at i ^ (i >> FOLD) in the reader's copy (a one-to-one relabelling inside the
/// table; the file is not changed and every value is the same). The indices that occur are full of small nibbles, so
/// without the fold they crowd a few sets of the L2. Measured 2026-11-18 on a sixteen-stage table of 130 MB at --ahead 6
/// --pcut 1e-2 with both threads of a core busy, same bytes: 17% fewer L2 misses on the late boards. Shift 8 and
/// shift 5 are slower than no fold. SPEED.md has the times.
const FOLD: u32 = 7;
/// the numbers of the tables. With G2048_HUGE=1 and 32 MB or more they lie on 2 MiB pages (madvise, this process only).
/// Not the default: measured on three 6-cell tables (201 MB), the look-ahead is 10 to 20% slower on 2 MiB pages, with
/// 40 times fewer TLB misses (SPEED.md, cycle 15).
struct Buf { p: *mut f32, n: usize, lay: std::alloc::Layout }
unsafe impl Send for Buf {}
unsafe impl Sync for Buf {}
#[cfg(target_os = "linux")] extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
impl Buf {
    fn new(v: &[f32]) -> Buf { let bytes = (v.len() * 4).max(64); let big = bytes >= 32 << 20 && std::env::var("G2048_HUGE").is_ok();
        let lay = std::alloc::Layout::from_size_align(if big { (bytes + (2 << 20) - 1) & !((2 << 20) - 1) } else { bytes }, if big { 2 << 20 } else { 64 }).unwrap();
        let p = unsafe { std::alloc::alloc(lay) } as *mut f32; assert!(!p.is_null(), "no memory for the tables");
        #[cfg(target_os = "linux")] if big { unsafe { madvise(p as *mut core::ffi::c_void, lay.size(), 14); } }   // 14 = MADV_HUGEPAGE, before the first write
        unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len()); }
        Buf { p, n: v.len(), lay } }
    #[inline(always)] fn as_ptr(&self) -> *const f32 { self.p }
    #[inline(always)] fn len(&self) -> usize { self.n }
}
impl Drop for Buf { fn drop(&mut self) { unsafe { std::alloc::dealloc(self.p as *mut u8, self.lay); } } }
/// the tables of rails --lshapes: per stage one table per shape of the stage's list (16^cells f32: 65,536 for 4 cells,
/// 1,048,576 for 5, 16,777,216 for 6), in the order of the list. `band[stage][k]`: the placements of band k.
pub struct Shapes { vb: Vec<[Vec<Grp>; 6]>, w: Buf, stage_of: [u8; 17], band: Vec<[Vec<Sp>; 6]>, has: Vec<[bool; 6]>, reads: usize, id: u64,
    /// --lsums: the tile sums that start a stage after the stages by the largest tile (rising)
    sums: Vec<u64>,
    /// the tight rule of the trainer (layout line "tight E S1,..,Sk N", tdlines --tight E:S1,..,Sk; 2026-11-19): a board
    /// whose stage by tiles and sums is Sj and that has E or fewer empty cells reads the twin stage N + j - 1 (the stage
    /// blocks of the k twins follow those of the N stages in the file). (E, twin of each stage or 255, N)
    tight: Option<(u32, [u8; 64], usize)> }
const SBITS: u32 = 16;
// The table of band sums of a thread: 2^SBITS entries of 8 bytes (512 KB, half of the L2). Measured 2026-11-18 against
// 2^16 entries of 16 bytes: with both threads of a core busy 1.11 times faster on a table with 5-cell shapes at
// --ahead 6 --pcut 1e-2 and 1.065 times on five shapes at four tiles; one thread alone 1.06 and 1.08 times. 2^17 entries
// of 8 bytes are better for one thread alone (1.08, 1.12) and worse with both threads busy on the larger table (1.07). A band sum is named by 41
// bits: its 8 cells, its band (3 bits) and its stage (6 bits: 64 stages; 5 bits and 32 stages until 2026-11-19). The product of that name by an odd number, modulo 2^41,
// is another name of the same sum (the product can be undone). Its upper SBITS bits are the slot, the 25 lower bits
// are kept in the entry: slot and kept bits together are the whole name, so a found entry is the right sum.
// Entry: bit 63 set, the 25 kept bits from bit 32, the f32 in the lower half. An empty entry is 0.
// After the 2^SBITS band sums: 2 * 2^VBITS words for the table of board values (board, value).
thread_local! { static SBC: std::cell::RefCell<(u64, Vec<u64>)> = const { std::cell::RefCell::new((0, Vec::new())) }; }
const KBITS: u32 = 41;
#[inline(always)] fn band_name(cells: u64, k: usize, st: usize) -> (usize, u64) { debug_assert!(st < 64 && k < 6);
    let h = (cells | (k as u64) << 32 | (st as u64) << 35).wrapping_mul(0x9E37_79B9_7F4A_7C15) & ((1 << KBITS) - 1);
    ((h >> (KBITS - SBITS)) as usize, 1 << 63 | (h & ((1 << (KBITS - SBITS)) - 1)) << 32) }
/// slots of the table of board values of a thread (as a power of two): the value of a board after a new tile and a move.
/// Counted on five shapes with four stages: 61% of these boards were valued among the last few thousand (two new tiles
/// in different lines commute with the moves along those lines, so the leaves of one look-ahead share their boards).
const VBITS: u32 = 12;
static SID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Shapes {
    /// `values`: the numbers of the file. `names`: the shapes whose tables the file holds per stage, in order
    /// ("lines,squares,L"): one list for every stage, or one list per stage separated by ';' (so that the last stage can
    /// hold other shapes). `stages`: the exponents of --lstages. `layout`: the text of eval/tdlines_layout.txt (for every
    /// shape "shape NAME placements N table K", then N lines of 4, 5 or 6 cells, cell = 4 * row + column, in index order:
    /// index = sum of e(c_j) << 4j). The trainer's larger shapes (tdlines --big NAME@STAGE) stand in the layout as
    /// "bigshape NAME cells K stage S placements N offset O": they are read on the boards of stage S after the listed
    /// shapes, and their table of 16^K numbers stands at the place O of the file, after the tables of all the stages.
    pub fn new(values: Vec<f32>, names: &str, stages: &[u32], layout: &str) -> Result<Shapes, String> { Shapes::new_sums(values, names, stages, &[], layout) }
    /// The same with stages cut by the tile sum after the stages by the largest tile (rails --lsums, tdlines --sums): the
    /// stage of a board = the number of exponents of `stages` that its largest tile has reached + the number of
    /// `sums` that its tile sum has reached. One block of tables per stage, in that order.
    pub fn new_sums(values: Vec<f32>, names: &str, stages: &[u32], sums: &[u64], layout: &str) -> Result<Shapes, String> {
        if sums.windows(2).any(|w| w[0] >= w[1]) || sums.iter().any(|&s| s % 2 != 0 || s < 8) { return Err("the tile sums of --lsums must rise, be even and at least 8".into()); }
        // (name, placements, for a "bigshape" its stage and the place of its table in the file)
        let mut lists: Vec<(String, Vec<Vec<usize>>, Option<(usize, usize)>)> = Vec::new(); let mut tight_line: Option<(u32, Vec<usize>, usize)> = None;
        for line in layout.lines() { let f: Vec<&str> = line.split_whitespace().collect();
            if f.is_empty() || f[0].starts_with('#') { continue; }
            if f[0] == "shape" { if f.len() < 2 { return Err("layout: a shape line without a name".into()); } lists.push((f[1].to_string(), Vec::new(), None)); continue; }
            if f[0] == "bigshape" { let num = |k: &str| f.iter().position(|x| *x == k).and_then(|i| f.get(i + 1)).and_then(|x| x.parse::<usize>().ok());
                let (Some(st), Some(off)) = (num("stage"), num("offset")) else { return Err(format!("layout: a bigshape line needs a name, stage S and offset O: {line}")); };
                if f.len() < 2 { return Err("layout: a bigshape line without a name".into()); } lists.push((f[1].to_string(), Vec::new(), Some((st, off)))); continue; }
            if f[0] == "tight" { let bad = || format!("layout: the tight rule is 'tight E S1,S2,..,Sk N': {line}"); if f.len() != 4 { return Err(bad()); }
                let e: u32 = f[1].parse().map_err(|_| bad())?; let n: usize = f[3].parse().map_err(|_| bad())?;
                let list: Vec<usize> = f[2].split(',').map(|x| x.parse::<usize>()).collect::<Result<_, _>>().map_err(|_| bad())?;
                if tight_line.is_some() || list.is_empty() { return Err(bad()); } tight_line = Some((e, list, n)); continue; }
            let c: Vec<usize> = f.iter().filter_map(|x| x.parse().ok()).collect();
            if c.len() != f.len() || c.len() < 4 || c.len() > 6 || c.iter().any(|&x| x > 15) || lists.is_empty() { return Err(format!("layout: not a placement: {line}")); }
            if lists.last().unwrap().1.first().map_or(false, |p| p.len() != c.len()) { return Err(format!("layout: the placements of {} do not have the same count of cells", lists.last().unwrap().0)); }
            lists.last_mut().unwrap().1.push(c); }
        let nbase = stages.len() + 1 + sums.len();
        // the tight rule: the twin stages are numbered after the stages by tiles and sums
        let tight = match &tight_line { None => None, Some((e, list, n)) => {
            if *n != nbase { return Err(format!("layout: the tight rule counts {n} stages, --lstages and --lsums give {nbase}")); }
            let mut map = [255u8; 64];
            for (j, &sj) in list.iter().enumerate() { if sj >= nbase || map[sj] != 255 || nbase + j >= 64 { return Err(format!("layout: the tight rule names the stage {sj} (the stages go from 0 to {}, each once, 64 with the twins at most)", nbase - 1)); } map[sj] = (nbase + j) as u8; }
            Some((*e, map, nbase)) } };
        let ns = nbase + tight_line.as_ref().map_or(0, |t| t.1.len()); let per_stage: Vec<&str> = names.split(';').collect();
        if per_stage.len() != 1 && per_stage.len() != ns { return Err(format!("{} lists of shapes for {} stages", per_stage.len(), ns)); }
        if ns > 64 { return Err(format!("{ns} stages: 64 stages at most (a stage is 6 bits of the name of a band sum)")); }
        let (mut band, mut has, mut off, mut reads) = (Vec::new(), Vec::new(), 0usize, 0usize);
        if let Some(l) = lists.iter().find(|l| l.2.map_or(false, |x| x.0 >= ns)) { return Err(format!("the larger shape {} is for stage {}, the stages go from 0 to {}", l.0, l.2.unwrap().0, ns - 1)); }
        let mut bigend = 0usize;
        let mut vb: Vec<[Vec<Grp>; 6]> = Vec::new();
        for st in 0..ns { let mut bd: [Vec<Sp>; 6] = Default::default(); let mut bc: [Vec<(usize, usize, [u8; 8])>; 6] = Default::default(); let mut todo: Vec<(String, &Vec<Vec<usize>>, usize)> = Vec::new();
            for name in per_stage[if per_stage.len() == 1 { 0 } else { st }].split(',') {
                let places = &lists.iter().find(|l| l.0 == name && l.2.is_none()).ok_or(format!("the layout has no shape {name}"))?.1;
                let o = off; off += 1usize << (4 * places.first().ok_or(format!("the shape {name} has no placement"))?.len());
                todo.push((name.to_string(), places, o)); }
            // the larger shapes of the layout ("bigshape NAME cells K stage S placements N offset O"): read on the boards of
            // stage S after the shapes of the list, their table at the place O of the file
            for l in lists.iter().filter(|l| l.2.map_or(false, |x| x.0 == st)) { let o = l.2.unwrap().1;
                bigend = bigend.max(o + (1usize << (4 * l.1.first().ok_or(format!("the shape {} has no placement", l.0))?.len()))); todo.push((l.0.clone(), &l.1, o)); }
            for (name, places, off) in todo { let n = places[0].len();
                for p in places { let rows: Vec<usize> = p.iter().map(|c| c >> 2).collect(); let cols: Vec<usize> = p.iter().map(|c| c & 3).collect();
                    let (r0, r1, c0, c1) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap(), *cols.iter().min().unwrap(), *cols.iter().max().unwrap());
                    // a pair of rows k, k + 1 holds the cell (r, c) at nibble 4 (r - k) + c; a pair of columns at nibble 4 (c - k) + r (the transposed board)
                    let (b, sh): (usize, Vec<u32>) = if r1 - r0 <= 1 { let k = r0.min(2); (k, (0..n).map(|j| (4 * (4 * (rows[j] - k) + cols[j])) as u32).collect()) }
                                  else if c1 - c0 <= 1 { let k = c0.min(2); (3 + k, (0..n).map(|j| (4 * (4 * (cols[j] - k) + rows[j])) as u32).collect()) }
                                  else { return Err(format!("a placement of {name} does not lie in two rows or two columns next to each other")); };
                    let mut sorted = sh.clone(); sorted.sort(); sorted.dedup(); if sorted.len() != n { return Err(format!("a placement of {name} names a cell twice")); }
                    let rank = |j: usize| sorted.iter().position(|&x| x == sh[j]).unwrap() as u32; let m1 = sh.iter().fold(0u64, |m, &x| m | 15u64 << x);
                    let (m2, m3, m4) = if n == 4 { ((0..4).fold(0u64, |m, j| m | 15u64 << (16 * j as u32 + 4 * rank(j))), 0, 0) } else {
                        // cells (j, j + 1): the first from the value, the second from the value if it lies higher, else from the copy shifted by 4n
                        let pair = |j: usize| { let a = rank(j); if j + 1 >= n { 15u64 << (4 * a) } else { let b = rank(j + 1); 15u64 << (4 * a) | 15u64 << (4 * b + if b < a { 4 * n as u32 } else { 0 }) } };
                        (pair(0), pair(2), pair(4)) };
                    let mut c8 = [8u8; 8]; for j in 0..n { c8[j] = (sh[j] / 4) as u8; } bc[b].push((off, n, c8));
                    bd[b].push(Sp { off, n: n as u32, m1, m2, m3, m4 }); if st == 0 { reads += 1; } } }
            // the same placements in groups for the vector index, in the order of the band
            let mut gs: [Vec<Grp>; 6] = Default::default();
            for k in 0..6 { for &(o, n, c8) in &bc[k] { let wide = (n > 4) as u32; let (cap, w) = if wide != 0 { (8, 8) } else { (16, 4) };
                if gs[k].last().map_or(true, |g| g.wide != wide || g.cnt == cap) { gs[k].push(Grp { ctl: [8; 64], off: [0; 16], wide, cnt: 0 }); }
                let g = gs[k].last_mut().unwrap(); let j = g.cnt as usize;
                for i in 0..w { g.ctl[w * j + i] = c8[i]; } g.off[if wide != 0 { 2 * j } else { j }] = o as u32; g.cnt += 1; } }
            if bc.iter().any(|b| b.len() > IXN) { return Err(format!("a band holds more than {IXN} placements")); }
            vb.push(gs);
            has.push([0, 1, 2, 3, 4, 5].map(|k| !bd[k].is_empty())); band.push(bd); }
        let off = off.max(bigend);
        if off > u32::MAX as usize { return Err(format!("{off} numbers: the reader places a number by 32 bits")); }
        if values.len() != off { return Err(format!("the file holds {} numbers, the shapes of the {} stages need {}", values.len(), ns, off)); }
        let mut stage_of = [0u8; 17]; for m in 0..17u32 { stage_of[m as usize] = stages.iter().filter(|&&e| m >= e).count() as u8; }
        // the reader's copy of every table is stored under the folded index i ^ (i >> FOLD)
        // (written straight into the reader's buffer, and the numbers of the file are dropped at once: while it loads, the
        // reader holds the table twice, not four times; a 975 MB table peaked at 4 GB before 2026-11-19)
        let w = Buf::new(&values); let mut done = std::collections::HashSet::new();
        for bd in &band { for pl in bd.iter() { for p in pl { if done.insert(p.off) { for i in 0..1usize << (4 * p.n) { unsafe { *w.p.add(p.off + (i ^ (i >> FOLD))) = values[p.off + i]; } } } } } }
        drop(values);
        let sh = Shapes { vb, w, stage_of, band, has, reads, id: SID.fetch_add(1, std::sync::atomic::Ordering::Relaxed), sums: sums.to_vec(), tight };
        // the vector index against the scalar one: the same f32 on 256 contents of every band of every stage
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        for st in 0..ns { for k in 0..6 { for i in 0..256u64 { x = x.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(1442695040888963407);
            let c = if i < 4 { [0, 0xFFFF_FFFF, 0x1234_5678, 0xFEDC_BA98][i as usize] } else if i % 2 == 0 { x >> 32 } else { (x >> 32) & 0x7777_7777 & (x >> 13) };
            if sh.band_sum(st, k, c).to_bits() != sh.band_sum_scalar(st, k, c).to_bits() { return Err(format!("the vector index of band {k} at stage {st} differs from the scalar one on the cells {c:08x}")); } } } }
        Ok(sh)
    }
    /// from the file of --ltab (f32 little endian) and the layout file
    pub fn load(file: &str, names: &str, stages: &[u32], layout_file: &str) -> Result<Shapes, String> { Shapes::load_sums(file, names, stages, &[], layout_file) }
    pub fn load_sums(file: &str, names: &str, stages: &[u32], sums: &[u64], layout_file: &str) -> Result<Shapes, String> {
        let layout = std::fs::read_to_string(layout_file).map_err(|e| format!("{layout_file}: {e}"))?;
        let values: Vec<f32> = { let raw = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?; raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };   // the bytes of the file are dropped here
        Shapes::new_sums(values, names, stages, sums, &layout)
    }
    /// the sum of the tiles of a board
    #[inline(always)] fn tile_sum(b: Board) -> u64 { let mut s = 0u64; for i in 0..16 { s += (1u64 << ((b >> (4 * i)) & 15)) & !1; } s }
    /// the stages that the tile sum t has reached
    #[inline(always)] fn sum_stages(&self, t: u64) -> usize { self.sums.iter().filter(|&&x| t >= x).count() }
    /// the stage of a board
    #[inline(always)] pub fn stage_of_board(&self, b: Board) -> usize { let s = self.stage_of[crate::board::max_exp(b) as usize] as usize + if self.sums.is_empty() { 0 } else { self.sum_stages(Self::tile_sum(b)) };
        match &self.tight { None => s, Some(_) => self.twin(s, crate::board::count_empty(b) as u32) } }
    /// the stage that a board with `empties` empty cells reads when its stage by tiles and sums is `s` (the tight rule)
    #[inline(always)] fn twin(&self, s: usize, empties: u32) -> usize { match &self.tight { Some((e, map, _)) if empties <= *e && map[s] != 255 => map[s] as usize, _ => s } }
    /// table reads per board without the band table
    pub fn reads(&self) -> usize { self.reads }
    /// table reads per board at stage st
    pub fn reads_at(&self, st: usize) -> usize { self.band[st].iter().map(|b| b.len()).sum() }
    /// the stage of a board whose largest tile is 2^m
    pub fn stage(&self, m: u32) -> usize { self.stage_of[m as usize] as usize }
    #[inline(always)] fn band_sum_scalar(&self, st: usize, k: usize, cells: u64) -> f32 { let mut t = 0f32; let wp = self.w.as_ptr();
        for p in unsafe { self.band.get_unchecked(st) }[k].iter() { let q = pext4(cells, p.m1);
            // the index has 4n bits (the masks take n nibbles), so off + index stays inside the table of the shape
            let i = if p.n == 4 { pext4(q.wrapping_mul(COPIES16), p.m2) } else { let q2 = q | q << (4 * p.n); pext4(q2, p.m2) | pext4(q2, p.m3) << 8 | pext4(q2, p.m4) << 16 };
            let i = i ^ (i >> FOLD);   // the place of the entry in this reader's copy of the table
            debug_assert!(p.off + (i as usize) < self.w.len());
            t += unsafe { *wp.add(p.off + i as usize) }; }
        t }
    #[cfg(not(all(target_feature = "avx512vbmi", target_feature = "avx512bw", target_feature = "bmi2")))]
    #[inline(always)] fn band_sum(&self, st: usize, k: usize, cells: u64) -> f32 { self.band_sum_scalar(st, k, cells) }
    /// The same sum with the indices of a group computed at once. The 8 cells are spread to 8 bytes; a byte shuffle
    /// puts the cells of each placement in the order of its index, two multiply-adds pack them (nibbles to bytes, bytes
    /// to 16 bits; for 5 and 6 cells the two halves are joined), then the fold and the start of the table. The numbers
    /// are then added one by one in the order of the band: the same f32 as the scalar loop (checked at load).
    #[cfg(all(target_feature = "avx512vbmi", target_feature = "avx512bw", target_feature = "bmi2"))]
    #[inline(always)] fn band_sum(&self, st: usize, k: usize, cells: u64) -> f32 { unsafe { use core::arch::x86_64::*;
        let b = _mm512_zextsi128_si512(_mm_cvtsi64_si128(_pdep_u64(cells, 0x0F0F_0F0F_0F0F_0F0F) as i64));
        let (k1, k2) = (_mm512_set1_epi16(0x1001), _mm512_set1_epi32(0x0100_0001));   // bytes (1, 16), words (1, 256)
        // the indices of the whole band, one after the other in the order of the band (a store writes a whole group; the
        // next group starts after the placements of the one before), then one loop of additions
        let mut ix = std::mem::MaybeUninit::<[u32; IXN + 16]>::uninit(); let mut p = ix.as_mut_ptr() as *mut u32;
        for g in self.vb.get_unchecked(st).get_unchecked(k).iter() {
            let x = _mm512_permutexvar_epi8(_mm512_load_si512(g.ctl.as_ptr() as *const _), b);
            let z = _mm512_madd_epi16(_mm512_maddubs_epi16(x, k1), k2);
            let off = _mm512_load_si512(g.off.as_ptr() as *const _);
            if g.wide == 0 {
                _mm512_storeu_si512(p as *mut _, _mm512_add_epi32(_mm512_xor_si512(z, _mm512_srli_epi32(z, FOLD)), off));
            } else {
                let z = _mm512_and_si512(_mm512_or_si512(z, _mm512_srli_epi64(z, 16)), _mm512_set1_epi64(0x00FF_FFFF));
                _mm256_storeu_si256(p as *mut _, _mm512_cvtepi64_epi32(_mm512_add_epi32(_mm512_xor_si512(z, _mm512_srli_epi32(z, FOLD)), off)));
            }
            p = p.add(g.cnt as usize); }
        let (mut t, wp, q) = (0f32, self.w.as_ptr(), ix.as_ptr() as *const u32); let n = p.offset_from(q) as usize;
        for j in 0..n { t += *wp.add(*q.add(j) as usize); }
        t } }
    #[inline(always)] fn cells(b: Board, tb: Board, k: usize) -> u64 { ((if k < 3 { b } else { tb }) >> (16 * (k % 3))) & 0xFFFF_FFFF }
    /// the value of a board as rails asks for it (its score): through the table of band sums. The same f32 as `plain`.
    pub fn full(&self, b: Board) -> f32 { self.value(b) }
    /// the value of a board, every band read from the tables (the definition; no table of band sums)
    pub fn plain(&self, b: Board) -> f32 { let st = self.stage_of_board(b); let tb = transpose(b); let mut s = 0f32;
        for k in 0..6 { if !self.has[st][k] { continue; } s += self.band_sum(st, k, Self::cells(b, tb, k)); }
        s }
    /// the same number through the table of band sums of this thread
    pub fn value(&self, b: Board) -> f32 { let st = self.stage_of_board(b); let tb = transpose(b); let mut s = 0f32;
        let tab = self.table();
        for k in 0..6 { if !self.has[st][k] { continue; } s += unsafe { self.probe(tab, st, k, Self::cells(b, tb, k)) }; }
        s }
    /// the tables of this thread (band sums, then board values), emptied when they belong to other tables
    #[inline(always)] fn table(&self) -> *mut u64 { SBC.with(|c| { let mut c = c.borrow_mut();
        if c.0 != self.id { c.0 = self.id; c.1.clear(); c.1.resize((1 << SBITS) + (2 << VBITS), 0u64); }
        c.1.as_mut_ptr() }) }
    /// the band sum of the 8 cells `cells` of band k at stage st, through the table of band sums `tab` of this thread
    #[inline(always)] unsafe fn probe(&self, tab: *mut u64, st: usize, k: usize, cells: u64) -> f32 {
        let (slot, name) = band_name(cells, k, st); let e = tab.add(slot); let x = *e;
        if (x ^ name) >> 32 != 0 { return self.fill(e, name, st, k, cells); }
        f32::from_bits(x as u32) }
    #[cold] #[inline(never)] unsafe fn fill(&self, e: *mut u64, name: u64, st: usize, k: usize, cells: u64) -> f32 { let v = self.band_sum(st, k, cells); *e = name | v.to_bits() as u64; v }
    /// `Player::leaf_b` of rails with these tables: the mean over the new tiles of the best value after my reply (a dead
    /// board counts 0), cells, tiles and directions in the order of rails.
    /// A board after a new tile and a move is the moved afterstate with one line replaced: the 1 or 2 bands along that
    /// line and the 3 bands across it are asked again, the other band sums are those of the moved afterstate. A move
    /// raises the largest tile only by merging two of them, so a board of the leaf is at the stage of the afterstate
    /// unless it holds a tile one size above the afterstate's largest and that size starts a stage: such a board (looked
    /// for only when the afterstate holds its largest tile twice) is read in full at its own stage.
    pub fn leaf(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        if self.tight.is_some() { return self.leaf_tight(t, a, skip4); }
        let m = crate::board::max_exp(a) as usize;
        // stages by the tile sum: a move keeps the tile sum and the new tile adds 2 or 4, so the boards of the leaf are at
        // the afterstate's count of sums unless a sum starts within 4 of the afterstate's: then board by board
        let ss = if self.sums.is_empty() { 0 } else { let ts = Self::tile_sum(a); let k = self.sum_stages(ts); if self.sum_stages(ts + 4) != k { return self.leaf_plain(t, a, skip4); } k };
        let st = self.stage_of[m] as usize + ss;
        let has_nib = |b: u64, v: u64| { let z = b ^ (v * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111) != 0 };
        let st_up = self.stage_of[(m + 1).min(16)] as usize + ss; let up = (m as u64 + 1).min(15);
        // can a board of this leaf be at the next stage? only if two tiles of the largest size are there to merge
        let risky = st_up != st && { let z = a ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
        if m <= 2 && st_up != st { return self.leaf_plain(t, a, skip4); }   // the new tile itself can make the largest tile: board by board
        // the table of band sums, and behind it the table of board values (the value of a board depends on the board alone)
        let tab = self.table();
        let vtab = unsafe { tab.add(1 << SBITS) } as *mut (u64, u64);   // (board, the f32 of its value); an empty entry has board 0, which is never asked (a board after a move holds a tile)
        let ta = transpose(a); let (has, has_up) = (self.has[st], self.has[st_up]);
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
                if unsafe { (*ve).0 } == x { f32::from_bits(unsafe { (*ve).1 } as u32) as f64 } else { let mut s = 0f32;
                // a board that made a tile of the next stage: all its bands at that stage
                let next = risky && has_nib(x, up); let stx = if next { st_up } else { st };
                // bands 0 to 2 lie along the rows of x, bands 3 to 5 along the rows of tx; a band along the moved line is
                // read again only when it holds line j
                macro_rules! term { ($k:literal, $b:expr, $sh:literal, $along:expr) => { if (if next { has_up[$k] } else { has[$k] }) {
                    s += if next || !$along || $k % 3 == j || $k % 3 + 1 == j { unsafe { self.probe(tab, stx, $k, ($b >> $sh) & 0xFFFF_FFFF) } } else { $base[$k] }; } } }
                term!(0, x, 0, $rows); term!(1, x, 16, $rows); term!(2, x, 32, $rows);
                term!(3, tx, 0, !$rows); term!(4, tx, 16, !$rows); term!(5, tx, 32, !$rows);
                unsafe { *ve = (x, s.to_bits() as u64); }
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
    /// the leaf under the tight rule: the stage of a board after a new tile and a move depends on its own count of empty
    /// cells, so every board takes its stage by itself; the band sums of the moved afterstate are read at the stage that
    /// most boards of that direction will have (one empty cell fewer than the moved afterstate) and are used only by the
    /// boards of that stage
    #[inline(never)] fn leaf_tight(&self, t: &Tables, a: Board, skip4: bool) -> f64 {
        let m = crate::board::max_exp(a) as usize;
        // stages by the tile sum: a move keeps the tile sum and the new tile adds 2 or 4, so the boards of the leaf are at
        // the afterstate's count of sums unless a sum starts within 4 of the afterstate's: then board by board
        let ss = if self.sums.is_empty() { 0 } else { let ts = Self::tile_sum(a); let k = self.sum_stages(ts); if self.sum_stages(ts + 4) != k { return self.leaf_plain(t, a, skip4); } k };
        let st = self.stage_of[m] as usize + ss;
        let has_nib = |b: u64, v: u64| { let z = b ^ (v * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111) != 0 };
        let st_up = self.stage_of[(m + 1).min(16)] as usize + ss; let up = (m as u64 + 1).min(15);
        // can a board of this leaf be at the next stage? only if two tiles of the largest size are there to merge
        let risky = st_up != st && { let z = a ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
        if m <= 2 && st_up != st { return self.leaf_plain(t, a, skip4); }   // the new tile itself can make the largest tile: board by board
        // the table of band sums, and behind it the table of board values (the value of a board depends on the board alone)
        let tab = self.table();
        let vtab = unsafe { tab.add(1 << SBITS) } as *mut (u64, u64);   // (board, the f32 of its value); an empty entry has board 0, which is never asked (a board after a move holds a tile)
        let ta = transpose(a);
        const M: u64 = 0x000F_000F_000F_000F;
        // per direction: the moved afterstate in its own orientation and transposed, which lines move, its 3 band sums along the lines
        macro_rules! dir { ($s:expr, $tab:expr, $rows:expr) => { { let s: u64 = $s; let pk: &[u32; 65536] = $tab; let r = rows(s);
            let e = [pk[r[0]] & 0xFFFF, pk[r[1]] & 0xFFFF, pk[r[2]] & 0xFFFF, pk[r[3]] & 0xFFFF];
            let full = e[0] as u64 | (e[1] as u64) << 16 | (e[2] as u64) << 32 | (e[3] as u64) << 48;
            let f = s ^ full; let tf = transpose(f); let (b, tb): (u64, u64) = if $rows { (f, tf) } else { (tf, f) };
            let mv = (e[0] != 0) as u32 | ((e[1] != 0) as u32) << 1 | ((e[2] != 0) as u32) << 2 | ((e[3] != 0) as u32) << 3;
            // only the bands along the moved lines are ever taken from the moved afterstate (the bands across are always read again)
            let sb = self.twin(st, (crate::board::count_empty(f) as u32).saturating_sub(1)); let hb = self.has[sb];
            let mut base = [0f32; 6]; let k0 = if $rows { 0 } else { 3 }; for k in k0..k0 + 3 { if hb[k] { base[k] = unsafe { self.probe(tab, sb, k, Self::cells(b, tb, k)) }; } }
            (f, tf, mv, base, sb) } } }
        let (f0, tf0, ot0, s0, b0) = dir!(a, &t.pk_left, true); let (f1, tf1, ot1, s1, b1) = dir!(a, &t.pk_right, true);
        let (f2, tf2, ot2, s2, b2) = dir!(ta, &t.pk_left, false); let (f3, tf3, ot3, s3, b3) = dir!(ta, &t.pk_right, false);
        // the value of the board after one move, or f64::MIN when no line moves. `line`: the line with the new tile (row j
        // when $rows, column j else). Bands 0 to 2 are pairs of rows, 3 to 5 pairs of columns.
        macro_rules! mv { ($pk:expr, $line:expr, $j:expr, $f:expr, $tf:expr, $ot:expr, $base:expr, $sb:expr, $rows:expr) => { {
            let line: usize = $line & 0xFFFF; let j: usize = $j; let delta = ($pk[line] & 0xFFFF) as usize; let moved = line ^ delta;
            if delta as u32 | ($ot & !(1u32 << j)) == 0 { f64::MIN } else {
                let cross = ($tf & !(M << (4 * j))) | spread(moved) << (4 * j); let own = ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j);
                let (x, tx): (u64, u64) = if $rows { (own, cross) } else { (cross, own) };
                let ve = unsafe { vtab.add((x.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - VBITS)) as usize) };
                if unsafe { (*ve).0 } == x { f32::from_bits(unsafe { (*ve).1 } as u32) as f64 } else { let mut s = 0f32;
                // a board that made a tile of the next stage: all its bands at that stage
                let next = risky && has_nib(x, up); let stx = self.twin(if next { st_up } else { st }, crate::board::count_empty(x) as u32); let hx = self.has[stx];
                // bands 0 to 2 lie along the rows of x, bands 3 to 5 along the rows of tx; a band along the moved line is
                // read again only when it holds line j
                macro_rules! term { ($k:literal, $b:expr, $sh:literal, $along:expr) => { if hx[$k] {
                    s += if stx != $sb || !$along || $k % 3 == j || $k % 3 + 1 == j { unsafe { self.probe(tab, stx, $k, ($b >> $sh) & 0xFFFF_FFFF) } } else { $base[$k] }; } } }
                term!(0, x, 0, $rows); term!(1, x, 16, $rows); term!(2, x, 32, $rows);
                term!(3, tx, 0, !$rows); term!(4, tx, 16, !$rows); term!(5, tx, 32, !$rows);
                unsafe { *ve = (x, s.to_bits() as u64); }
                s as f64 } } } } }
        let nt = if skip4 { 1 } else { 2 }; let wt: [f64; 2] = if skip4 { [1.0, 0.0] } else { [0.9, 0.1] };
        let (mut sum, mut tot) = (0f64, 0f64);
        let mut em = { let mut y = a; y |= (y >> 2) & 0x3333_3333_3333_3333; y |= y >> 1; !y & 0x1111_1111_1111_1111 };
        while em != 0 { let i = (em.trailing_zeros() / 4) as usize; em &= em - 1; let (r, c) = (i >> 2, i & 3);
            let (rowa, cola) = (((a >> (16 * r)) & 0xFFFF) as usize, ((ta >> (16 * c)) & 0xFFFF) as usize);
            for te in 0..nt { let w = wt[te]; tot += w;
                let (hl, vl) = (rowa | (te + 1) << (4 * c), cola | (te + 1) << (4 * r));
                let mut best = f64::max(f64::MIN, mv!(t.pk_left, hl, r, f0, tf0, ot0, s0, b0, true));
                best = f64::max(best, mv!(t.pk_right, hl, r, f1, tf1, ot1, s1, b1, true));
                best = f64::max(best, mv!(t.pk_left, vl, c, f2, tf2, ot2, s2, b2, false));
                best = f64::max(best, mv!(t.pk_right, vl, c, f3, tf3, ot3, s3, b3, false));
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

// ---------------------------------------------------------------------------------------------------------------------
// The look-ahead cut by path probability (rails --pcut P, versions 30 and 31, every reader; 2026-11-18, cycle 12).
// A node is an afterstate with the number n of new tiles still to look ahead and the probability p of the path that
// led to it: 1 for the afterstates of the board to move, and p * w / (empty cells) for a board after a new tile of
// weight w (0.9 for the 2, 0.1 for the 4; 1 for the 2 where --no4 drops the 4). Its value V(a, n, p):
//     p < P               the score of a (the path has become improbable: no deeper)
//     n <= 1              the leaf of rails (one new tile, the best score after my reply), as without --pcut
//     else                the mean over the new tiles of the best V(board after my reply, n - 1, p * w / empty cells)
//                         (when every such board is cut, this is the leaf of rails again, and it is taken from there)
// Same loops, same order of the sums as the exact look-ahead of rails: with P = 0 the two give the same f64.
//
// Why the result does not depend on the order of evaluation or on the threads. V is a function of (a, n, p), and the
// table of this module keeps a value under what it depends on, never under the board alone:
//     n = 2: the children are leaves or scores, so p matters only through "is the child after a 2 cut" and "is the
//            child after a 4 cut": the key is (a, 2, those two bits);
//     n >= 3: the cuts further down depend on p itself: the key is (a, n, the bits of p).
// The leaf and the score depend on the board alone and keep their own exact caches in rails. A value found is
// therefore the value that would be computed, whatever was computed before (the same rule as Search::pkey for the
// pruned network search). The price: a board reached by two paths of different probability is computed twice.

#[derive(Clone, Copy)]
#[repr(C, align(32))]
struct PE { b: u64, pk: u64, n: u64, v: f64 }
const PBITS: u32 = 14;
thread_local! { static PM: std::cell::RefCell<(u64, u64, Vec<PE>)> = const { std::cell::RefCell::new((0, 0, Vec::new())) };
                static PCN: std::cell::Cell<[u64; 5]> = const { std::cell::Cell::new([0; 5]) }; }
static PTOT: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];
#[inline(always)] fn pcn(i: usize) { PCN.with(|c| { let mut a = c.get(); a[i] += 1; c.set(a); }); }
/// one move is being chosen (the count per move of the report)
pub fn pcut_move() { pcn(0); }
fn pcut_flush() { PCN.with(|c| { let a = c.get(); for k in 0..5 { PTOT[k].fetch_add(a[k], std::sync::atomic::Ordering::Relaxed); } c.set([0; 5]); }); }
/// counts of the --pcut look-ahead over the run: moves, nodes expanded, nodes answered by the table, leaves asked,
/// nodes cut (valued by their score)
pub fn pcut_counts() -> [u64; 5] { rayon::broadcast(|_| pcut_flush()); pcut_flush(); [0, 1, 2, 3, 4].map(|k| PTOT[k].load(std::sync::atomic::Ordering::Relaxed)) }
// A schedule of the look-ahead by the place of the board in its band of tile sum (rails --carries S1,S2,.. [--near F]
// [--nearlo F] [--nearhi F] --midahead K --midpcut P [--hiahead K --hipcut P]; runs/speed_apply_sched.py; 2026-11-19). The carries are tile sums in rising order and a band
// is the stretch between two of them that follow each other. A board in the first share --nearlo or in the last share
// --nearhi of its band (--near F sets both; default 0.25) keeps the depth and the cutoff of the command line; a board
// in the middle of a band takes K and P. With --hiahead K --hipcut P the last share of a band (the boards just before
// a carry) takes that third setting, and only the first share and the boards outside the bands keep the command line's.
// --hitight E: --pcuttight E in that last share only. Under the first carry and
// from the last one on nothing changes.
/// --pcuttight E of the program, as E + 1 (0 = off), and its copy in the thread that looks ahead (set at every call)
static TIGHT_ALL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
thread_local! { static TIGHT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
/// --tightahead N [--tightat E]: N more tiles ahead when the board to move has at most E empty cells (E + 1 here; 0 = off)
static TIGHTMORE: [std::sync::atomic::AtomicU32; 2] = [const { std::sync::atomic::AtomicU32::new(0) }; 2];
pub struct Sched { carries: Vec<u64>, lo: f64, hi: f64, tiles: usize, pcut: f64, top: Option<(usize, f64)>,
    /// --hitight E: --pcuttight E in the last share of a band only (E + 1; 0 = not given)
    toptight: u32 }
static SCHED: std::sync::OnceLock<Option<Sched>> = std::sync::OnceLock::new();
static SCHN: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
/// reads the schedule from the command line of the program (once, before the games)
pub fn sched_init_args() { let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1).cloned());
    let s = opt("--carries").map(|c| { let carries: Vec<u64> = c.split(',').map(|x| x.parse().expect("--carries: tile sums")).collect();
        assert!(carries.len() >= 2 && carries.windows(2).all(|w| w[0] < w[1]), "--carries: at least two tile sums, rising");
        let near: f64 = opt("--near").map_or(0.25, |x| x.parse().expect("--near F"));
        let (lo, hi): (f64, f64) = (opt("--nearlo").map_or(near, |x| x.parse().expect("--nearlo F")), opt("--nearhi").map_or(near, |x| x.parse().expect("--nearhi F")));
        assert!(lo >= 0.0 && hi >= 0.0 && lo + hi <= 1.0, "--near, --nearlo, --nearhi: shares of the band, together 1 at most");
        let tiles: usize = opt("--midahead").expect("--carries needs --midahead K").parse().expect("--midahead K");
        let pcut: f64 = opt("--midpcut").expect("--carries needs --midpcut P").parse().expect("--midpcut P"); assert!(pcut > 0.0 && tiles >= 1, "--midahead at least 1, --midpcut above 0");
        let top = opt("--hiahead").map(|k| { let k: usize = k.parse().expect("--hiahead K"); let p: f64 = opt("--hipcut").expect("--hiahead needs --hipcut P").parse().expect("--hipcut P"); assert!(p > 0.0 && k >= 1, "--hiahead at least 1, --hipcut above 0"); (k, p) });
        let toptight: u32 = opt("--hitight").map_or(0, |x| x.parse::<u32>().expect("--hitight E") + 1);
        Sched { carries, lo, hi, tiles, pcut, top, toptight } });
    let _ = SCHED.set(s);
    // --pcuttight E: in the look-ahead cut by probability, a board with at most E empty cells is never cut by its
    // probability (only the depth ends its line): the rare runs of tiles that close a packed board are then seen.
    if let Some(e) = opt("--pcuttight") { let e: u32 = e.parse().expect("--pcuttight E"); TIGHT_ALL.store(e + 1, std::sync::atomic::Ordering::Relaxed); }
    if let Some(n) = opt("--tightahead") { let n: u32 = n.parse().expect("--tightahead N"); let e: u32 = opt("--tightat").map_or(1, |x| x.parse().expect("--tightat E"));
        TIGHTMORE[0].store(n, std::sync::atomic::Ordering::Relaxed); TIGHTMORE[1].store(e + 1, std::sync::atomic::Ordering::Relaxed); } }
/// the depth and the cutoff for the board to move `b`: those given (the command line's) near a carry and outside the
/// bands, the middle setting elsewhere
#[inline] pub fn sched_pick(b: Board, tiles: usize, pcut: f64) -> (usize, f64) {
    let (k, p) = sched_zone(b, tiles, pcut);
    let te = TIGHTMORE[1].load(std::sync::atomic::Ordering::Relaxed);
    if te > 0 && (crate::board::count_empty(b) as u32) < te { (k + TIGHTMORE[0].load(std::sync::atomic::Ordering::Relaxed) as usize, p) } else { (k, p) } }
/// the --pcuttight of a look-ahead that starts at the board after a move `a` (E + 1; 0 = off): with --hitight E the last
/// share of a band before a carry has its own (a move keeps the tile sum, so `a` lies where the board to move lies);
/// elsewhere the program's --pcuttight. It holds for every look-ahead cut by probability of the program.
#[inline] fn sched_tight(a: Board) -> u32 {
    if let Some(Some(s)) = SCHED.get() { if s.toptight > 0 {
        let mut t = 0u64; for i in 0..16 { t += (1u64 << ((a >> (4 * i)) & 15)) & !1; }
        let i = s.carries.partition_point(|&c| c <= t);
        if i > 0 && i < s.carries.len() { let (lo, hi) = (s.carries[i - 1], s.carries[i]); if (t - lo) as f64 / (hi - lo) as f64 >= 1.0 - s.hi { return s.toptight; } } } }
    TIGHT_ALL.load(std::sync::atomic::Ordering::Relaxed) }
#[inline] fn sched_zone(b: Board, tiles: usize, pcut: f64) -> (usize, f64) {
    let Some(Some(s)) = SCHED.get() else { return (tiles, pcut); };
    let mut t = 0u64; for i in 0..16 { t += (1u64 << ((b >> (4 * i)) & 15)) & !1; }
    let i = s.carries.partition_point(|&c| c <= t);
    // 0 = the command line's setting, 1 = the middle of a band, 2 = the last share of a band when it has its own setting
    let zone = if i == 0 || i == s.carries.len() { 0 } else { let (lo, hi) = (s.carries[i - 1], s.carries[i]); let x = (t - lo) as f64 / (hi - lo) as f64;
        if x >= s.lo && x < 1.0 - s.hi { 1 } else if x >= 1.0 - s.hi && s.top.is_some() { 2 } else { 0 } };
    SCHN[zone].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    match zone { 1 => (s.tiles, s.pcut), 2 => s.top.unwrap(), _ => (tiles, pcut) } }
/// prints the counts to stderr when it is dropped at the end of a run with --pcut
pub struct PcutReport;
impl Drop for PcutReport { fn drop(&mut self) { if let Some(Some(s)) = SCHED.get() { let n: Vec<u64> = SCHN.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect();
    eprintln!("sched | {} moves in the middle of a band ({} tiles ahead, cut at {}), {} near a carry or outside the bands{}", n[1], s.tiles, s.pcut, n[0],
        s.top.map_or(String::new(), |(k, p)| format!(", {} in the last share before a carry ({} tiles ahead, cut at {})", n[2], k, p))); }
    let c = pcut_counts(); if c[1] + c[3] + c[4] > 0 { let m = c[0].max(1) as f64;
    eprintln!("pcut | per move: {:.1} nodes expanded, {:.1} answered by the table, {:.1} leaves asked, {:.1} nodes cut at their score | {} moves", c[1] as f64 / m, c[2] as f64 / m, c[3] as f64 / m, c[4] as f64 / m, c[0]); } } }

/// V(a, n, p) above. `score` and `leaf` are those of the player (functions of the board alone, with their own caches);
/// `tag` names the player and `cut` = P: another tag or another P empties the table of this thread.
/// tiles_ahead, no4, deep_empties: as in rails (the 4 is dropped from the no4-th tile on; an afterstate with more empty
/// cells than deep_empties is a leaf).
pub fn ahead_pcut<S: Fn(Board) -> f64, L: Fn(Board, bool) -> f64>(t: &Tables, score: &S, leaf: &L, cut: f64, tiles_ahead: usize, no4: usize, deep_empties: u64, tag: u64, a: Board, n: usize, p: f64) -> f64 {
    let tab = PM.with(|c| { let mut c = c.borrow_mut();
        if c.0 != tag || c.1 != cut.to_bits() || c.2.is_empty() { c.0 = tag; c.1 = cut.to_bits(); c.2.clear(); c.2.resize(1 << PBITS, PE { b: 0, pk: 0, n: 0, v: 0.0 }); }
        c.2.as_mut_ptr() });
    static NOTABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();   // G2048_PCUT_NOTABLE=1, for the check: the same bytes without the table
    let tab = if *NOTABLE.get_or_init(|| std::env::var_os("G2048_PCUT_NOTABLE").is_some()) { std::ptr::null_mut() } else { tab };
    TIGHT.with(|c| c.set(sched_tight(a)));
    pcut_rec(t, score, leaf, cut, tiles_ahead, no4, deep_empties, tab, a, n, p)
}
fn pcut_rec<S: Fn(Board) -> f64, L: Fn(Board, bool) -> f64>(t: &Tables, score: &S, leaf: &L, cut: f64, tiles_ahead: usize, no4: usize, deep_empties: u64, tab: *mut PE, a: Board, n: usize, p: f64) -> f64 {
    // --pcuttight E (tight = E + 1; 0 = off): a board with at most E empty cells is never cut by its probability
    let ne = crate::board::count_empty(a); let tight = TIGHT.with(|c| c.get());
    if p < cut && ne as u32 >= tight { pcn(4); return score(a); }
    let skip4 = tiles_ahead + 1 - n.min(tiles_ahead) >= no4;
    if n <= 1 || ne as u64 > deep_empties { pcn(3); return leaf(a, skip4); }
    let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] };
    let q = [p * tiles[0].1 / ne as f64, if skip4 { 0.0 } else { p * 0.1 / ne as f64 }];   // the path probability of the boards after a 2, after a 4
    // every board after a new tile is cut: the node is the mean over the new tiles of the best score after my reply, which
    // is the leaf of rails (the same sums in the same order), with its shared reads and its own cache
    // (with --pcuttight a board after a new tile and a move may be tight and then is not cut: it has at least ne - 1 empty
    // cells, so the short cut holds only from E + 2 empty cells on)
    if q[0] < cut && (skip4 || q[1] < cut) && ne as u32 > tight { pcn(3); return leaf(a, skip4); }
    // what the value depends on besides the board and n
    let pk: u64 = if n == 2 { (q[0] < cut) as u64 | ((!skip4 && q[1] < cut) as u64) << 1 } else { p.to_bits() };
    let e = if tab.is_null() { tab } else { unsafe { tab.add(((a ^ pk.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ (n as u64) << 57).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - PBITS)) as usize) } };
    if !e.is_null() { let x = unsafe { *e }; if x.b == a && x.pk == pk && x.n == n as u64 { pcn(2); return x.v; } }
    pcn(1);
    let sp = t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);
    for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
        for (te, &(tile, w)) in tiles.iter().enumerate() { let b2 = a | tile << (4 * i); tot += w;
            let (x, _) = t.mv4(&sp, i, tile); let (mut best, mut any) = (f64::MIN, false);
            for d in 0..4 { if x[d] != b2 { best = f64::max(best, pcut_rec(t, score, leaf, cut, tiles_ahead, no4, deep_empties, tab, x[d], n - 1, q[te])); any = true; } }
            if any { sum += w * best; } } }
    let v = if tot > 0.0 { sum / tot } else { score(a) };
    if !e.is_null() { unsafe { *e = PE { b: a, pk, n: n as u64, v }; } }
    v
}
