//! fasttd: learning games played several new tiles ahead for src/bin/tdlines.rs (speed agent, 2026-11-18, SPEED.md
//! "Ready to merge" item 14). The trainer keeps its tables and its learning rule; only the choice of the move of a
//! learning game comes from here (`View::choose`, applied by runs/speed_apply_tdtiles.py as `--tiles N`).
//!
//! The rule is the one of the trainer's --ahead2, carried N tiles deep. With S_0 not used and, for a board z reached by a
//! move of reward r2: Q_0(z) = r2 + v(z) (with --obj reach: stage + v, no reward), Q_k(z) = r2 + S_k(z) (reach: S_k(z)),
//! S_k(x) = the mean over the empty cells of x (tile 2 only) of max(0, the best Q_{k-1} over the moves of x + tile),
//! and 0 for a board without an empty cell, exactly as --ahead2 computes it (f32, same order of the sums).
//! The move played is the one with the largest reward + S_N(x). N = 1 plays the same games as --ahead2.
//!
//! Cost: a table of the values S_k of one move (the weights change between two moves, so it is emptied at every move),
//! and for the last level the reads shared between the boards of one afterstate.
use crate::board::*;

/// what the look-ahead reads of the trainer's network. The weights are shared between the threads and change while
/// they are read (as in the trainer itself).
pub struct View<'a> { pub w: *const f32, pub lcan: &'a [u32], pub scan: &'a [u32], pub squares: bool, pub stages: &'a [u32], pub per: usize, pub reach: bool }
unsafe impl<'a> Send for View<'a> {}
unsafe impl<'a> Sync for View<'a> {}

/// the values S_k(board) of the move being chosen: direct mapped, one stamp per move
pub struct Memo { e: Vec<(u64, u32, f32)>, stamp: u32, pub asked: u64, pub hits: u64 }
const MB: u32 = 14;
impl Memo {
    pub fn new() -> Memo { Memo { e: vec![(0, 0, 0.0); 1 << MB], stamp: 1, asked: 0, hits: 0 } }
    #[inline(always)] fn slot(x: u64, k: usize) -> usize { ((x ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xD6E8_FEB8_6659_FD93) >> (64 - MB)) as usize }
    /// a new move: nothing kept (the stamp of an entry holds the move and the level k in its low 3 bits)
    #[inline(always)] fn next(&mut self) { self.stamp = self.stamp.wrapping_add(8); if self.stamp < 8 { self.e.iter_mut().for_each(|x| *x = (0, 0, 0.0)); self.stamp = 8; } }
}

impl<'a> View<'a> {
    #[inline(always)] fn at(&self, i: usize) -> f32 { unsafe { *self.w.add(i) } }
    #[inline(always)] fn stage(&self, b: Board) -> usize { if self.stages.is_empty() { 0 } else { let m = max_exp(b); self.stages.iter().filter(|&&s| m >= s).count() } }
    /// the value of a board: the same reads in the same order as `Net::v` of the trainer
    #[inline(always)] pub fn v(&self, b: Board) -> f32 { let base = self.stage(b) * self.per; let tb = transpose(b); let mut s = 0f32;
        for r in 0..4 { s += self.at(base + self.lcan[((b >> (16 * r)) & 0xFFFF) as usize] as usize); }
        for r in 0..4 { s += self.at(base + self.lcan[((tb >> (16 * r)) & 0xFFFF) as usize] as usize); }
        if self.squares { for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((b >> sh) & 0xFF) | (((b >> (sh + 16)) & 0xFF) << 8); s += self.at(base + 65536 + self.scan[i as usize] as usize); } } }
        s }
    #[inline(always)] fn w_of(&self, b: Board) -> f32 { if self.reach { self.stage(b) as f32 + self.v(b) } else { self.v(b) } }
    /// S_k(x), k >= 1
    fn s(&self, t: &Tables, x: Board, k: usize, memo: &mut Memo) -> f32 {
        let (h, st) = (Memo::slot(x, k), memo.stamp | k as u32);
        if k >= 2 { memo.asked += 1; let e = memo.e[h]; if e.0 == x && e.1 == st { memo.hits += 1; return e.2; } }
        if k == 1 && self.lcan.len() == 65536 && self.scan.len() == 65536 { if let Some(v) = self.s1(t, x) { return v; } }
        let (mut sum, mut ne) = (0f32, 0u32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } ne += 1; let y = x | 1u64 << (4 * i); let mut m = 0f32;   // a dead board: nothing more to come
            for d2 in 0..4 { let (z, r2) = t.mv(y, d2); if z != y {
                let q = if k == 1 { if self.reach { self.w_of(z) } else { r2 as f32 + self.v(z) } } else { (if self.reach { 0.0 } else { r2 as f32 }) + self.s(t, z, k - 1, memo) };
                if q > m { m = q; } } }
            sum += m; }
        let v = sum / ne.max(1) as f32;
        if k >= 2 { memo.e[h] = (x, st, v); }
        v }
    /// S_1(x) with the reads shared between the boards of the afterstate x (as src/fastline.rs does for rails): a new tile
    /// changes one row and one column, so a moved board is the moved afterstate with one line replaced. The same f32 as
    /// the plain loop: the same 8 lines and 9 squares are added in the same order for every board. None when a move could
    /// change the stage (x holds its largest tile twice and the next size starts a stage): the plain loop does those.
    fn s1(&self, t: &Tables, x: Board) -> Option<f32> {
        let st = if self.stages.is_empty() { 0 } else { let m = max_exp(x); let st = self.stages.iter().filter(|&&s| m >= s).count();
            if self.stages.iter().filter(|&&s| m + 1 >= s).count() != st {
                let twice = { let z = x ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
                if twice || m <= 1 { return None; } }
            st };
        let base = st * self.per; let lc: &[u32; 65536] = self.lcan.try_into().unwrap(); let sc: &[u32; 65536] = self.scan.try_into().unwrap();
        let rows = |b: u64| [(b & 0xFFFF) as usize, ((b >> 16) & 0xFFFF) as usize, ((b >> 32) & 0xFFFF) as usize, (b >> 48) as usize];
        let line = |i: usize| self.at(base + lc[i & 0xFFFF] as usize);
        const M: u64 = 0x000F_000F_000F_000F;
        let tx = transpose(x);
        // per direction: values of the moved lines, transpose of the moved afterstate, which lines move, the moved afterstate, half scores
        macro_rules! dir { ($s:expr, $tab:expr) => { { let sb: u64 = $s; let tab: &[u32; 65536] = $tab; let r = rows(sb);
            let e = [tab[r[0]], tab[r[1]], tab[r[2]], tab[r[3]]];
            let full = (e[0] & 0xFFFF) as u64 | ((e[1] & 0xFFFF) as u64) << 16 | ((e[2] & 0xFFFF) as u64) << 32 | ((e[3] & 0xFFFF) as u64) << 48;
            let f = sb ^ full; let fr = rows(f);
            let mv = (e[0] & 0xFFFF != 0) as u32 | ((e[1] & 0xFFFF != 0) as u32) << 1 | ((e[2] & 0xFFFF != 0) as u32) << 2 | ((e[3] & 0xFFFF != 0) as u32) << 3;
            ([line(fr[0]), line(fr[1]), line(fr[2]), line(fr[3])], transpose(f), mv, f, [e[0] >> 16, e[1] >> 16, e[2] >> 16, e[3] >> 16]) } } }
        let (o0, tf0, ot0, f0, h0) = dir!(x, &t.pk_left); let (o1, tf1, ot1, f1, h1) = dir!(x, &t.pk_right);
        let (o2, tf2, ot2, f2, h2) = dir!(tx, &t.pk_left); let (o3, tf3, ot3, f3, h3) = dir!(tx, &t.pk_right);
        // q of the board after one move (None: the move changes nothing)
        macro_rules! mv { ($tab:expr, $ln:expr, $j:expr, $o:expr, $tf:expr, $ot:expr, $f:expr, $h:expr, $rows:expr) => { {
            let ln: usize = $ln; let j: usize = $j; let e = $tab[ln & 0xFFFF]; let delta = (e & 0xFFFF) as usize; let moved = (ln ^ delta) & 0xFFFF;
            if delta as u32 | ($ot & !(1u32 << j)) == 0 { None } else {
                let cross = ($tf & !(M << (4 * j))) | unpack_col(moved as u16) << (4 * j); let cr = rows(cross);
                let z: u64 = if $rows { ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j) } else { cross };
                let mut o: [f32; 4] = $o; o[j] = line(moved); let mut s = 0f32;
                if $rows { s += o[0]; s += o[1]; s += o[2]; s += o[3]; s += line(cr[0]); s += line(cr[1]); s += line(cr[2]); s += line(cr[3]); }
                else { s += line(cr[0]); s += line(cr[1]); s += line(cr[2]); s += line(cr[3]); s += o[0]; s += o[1]; s += o[2]; s += o[3]; }
                if self.squares { for r in 0..3 { for c in 0..3 { let sh = 4 * (4 * r + c); let i = ((z >> sh) & 0xFF) | (((z >> (sh + 16)) & 0xFF) << 8); s += self.at(base + 65536 + sc[i as usize & 0xFFFF] as usize); } } }
                let r2 = 2 * ($h[0] + $h[1] + $h[2] + $h[3] - $h[j] + (e >> 16));
                Some(if self.reach { st as f32 + s } else { r2 as f32 + s }) } } } }
        let (mut sum, mut ne) = (0f32, 0u32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } ne += 1; let (r, c) = (i >> 2, i & 3);
            let (hl, vl) = ((((x >> (16 * r)) & 0xFFFF) | 1 << (4 * c)) as usize, (((tx >> (16 * c)) & 0xFFFF) | 1 << (4 * r)) as usize);
            let mut m = 0f32;
            if let Some(q) = mv!(t.pk_left, hl, r, o0, tf0, ot0, f0, h0, true) { if q > m { m = q; } }
            if let Some(q) = mv!(t.pk_right, hl, r, o1, tf1, ot1, f1, h1, true) { if q > m { m = q; } }
            if let Some(q) = mv!(t.pk_left, vl, c, o2, tf2, ot2, f2, h2, false) { if q > m { m = q; } }
            if let Some(q) = mv!(t.pk_right, vl, c, o3, tf3, ot3, f3, h3, false) { if q > m { m = q; } }
            sum += m; }
        Some(sum / ne.max(1) as f32)
    }
    /// the move to play from `b`, N tiles ahead (N >= 1): (board after it, reward, reward + value of that board), as
    /// `Net::choose` of the trainer returns it
    pub fn choose(&self, t: &Tables, b: Board, n: usize, memo: &mut Memo) -> Option<(Board, u32, f32)> {
        assert!(n >= 1 && n < 8); memo.next(); let mut best: Option<(Board, u32, f32, f32)> = None;
        for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let r = if self.reach { 0 } else { r }; let v1 = r as f32 + self.w_of(x);
            let key = r as f32 + self.s(t, x, n, memo);
            if best.map_or(true, |e| key > e.3) { best = Some((x, r, v1, key)); } }
        best.map(|e| (e.0, e.1, e.2)) }
}

// ---------------------------------------------------------------------------------------------------------------------
// The value of a board for any set of shapes, read band by band (2026-11-18, cycle 9; SPEED.md "Design for more shapes").
// Every placement of the trainer's shapes (lines, squares, L, T, S) lies in two rows next to each other or in two
// columns next to each other. The board is cut into 6 bands (3 pairs of rows, 3 pairs of columns), every placement is
// given to one band, and a table per thread keeps, for the 8 cells of a band, the values of its placements. The values
// are then put at their places in the trainer's order and added in that order: the same f32 as `Net::v`, bit for bit.
// A kept band sum is the value at its first read: with tables that change (learning games) `new_move` must be called
// after every learning step, and the sums are then kept for one move only.

/// one placement inside its band: where its table entry is found, and its place in the order of the sum
/// (`m1`, `m2`: the index of the four cells is pext(pext(cells, m1) * COPIES, m2); `cp`: the table of shared entries of
/// the shape, or null when every entry is its own, as for the shape L)
struct Place { off: usize, can: usize, sh: [u8; 4], pos: u16, cp: *const u32, m1: u64, m2: u64 }
/// the shapes of a network as the band reader needs them. `w` = the weights, `per` = numbers per stage.
/// The weights of every stage and shape by the plain index of the four cells (65,536 per shape), every image of a shared
/// entry holding the entry's value: a band sum of `play` then reads one number per placement and not the table of shared
/// entries first. It is exact as long as `learned(p)` is called after every learning step on the board p.
/// `start`, `img`: per shape, the plain indices that share the entry c are img[start[c]..start[c + 1]].
struct Mirror { m: Vec<std::sync::atomic::AtomicU32>, start: Vec<Vec<u32>>, img: Vec<Vec<u16>> }
/// a placement of a larger shape (5 or 6 cells) inside its band: the place of its table in the weights (one table, not one
/// per stage), its table of shared entries, and the masks of its index: `m1` takes its nibbles in rising order of their
/// place in the band; `m2`, `m3`, `m4` take the cells (0, 1), (2, 3), (4, 5) from that value and a copy shifted by 4n bits
struct BigP { off: usize, cp: *const u32, n: u32, m1: u64, m2: u64, m3: u64, m4: u64 }
pub struct Bands { w: *const f32, per: usize, stages: Vec<u32>, n: usize, cans: Vec<Vec<u32>>, band: [Vec<Place>; 6], id: u64,
    /// a band sum read up to `keep` moves ago is still used (0: only the sums of this move, the exact look-ahead)
    pub keep: u32,
    /// the larger shapes (tdlines --big): per stage and band their placements, read after the 4-cell shapes; `bigraw`:
    /// (stage, place of the table in the weights, its table of shared entries, the placements cell by cell), for the plain reading
    bigb: Vec<[Vec<BigP>; 6]>, bigcans: Vec<Vec<u32>>, bigraw: Vec<(usize, usize, usize, Vec<Vec<usize>>)>,
    /// the tile sums that start a stage after the stages by the largest tile (tdlines --sums; `set_sums`)
    tsums: Vec<u64>,
    /// the cut of `play` by the probability of the path (0: no cut), see `look`
    pub pcut: f32, pcheck: bool,
    /// G2048_CUTAUDIT=1 (with pcut > 0): every move of `play` is made again without the cut, and counted
    caudit: bool,
    /// the copy of the weights by plain index for `play` (see `Mirror`), made at the first move; `offs`: the shapes' places in the weights
    mir: std::sync::OnceLock<Mirror>, offs: Vec<usize>, nomirror: bool, mcheck: bool,
    /// per band and placement: (m1, m2, shape << 16): the plain index of the four cells is pext(pext(cells, m1) * COPIES, m2)
    fm: [Vec<(u64, u64, usize)>; 6],
    /// true: `play` reads the copy of the weights by plain index. Set it only if `learned(p)` follows every learning step.
    pub mirror: bool,
    /// G2048_PLAYAUDIT=K (with keep 0): every move of `play` is also made as if the sums were kept K moves, and counted
    audit: i64,
    /// true: `v` adds band by band (`v_sums`). Faster, but NOT the f32 of `Net::v`: the same numbers added in another order.
    pub sums: bool }
unsafe impl Send for Bands {}
unsafe impl Sync for Bands {}
const BSLOTS: u32 = 13;
const BMAX: usize = 24;
#[derive(Clone, Copy)]
#[repr(C, align(64))]
struct BEnt { key: u64, v: [f32; BMAX] }
thread_local! { static BC: std::cell::RefCell<(u64, Vec<BEnt>)> = const { std::cell::RefCell::new((0, Vec::new())) }; }
fn bandcheck() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("G2048_BANDCHECK").map_or(false, |v| v == "1")) }
#[cfg(target_feature = "bmi2")] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { unsafe { core::arch::x86_64::_pext_u64(cells, mask) } }
#[cfg(not(target_feature = "bmi2"))] #[inline(always)] fn pext4(cells: u64, mask: u64) -> u64 { let (mut o, mut k, mut m) = (0u64, 0, mask); while m != 0 { let b = m.trailing_zeros(); o |= ((cells >> b) & 1) << k; k += 1; m &= m - 1; } o }
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
/// the audit of `play`: moves, moves with another pick on fresh sums, 1000 x the value lost there, kept sums read, sums read from the weights,
/// 1000 x the size of (number of the picked move on kept sums - the same on fresh sums), kept sums read that still hold the
/// fresh value, and those of them that are one move old
static AUD: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
/// the moves of the learning games, counted by `new_move` (G2048_PLAYSTAT=1 prints them at the end)
static MOVES: AtomicU64 = AtomicU64::new(0);
/// the audit of the cut: moves, moves with another pick without the cut, 1000 x the value lost there, 1000 x the size of
/// (number of the picked move with the cut - the same without)
static CAUD: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
// true in the second pass of the audit of the cut: nothing is cut
thread_local! { static NOCUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static FRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
// true inside `play`: the band sums are read from the copy of the weights by plain index
thread_local! { static USEM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
impl Drop for Bands { fn drop(&mut self) { if self.caudit { let a: Vec<u64> = CAUD.iter().map(|x| x.swap(0, Relaxed)).collect(); if a[0] > 0 { let n = a[0] as f64;
    eprintln!("cut audit | --playcut {} | {} moves | another move than without the cut: {} ({:.2}%) | value lost there: {:.1} per such move, {:.3} per move | number of the picked move: off by {:.2} on average",
        self.pcut, a[0], a[1], 100.0 * a[1] as f64 / n, a[2] as f64 / 1000.0 / a[1].max(1) as f64, a[2] as f64 / 1000.0 / n, a[3] as f64 / 1000.0 / n); } }
     if std::env::var("G2048_PLAYSTAT").is_ok() { let m = MOVES.swap(0, Relaxed); if m > 0 { eprintln!("play | {} moves", m); } }
    if self.audit >= 0 { let a: Vec<u64> = AUD.iter().map(|x| x.swap(0, Relaxed)).collect(); if a[0] > 0 { let n = a[0] as f64;
    eprintln!("play audit | band sums kept {} moves | {} moves | another move than on fresh sums: {} ({:.3}%) | value lost there: {:.1} per such move, {:.3} per move | number of the picked move: off by {:.2} on average | per move: {:.0} sums read from the weights, {:.0} kept sums read, of which {:.1}% still hold the fresh value ({:.0} per move; {:.0} of them one move old)",
        self.audit, a[0], a[1], 100.0 * a[1] as f64 / n, a[2] as f64 / 1000.0 / a[1].max(1) as f64, a[2] as f64 / 1000.0 / n, a[5] as f64 / 1000.0 / n, a[4] as f64 / n, a[3] as f64 / n, 100.0 * a[6] as f64 / a[3].max(1) as f64, a[6] as f64 / n, a[7] as f64 / n); } } } }
/// four copies of a 16-bit value in 64 bits
const COPIES: u64 = 0x0001_0001_0001_0001;
const SSLOTS: u32 = 14;
// the band sums of this thread: (the network they belong to, the move they were read in, entries (key, sum, move))
thread_local! { static BS: std::cell::RefCell<(u64, u32, Vec<(u64, f32, u32)>)> = const { std::cell::RefCell::new((0, 0, Vec::new())) }; }
static BID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Bands {
    /// shapes: for each one (offset of its table inside a stage, its table of shared entries, its placements as cells
    /// 4 * row + column in index order), in the order of the sum. None when a placement does not lie in two rows or two
    /// columns next to each other, or a band holds more than 24 placements: the caller keeps its own reader.
    pub fn new(w: *const f32, per: usize, stages: &[u32], shapes: &[(usize, &[u32], &[[usize; 4]])]) -> Option<Bands> {
        let mut band: [Vec<Place>; 6] = Default::default(); let mut fm: [Vec<(u64, u64, usize)>; 6] = Default::default(); let mut cans = Vec::new(); let mut pos = 0u16;
        for (si, &(off, can, places)) in shapes.iter().enumerate() { if can.len() != 65536 { return None; } cans.push(can.to_vec());
            for p in places { let (rows, cols): (Vec<usize>, Vec<usize>) = (p.iter().map(|c| c >> 2).collect(), p.iter().map(|c| c & 3).collect());
                let (r0, r1, c0, c1) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap(), *cols.iter().min().unwrap(), *cols.iter().max().unwrap());
                // a pair of rows k, k + 1 holds the cell (r, c) at nibble 4 (r - k) + c; a pair of columns at nibble 4 (c - k) + r (the transposed board)
                let (b, sh) = if r1 - r0 <= 1 { let k = r0.min(2); (k, [0, 1, 2, 3].map(|j| (4 * (4 * (rows[j] - k) + cols[j])) as u8)) }
                              else if c1 - c0 <= 1 { let k = c0.min(2); (3 + k, [0, 1, 2, 3].map(|j| (4 * (4 * (cols[j] - k) + rows[j])) as u8)) }
                              else { return None; };
                let cp = if can.iter().enumerate().all(|(i, &c)| c as usize == i) { std::ptr::null() } else { cans[si].as_ptr() };
                // the index without a branch: m1 takes the four nibbles in rising order of their place; the product holds four
                // copies of them; m2 takes from copy j the nibble that the placement reads as its cell j
                let mut sorted = sh; sorted.sort(); let m1 = sh.iter().fold(0u64, |m, &x| m | 15u64 << x);
                let m2 = (0..4).fold(0u64, |m, j| m | 15u64 << (16 * j + 4 * sorted.iter().position(|&x| x == sh[j]).unwrap()));
                fm[b].push((m1, m2, si << 16));
                band[b].push(Place { off, can: si, sh, pos, cp, m1, m2 }); pos += 1; } }
        if band.iter().any(|b| b.len() > BMAX) || pos as usize > 128 { return None; }
        Some(Bands { w, per, stages: stages.to_vec(), n: pos as usize, cans, band, id: BID.fetch_add(1, std::sync::atomic::Ordering::Relaxed), keep: 0, bigb: (0..=stages.len()).map(|_| Default::default()).collect(), bigcans: Vec::new(), bigraw: Vec::new(), tsums: Vec::new(), pcut: 0.0, pcheck: std::env::var("G2048_PLAYCHECK").is_ok(), caudit: std::env::var("G2048_CUTAUDIT").is_ok(), mirror: false, fm, mir: std::sync::OnceLock::new(), offs: shapes.iter().map(|s| s.0).collect(), nomirror: std::env::var("G2048_NOMIRROR").is_ok(), mcheck: std::env::var("G2048_MIRRORCHECK").is_ok(), audit: std::env::var("G2048_PLAYAUDIT").ok().and_then(|x| x.parse().ok()).unwrap_or(-1), sums: false })
    }
    /// the value of board `b` as the sum of its 6 band sums (each band: its placements in the order of the shapes, added
    /// from 0; then the bands in order, added from 0). One table read per band whose 8 cells were seen before. The same
    /// table entries as `Net::v` in another order of the additions: equal to it up to the rounding of f32, not bit for bit.
    /// Stages cut by the tile sum after the stages by the largest tile (tdlines --sums S1,S2,..): the stage of a board = the
    /// number of `stages` that its largest tile has reached + the number of `sums` that its tile sum has reached; the
    /// weights hold one block of `per` numbers per stage in that order. To be called before `add_big` and before the
    /// first value is asked. `play` (the learning look-ahead) does not know these stages.
    pub fn set_sums(&mut self, sums: &[u64]) { assert!(self.bigraw.is_empty(), "set_sums before add_big"); self.tsums = sums.to_vec(); self.bigb = (0..=self.stages.len() + sums.len()).map(|_| Default::default()).collect(); }
    /// the stage of a board
    #[inline(always)] fn stage_b(&self, b: Board) -> usize { self.stage(max_exp(b)) + if self.tsums.is_empty() { 0 } else { let mut t = 0u64; for i in 0..16 { t += (1u64 << ((b >> (4 * i)) & 15)) & !1; } self.tsums.iter().filter(|&&x| t >= x).count() } }
    /// A larger shape of the trainer (tdlines --big NAME@STAGE): `places` of 5 or 6 cells each (cell = 4 * row + column, in
    /// index order: index = sum of e(c_j) << 4j), read on the boards of `stage` only; its table stands at `off` in the
    /// weights and `can` (16^cells entries) gives the shared entry of an index. In a band the larger shapes are added
    /// after the 4-cell shapes, in the order of these calls. To be called before the first value is asked. False (and
    /// nothing added) if a placement does not lie in two rows or two columns next to each other.
    pub fn add_big(&mut self, stage: usize, off: usize, can: &[u32], places: &[Vec<usize>]) -> bool {
        let n = match places.first() { Some(p) => p.len(), None => return false };
        if !(n == 5 || n == 6) || can.len() != 1usize << (4 * n) || stage >= self.bigb.len() || places.iter().any(|p| p.len() != n || p.iter().any(|&c| c > 15)) { return false; }
        let mut add: Vec<(usize, [u64; 4])> = Vec::new();
        for p in places { let rows: Vec<usize> = p.iter().map(|c| c >> 2).collect(); let cols: Vec<usize> = p.iter().map(|c| c & 3).collect();
            let (r0, r1, c0, c1) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap(), *cols.iter().min().unwrap(), *cols.iter().max().unwrap());
            let (b, sh): (usize, Vec<u32>) = if r1 - r0 <= 1 { let k = r0.min(2); (k, (0..n).map(|j| (4 * (4 * (rows[j] - k) + cols[j])) as u32).collect()) }
                          else if c1 - c0 <= 1 { let k = c0.min(2); (3 + k, (0..n).map(|j| (4 * (4 * (cols[j] - k) + rows[j])) as u32).collect()) } else { return false; };
            let mut sorted = sh.clone(); sorted.sort(); sorted.dedup(); if sorted.len() != n { return false; }
            let rank = |j: usize| sorted.iter().position(|&x| x == sh[j]).unwrap() as u32;
            let pair = |j: usize| { let a = rank(j); if j + 1 >= n { 15u64 << (4 * a) } else { let c = rank(j + 1); 15u64 << (4 * a) | 15u64 << (4 * c + if c < a { 4 * n as u32 } else { 0 }) } };
            add.push((b, [sh.iter().fold(0u64, |m, &x| m | 15u64 << x), pair(0), pair(2), pair(4)])); }
        self.bigcans.push(can.to_vec()); let cp = self.bigcans.last().unwrap().as_ptr();   // the numbers of a Vec do not move when the list of tables grows
        for (b, m) in add { self.bigb[stage][b].push(BigP { off, cp, n: n as u32, m1: m[0], m2: m[1], m3: m[2], m4: m[3] }); }
        self.bigraw.push((stage, off, self.bigcans.len() - 1, places.to_vec())); true
    }
    /// the larger shapes of board b read cell by cell, in the trainer's order: (their sum, the sum of their sizes)
    fn big_plain(&self, b: Board) -> (f32, f32) { if self.bigraw.is_empty() { return (0.0, 0.0); }
        let st = self.stage_b(b); let (mut s, mut ab) = (0f32, 0f32);
        for (bst, off, ci, places) in &self.bigraw { if *bst != st { continue; } for p in places {
            let i = p.iter().enumerate().fold(0usize, |i, (j, &c)| i | (((b >> (4 * c)) & 15) as usize) << (4 * j));
            let x = unsafe { *self.w.add(off + self.bigcans[*ci][i] as usize) }; s += x; ab += x.abs(); } }
        (s, ab) }
    pub fn v_sums(&self, b: Board) -> f32 {
        let st = self.stage_b(b);
        let tb = transpose(b); let mut s = 0f32;
        let (tab, ep) = self.table();
        for k in 0..6 { if self.band[k].is_empty() && self.bigb[st][k].is_empty() { continue; }
            s += unsafe { self.probe(tab, ep, st, k, ((if k < 3 { b } else { tb }) >> (16 * (k % 3))) & 0xFFFF_FFFF) }; }
        s
    }
    /// the table of band sums of this thread and the number of the move in progress. A sum is used only if it was read
    /// in this move: the weights change between two moves of a learning game (`new_move`); with tables that do not
    /// change (--eval) the move number never changes and every sum stays.
    #[inline(always)] fn table(&self) -> (*mut (u64, f32, u32), u32) { BS.with(|c| { let mut c = c.borrow_mut();
        if c.0 != self.id { c.0 = self.id; c.1 = 0; c.2.clear(); c.2.resize(1 << SSLOTS, (0u64, 0f32, u32::MAX)); }
        (c.2.as_mut_ptr(), c.1) }) }
    /// the weights have changed (a learning step was made): the band sums read so far are no longer used
    pub fn new_move(&self) { MOVES.fetch_add(1, Relaxed); BS.with(|c| { let mut c = c.borrow_mut();
        if c.0 != self.id { c.0 = self.id; c.1 = 0; c.2.clear(); c.2.resize(1 << SSLOTS, (0u64, 0f32, u32::MAX)); }
        c.1 = c.1.wrapping_add(1); if c.1 == u32::MAX { c.1 = 0; c.2.iter_mut().for_each(|e| *e = (0, 0.0, u32::MAX)); } }); }
    #[inline(always)] fn stage(&self, m: u32) -> usize { self.stages.iter().filter(|&&s| m >= s).count() }
    /// the sum of band k with the 8 cells `cells` at stage st, from the weights
    #[inline(always)] fn band_sum(&self, st: usize, k: usize, cells: u64) -> f32 { let wp = unsafe { self.w.add(st * self.per) }; let mut t = 0f32;
        for p in self.band[k].iter() {
            let i = pext4(pext4(cells, p.m1).wrapping_mul(COPIES), p.m2) as usize;
            let ci = if p.cp.is_null() { i } else { unsafe { *p.cp.add(i) as usize } };   // i < 65,536 = the length of the table of shared entries
            t += unsafe { *wp.add(p.off + ci) }; }
        for p in unsafe { self.bigb.get_unchecked(st) }[k].iter() { let q = pext4(cells, p.m1); let q2 = q | q << (4 * p.n);
            let i = (pext4(q2, p.m2) | pext4(q2, p.m3) << 8 | pext4(q2, p.m4) << 16) as usize;   // 4n bits: inside the table of shared entries
            t += unsafe { *self.w.add(p.off + *p.cp.add(i) as usize) }; }
        t }
    /// the same sum from the copy of the weights by plain index (inside `play` only)
    #[inline(always)] fn band_sum_m(&self, st: usize, k: usize, cells: u64) -> f32 { let mir = unsafe { self.mir.get().unwrap_unchecked() };
        let mp = unsafe { mir.m.as_ptr().add(st * self.cans.len() << 16) }; let mut t = 0f32;
        for &(m1, m2, sh) in self.fm[k].iter() { let i = pext4(pext4(cells, m1).wrapping_mul(COPIES), m2) as usize;   // i < 65,536: m2 has 16 bits
            t += f32::from_bits(unsafe { (*mp.add(sh | i)).load(Relaxed) }); }
        t }
    fn build_mirror(&self) -> Mirror { let ns = self.cans.len(); let nst = self.stages.len() + 1;
        let m: Vec<std::sync::atomic::AtomicU32> = (0..nst * ns << 16).map(|j| { let (st, si, i) = (j / (ns << 16), (j >> 16) % ns, j & 0xFFFF);
            std::sync::atomic::AtomicU32::new(unsafe { *self.w.add(st * self.per + self.offs[si] + self.cans[si][i] as usize) }.to_bits()) }).collect();
        let (mut start, mut img) = (Vec::new(), Vec::new());
        for can in &self.cans { let top = *can.iter().max().unwrap() as usize; let mut cnt = vec![0u32; top + 2]; for &c in can { cnt[c as usize + 1] += 1; }
            for c in 0..=top { cnt[c + 1] += cnt[c]; } let mut at = cnt.clone(); let mut im = vec![0u16; 65536];
            for (i, &c) in can.iter().enumerate() { im[at[c as usize] as usize] = i as u16; at[c as usize] += 1; }
            start.push(cnt); img.push(im); }
        Mirror { m, start, img } }
    /// A learning step was made on board p (the trainer's `Net::update(p, ..)`): the entries of p are copied again from the
    /// weights, with their images. To be called after every learning step when `play` is used; it does nothing before
    /// the first move of `play`.
    pub fn learned(&self, p: Board) { let Some(mir) = self.mir.get() else { return; };
        let st = self.stage(max_exp(p)); let tp = transpose(p); let ns = self.cans.len();
        for k in 0..6 { let cells = ((if k < 3 { p } else { tp }) >> (16 * (k % 3))) & 0xFFFF_FFFF;
            for pl in self.band[k].iter() { let i = (((cells >> pl.sh[0]) & 15) | (((cells >> pl.sh[1]) & 15) << 4) | (((cells >> pl.sh[2]) & 15) << 8) | (((cells >> pl.sh[3]) & 15) << 12)) as usize;
                let c = self.cans[pl.can][i] as usize; let bits = unsafe { *self.w.add(st * self.per + pl.off + c) }.to_bits();
                let (a, b) = (mir.start[pl.can][c] as usize, mir.start[pl.can][c + 1] as usize);
                for &j in &mir.img[pl.can][a..b] { mir.m[(st * ns + pl.can) << 16 | j as usize].store(bits, Relaxed); } } } }
    /// the same through the table of this thread
    #[inline(always)] unsafe fn probe(&self, tab: *mut (u64, f32, u32), ep: u32, st: usize, k: usize, cells: u64) -> f32 {
        let key = cells | (k as u64) << 32 | (st as u64) << 40 | 1 << 63;
        let e = tab.add((key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - SSLOTS)) as usize);
        if (*e).0 != key || ep.wrapping_sub((*e).2) > self.keep { return self.fill(e, key, ep, st, k, cells); }
        (*e).1 }
    #[cold] #[inline(never)] unsafe fn fill(&self, e: *mut (u64, f32, u32), key: u64, ep: u32, st: usize, k: usize, cells: u64) -> f32 {
        let v = if USEM.with(|u| u.get()) { let v = self.band_sum_m(st, k, cells);
            if self.mcheck { assert!(v.to_bits() == self.band_sum(st, k, cells).to_bits(), "the copy of the weights is not the weights: a learning step without `learned`"); } v } else { self.band_sum(st, k, cells) };
        if self.audit >= 0 { let fresh = FRESH.with(|f| f.get());
            if (*e).0 == key && (ep.wrapping_sub((*e).2) as i64) <= self.audit {   // a sum that --playkeep K would have kept: the old one, or the fresh one in the second pass
                if fresh { return v; } AUD[3].fetch_add(1, Relaxed);
                if (*e).1.to_bits() == v.to_bits() { AUD[6].fetch_add(1, Relaxed); if ep.wrapping_sub((*e).2) == 1 { AUD[7].fetch_add(1, Relaxed); } }
                return (*e).1; }
            if !fresh { AUD[4].fetch_add(1, Relaxed); } }
        *e = (key, v, ep); v }

    /// The move of a learning game played `k` new tiles ahead with the weights as they are now: the trainer's --play
    /// (its `look` with the values added band by band: the first new tile 2 or 4, the later ones 2 only; a dead board
    /// counts 0). Returns (board after the move, reward, reward + what the k tiles ahead say), the first best move in the
    /// order left, right, up, down. The same f32 as the trainer's loop over `look` when the band sums are read in this
    /// move (`new_move` is called here). The last level reads the bands of the moved afterstate once per direction and
    /// asks again only the bands that the new tile and the move change; the levels above keep their values in `memo`.
    /// With `mirror` set the sums are read from a copy of the weights by plain index: `learned(p)` must follow every learning step
    /// (G2048_MIRRORCHECK=1 compares every sum with the weights and stops at a difference; G2048_NOMIRROR=1 reads the weights).
    pub fn play(&self, t: &Tables, b: Board, k: u32, memo: &mut Memo) -> Option<(Board, u32, f32)> {
        assert!(k >= 1 && k < 8 && self.bigraw.is_empty() && self.tsums.is_empty(), "play: 1 to 7 tiles ahead, no larger shapes, no stages by the tile sum"); memo.next(); self.new_move(); let (tab, ep) = self.table();
        if self.mirror && !self.nomirror { self.mir.get_or_init(|| self.build_mirror()); USEM.with(|u| u.set(true)); }
        let q = self.play4(t, b, k, memo, tab, ep); let pick = |q: &[Option<(Board, u32, f32)>; 4]| { let mut best: Option<(usize, (Board, u32, f32))> = None;
            for d in 0..4 { if let Some(e) = q[d] { if best.map_or(true, |b| e.2 > b.1.2) { best = Some((d, e)); } } } best };
        let best = pick(&q);
        if self.audit >= 0 { if let Some((d, e)) = best { self.audit_move(t, b, k, memo, tab, ep, d, e.2, &pick); } }
        if self.caudit && self.pcut > 0.0 { if let Some((d, e)) = best { self.audit_cut(t, b, k, memo, tab, ep, d, e.2, &pick); } }
        USEM.with(|u| u.set(false));
        best.map(|e| e.1)
    }
    fn play4(&self, t: &Tables, b: Board, k: u32, memo: &mut Memo, tab: *mut (u64, f32, u32), ep: u32) -> [Option<(Board, u32, f32)>; 4] {
        let q = [0, 1, 2, 3].map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some((x, r, r as f32 + self.look(t, x, k, true, memo, tab, ep, 1.0))) } });
        if self.pcheck { for e in q.iter().flatten() { let v = e.1 as f32 + self.look_ref(t, e.0, k, true, 1.0);
            assert!(v.to_bits() == e.2.to_bits(), "play: the fast look-ahead says {} and its definition {} on board {:016x}", e.2, v, e.0); } }
        q
    }
    /// the audit of the cut (G2048_CUTAUDIT=1): the same move again without the cut; counted: the moves, the moves where
    /// the look-ahead without the cut picks another move, and what the move picked with the cut loses by its numbers
    #[cold] #[inline(never)] fn audit_cut(&self, t: &Tables, b: Board, k: u32, memo: &mut Memo, tab: *mut (u64, f32, u32), ep: u32, d: usize, qd: f32, pick: &dyn Fn(&[Option<(Board, u32, f32)>; 4]) -> Option<(usize, (Board, u32, f32))>) {
        NOCUT.with(|c| c.set(true)); memo.next(); let q = self.play4(t, b, k, memo, tab, ep); NOCUT.with(|c| c.set(false)); memo.next();
        let (df, ef) = pick(&q).unwrap(); CAUD[0].fetch_add(1, Relaxed);
        if df != d { CAUD[1].fetch_add(1, Relaxed); CAUD[2].fetch_add(((ef.2 - q[d].unwrap().2).max(0.0) as f64 * 1000.0) as u64, Relaxed); }
        CAUD[3].fetch_add(((qd - q[d].unwrap().2).abs() as f64 * 1000.0) as u64, Relaxed);
    }
    /// the audit of one move (G2048_PLAYAUDIT=K): the same look-ahead again on fresh sums; counted: the moves, the moves
    /// where fresh sums pick another move, and what the move picked on kept sums loses on fresh sums
    #[cold] #[inline(never)] fn audit_move(&self, t: &Tables, b: Board, k: u32, memo: &mut Memo, tab: *mut (u64, f32, u32), ep: u32, d: usize, qd: f32, pick: &dyn Fn(&[Option<(Board, u32, f32)>; 4]) -> Option<(usize, (Board, u32, f32))>) {
        assert!(self.keep == 0, "G2048_PLAYAUDIT: with --playkeep 0");
        FRESH.with(|f| f.set(true)); memo.next(); let q = self.play4(t, b, k, memo, tab, ep); FRESH.with(|f| f.set(false)); memo.next();
        let (df, ef) = pick(&q).unwrap(); AUD[0].fetch_add(1, Relaxed);
        if df != d { AUD[1].fetch_add(1, Relaxed); AUD[2].fetch_add(((ef.2 - q[d].unwrap().2).max(0.0) as f64 * 1000.0) as u64, Relaxed); }
        AUD[5].fetch_add(((qd - q[d].unwrap().2).abs() as f64 * 1000.0) as u64, Relaxed);
    }
    /// The value of the afterstate x with k new tiles ahead; `pc` is the probability of the path to x (1 for the boards after
    /// my move; times w / (empty cells) for a new tile of weight w: 0.9 and 0.1 for the first tile, 1 for the later ones,
    /// which are always a 2). With `pcut` > 0 a board after a new tile whose path has a probability under `pcut` is not
    /// looked into: my replies to it are worth their reward plus their value. A node whose new tiles are all cut is
    /// then the last level (`leaf1`). The value is a function of (x, k, first, pc): the table of the move keeps a value
    /// only where it does not depend on pc (k = 1; k = 2 below the first tile, where the one tile is not cut).
    fn look(&self, t: &Tables, x: Board, k: u32, first: bool, memo: &mut Memo, tab: *mut (u64, f32, u32), ep: u32, pc: f32) -> f32 {
        let tiles: &[(u64, f32)] = if first { &[(1, 0.9), (2, 0.1)] } else { &[(1, 1.0)] };
        let cutting = self.pcut > 0.0 && k >= 2 && !NOCUT.with(|c| c.get()); let ne = if cutting { count_empty(x) as f32 } else { 1.0 };
        if cutting && pc * tiles[0].1 / ne < self.pcut { return if first { self.leaf1(t, x, true, tab, ep) } else { self.look(t, x, 1, false, memo, tab, ep, pc) }; }
        let kept = !cutting || (k == 2 && !first);
        let (h, stamp) = (Memo::slot(x, k as usize), memo.stamp | k); if kept { let e = memo.e[h]; if e.0 == x && e.1 == stamp { return e.2; } }
        let v = if k == 1 { self.leaf1(t, x, first, tab, ep) } else {
            let (mut sum, mut tot) = (0f32, 0f32); let sp = t.spawned(x);
            for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for &(e, w) in tiles { let y = x | e << (4 * i); tot += w; let mut m = 0f32;
                let (z, r) = t.mv4(&sp, i, e); let pn = pc * w / ne; let cut = cutting && pn < self.pcut;
                for d in 0..4 { if z[d] != y { let q = r[d] as f32 + if cut { self.vs(z[d], tab, ep) } else { self.look(t, z[d], k - 1, false, memo, tab, ep, pn) }; if q > m { m = q; } } }
                sum += w * m; } }
            if tot > 0.0 { sum / tot } else { 0.0 } };
        if kept { memo.e[h] = (x, stamp, v); } v
    }
    /// the band sums of board z through the table of this thread (`v_sums` with the table at hand)
    #[inline(always)] fn vs(&self, z: Board, tab: *mut (u64, f32, u32), ep: u32) -> f32 { let st = self.stage_b(z); let tz = transpose(z); let mut s = 0f32;
        for k in 0..6 { if self.band[k].is_empty() { continue; } s += unsafe { self.probe(tab, ep, st, k, ((if k < 3 { z } else { tz }) >> (16 * (k % 3))) & 0xFFFF_FFFF) }; }
        s }
    /// the definition of `look`, plainly: no table of the move, no shared reads (G2048_PLAYCHECK=1 compares every move with it)
    fn look_ref(&self, t: &Tables, x: Board, k: u32, first: bool, pc: f32) -> f32 {
        let tiles: &[(u64, f32)] = if first { &[(1, 0.9), (2, 0.1)] } else { &[(1, 1.0)] }; let ne = count_empty(x) as f32; let (mut sum, mut tot) = (0f32, 0f32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for &(e, w) in tiles { let y = x | e << (4 * i); tot += w; let mut m = 0f32;
            let pn = pc * w / ne; let last = k == 1 || (self.pcut > 0.0 && !NOCUT.with(|c| c.get()) && pn < self.pcut);
            for d in 0..4 { let (z, r) = t.mv(y, d); if z != y { let q = r as f32 + if last { self.v_sums(z) } else { self.look_ref(t, z, k - 1, false, pn) }; if q > m { m = q; } } }
            sum += w * m; } }
        if tot > 0.0 { sum / tot } else { 0.0 }
    }
    /// one new tile ahead of the afterstate x: the mean over the new tiles of max(0, the best reward + value after my reply)
    fn leaf1(&self, t: &Tables, x: Board, first: bool, tab: *mut (u64, f32, u32), ep: u32) -> f32 {
        let tiles: &[(u64, f32)] = if first { &[(1, 0.9), (2, 0.1)] } else { &[(1, 1.0)] };
        let m = max_exp(x); let (st, st_up) = (self.stage(m), self.stage(m + 1)); let up = (m as u64 + 1).min(15);
        let has_nib = |b: u64, v: u64| { let z = b ^ (v * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111) != 0 };
        if st_up != st && m <= 2 {   // the new tile itself can make the largest tile: board by board
            let (mut sum, mut tot) = (0f32, 0f32);
            for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for &(e, w) in tiles { let y = x | e << (4 * i); tot += w; let mut best = 0f32;
                for d in 0..4 { let (z, r) = t.mv(y, d); if z != y { let q = r as f32 + self.v_sums(z); if q > best { best = q; } } }
                sum += w * best; } }
            return if tot > 0.0 { sum / tot } else { 0.0 }; }
        // a board of this leaf is at the next stage only if two tiles of the largest size merged
        let risky = st_up != st && { let z = x ^ (m as u64 * 0x1111_1111_1111_1111); let y = z | z >> 1 | z >> 2 | z >> 3; (!y & 0x1111_1111_1111_1111).count_ones() >= 2 };
        let rows = |b: u64| [(b & 0xFFFF) as usize, ((b >> 16) & 0xFFFF) as usize, ((b >> 32) & 0xFFFF) as usize, (b >> 48) as usize];
        let tx = transpose(x); let has = [0, 1, 2, 3, 4, 5].map(|k| !self.band[k].is_empty());
        const M: u64 = 0x000F_000F_000F_000F;
        // per direction: the moved afterstate and its transpose, which lines move, the half scores of its lines, its 3 band sums along the lines
        macro_rules! dir { ($s:expr, $pk:expr, $rows:expr) => { { let s: u64 = $s; let pk: &[u32; 65536] = $pk; let r = rows(s);
            let e = [pk[r[0]], pk[r[1]], pk[r[2]], pk[r[3]]];
            let full = (e[0] & 0xFFFF) as u64 | ((e[1] & 0xFFFF) as u64) << 16 | ((e[2] & 0xFFFF) as u64) << 32 | ((e[3] & 0xFFFF) as u64) << 48;
            let f = s ^ full; let tf = transpose(f); let (b, tb): (u64, u64) = if $rows { (f, tf) } else { (tf, f) };
            let mv = (e[0] & 0xFFFF != 0) as u32 | ((e[1] & 0xFFFF != 0) as u32) << 1 | ((e[2] & 0xFFFF != 0) as u32) << 2 | ((e[3] & 0xFFFF != 0) as u32) << 3;
            let mut base = [0f32; 6]; let k0 = if $rows { 0 } else { 3 };
            for k in k0..k0 + 3 { if has[k] { base[k] = unsafe { self.probe(tab, ep, st, k, ((if k < 3 { b } else { tb }) >> (16 * (k % 3))) & 0xFFFF_FFFF) }; } }
            (f, tf, mv, [e[0] >> 16, e[1] >> 16, e[2] >> 16, e[3] >> 16], base) } } }
        let (f0, tf0, ot0, h0, s0) = dir!(x, &t.pk_left, true); let (f1, tf1, ot1, h1, s1) = dir!(x, &t.pk_right, true);
        let (f2, tf2, ot2, h2, s2) = dir!(tx, &t.pk_left, false); let (f3, tf3, ot3, h3, s3) = dir!(tx, &t.pk_right, false);
        // reward + value of the board after one move (None: no line moves). `line`: the line with the new tile (row j when $rows, column j else)
        macro_rules! mv { ($pk:expr, $line:expr, $j:expr, $f:expr, $tf:expr, $ot:expr, $h:expr, $base:expr, $rows:expr) => { {
            let line: usize = $line & 0xFFFF; let j: usize = $j; let e = $pk[line]; let delta = (e & 0xFFFF) as usize; let moved = line ^ delta;
            if delta as u32 | ($ot & !(1u32 << j)) == 0 { None } else {
                let cross = ($tf & !(M << (4 * j))) | unpack_col(moved as u16) << (4 * j); let own = ($f & !(0xFFFFu64 << (16 * j))) | (moved as u64) << (16 * j);
                let (z, tz): (u64, u64) = if $rows { (own, cross) } else { (cross, own) };
                let next = risky && has_nib(z, up); let stz = if next { st_up } else { st }; let mut s = 0f32;
                macro_rules! term { ($k:literal, $b:expr, $sh:literal, $along:expr) => { if has[$k] {
                    s += if next || !$along || $k % 3 == j || $k % 3 + 1 == j { unsafe { self.probe(tab, ep, stz, $k, ($b >> $sh) & 0xFFFF_FFFF) } } else { $base[$k] }; } } }
                term!(0, z, 0, $rows); term!(1, z, 16, $rows); term!(2, z, 32, $rows);
                term!(3, tz, 0, !$rows); term!(4, tz, 16, !$rows); term!(5, tz, 32, !$rows);
                let r = 2 * ($h[0] + $h[1] + $h[2] + $h[3] - $h[j] + (e >> 16));
                Some(r as f32 + s) } } } }
        let (mut sum, mut tot) = (0f32, 0f32);
        for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } let (r, c) = (i >> 2, i & 3);
            let (rowx, colx) = (((x >> (16 * r)) & 0xFFFF) as usize, ((tx >> (16 * c)) & 0xFFFF) as usize);
            for &(e, w) in tiles { tot += w; let (hl, vl) = (rowx | (e as usize) << (4 * c), colx | (e as usize) << (4 * r)); let mut best = 0f32;
                if let Some(q) = mv!(t.pk_left, hl, r, f0, tf0, ot0, h0, s0, true) { if q > best { best = q; } }
                if let Some(q) = mv!(t.pk_right, hl, r, f1, tf1, ot1, h1, s1, true) { if q > best { best = q; } }
                if let Some(q) = mv!(t.pk_left, vl, c, f2, tf2, ot2, h2, s2, false) { if q > best { best = q; } }
                if let Some(q) = mv!(t.pk_right, vl, c, f3, tf3, ot3, h3, s3, false) { if q > best { best = q; } }
                sum += w * best; } }
        if tot > 0.0 { sum / tot } else { 0.0 }
    }
    /// the value of board `b`: the same number as the trainer's `Net::v` (or the band sums when `sums` is set)
    pub fn v(&self, b: Board) -> f32 {
        if self.sums { let s = self.v_sums(b);
            // G2048_BANDCHECK=1: every value is also read the exact way. The two add the same numbers in another order, so
            // they may differ by the rounding of f32 on the size of the terms (which cancel: the terms are thousands, the
            // sum can be near 0): at most 2e-6 of the sum of the sizes of the terms.
            if bandcheck() { let mut out = [0f32; 128]; self.terms(b, &mut out); let (mut x, mut ab) = self.big_plain(b); for &t in &out[..self.n] { x += t; ab += t.abs(); }
                assert!((s - x).abs() <= 2e-6 * (1.0 + ab), "band sums: {} against {} (terms of total size {}) on board {:016x}", s, x, ab, b); }
            return s; }
        self.v_exact(b)
    }
    /// the number of placements read per board
    pub fn reads(&self) -> usize { self.n }
    /// the value of board `b`, bit for bit the trainer's `Net::v`
    /// (the larger shapes first, read cell by cell, then the 4-cell shapes)
    pub fn v_exact(&self, b: Board) -> f32 { let mut out = [0f32; 128]; self.terms(b, &mut out); let mut s = self.big_plain(b).0; for &x in &out[..self.n] { s += x; } s }
    /// the table entries of board `b` at their places in the trainer's order
    fn terms(&self, b: Board, out: &mut [f32; 128]) {
        let st = self.stage_b(b); let base = st * self.per;
        let tb = transpose(b);
        BC.with(|c| { let mut c = c.borrow_mut();
            if c.0 != self.id { c.0 = self.id; c.1.clear(); c.1.resize(1 << BSLOTS, BEnt { key: 0, v: [0.0; BMAX] }); }   // another network: nothing kept
            for k in 0..6 { let pl = &self.band[k]; if pl.is_empty() { continue; }
                let cells = ((if k < 3 { b } else { tb }) >> (16 * (k % 3))) & 0xFFFF_FFFF;
                let key = cells | (k as u64) << 32 | (st as u64) << 40 | 1 << 63;
                let h = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - BSLOTS)) as usize; let e = &mut c.1[h];
                if e.key != key { e.key = key;
                    for (j, p) in pl.iter().enumerate() { let i = ((cells >> p.sh[0]) & 15) | (((cells >> p.sh[1]) & 15) << 4) | (((cells >> p.sh[2]) & 15) << 8) | (((cells >> p.sh[3]) & 15) << 12);
                        e.v[j] = unsafe { *self.w.add(base + p.off + self.cans[p.can][i as usize] as usize) }; } }
                for (j, p) in pl.iter().enumerate() { out[p.pos as usize] = e.v[j]; } } });
    }
}
