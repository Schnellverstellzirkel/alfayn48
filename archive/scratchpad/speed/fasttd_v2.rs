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
