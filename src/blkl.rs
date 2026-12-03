//! blkl: the blocks game with LABELLED large tiles on a listed set of arrangements (MATH.md, entry of 2026-11-15).
//! A board is the real board: the tiles of 2^g and more are k pairwise distinct tiles (the chain), the other cells
//! hold tiles below 2^g. An arrangement = the cells of the chain tiles with their values. The game is solved exactly
//! on the listed arrangements (and their 8 turns): a move that leaves the list is worth `outv` (0 = strict lower
//! bound). A win = a second tile 2^g is made next to the first one (worth 1), or anywhere else (worth `far`).
//! Chain tiles are RELABELLED before anything else (Lemma 129, Relabel.lean). Let m be the number of chain tiles
//! g, g+1, ... that follow each other without a gap from 2^g (m = 0 when there is no tile 2^g): these m tiles are
//! consumed by the cascade when the next 2^g is made. They keep their labels. The other chain tiles (the survivors)
//! are relabelled g+m+1, g+m+2, ... in increasing order, so a gap stays at g+m, where the cascade stops. One table
//! then serves every stage of the game with the same k and m.
//! Win rule: the new tile 2^g is a neighbour of its twin (m >= 1) or of the smallest chain tile (m = 0), the
//! winning move leaves the survivors in place, and the survivors stand as in one of the home arrangements (--home).
//! With no survivor (m = k, the last table of the game) every arrangement is allowed.
//! The ranking of contents and the moves are those of blkt::Blk.
use crate::blkt::*;
use rayon::prelude::*;
use std::arch::x86_64::{_pdep_u64, _pext_u64};

/// nibble mask (15 per cell) of the cells that hold a value >= g (g = 3..=11)
#[inline(always)] pub fn ge_mask(b: u64, g: usize) -> u64 {
    let (b0, b1, b2, b3) = (b & LOW, (b >> 1) & LOW, (b >> 2) & LOW, (b >> 3) & LOW);
    let m = match g {
        11 => b3 & (b2 | (b1 & b0)),
        10 => b3 & (b2 | b1),
        9 => b3 & (b0 | b1 | b2),
        8 => b3,
        7 => b3 | (b2 & b1 & b0),
        6 => b3 | (b2 & b1),
        5 => b3 | (b2 & (b1 | b0)),
        4 => b3 | b2,
        3 => b3 | b2 | (b1 & b0),
        _ => panic!("g must be 3 to 11"),
    };
    m * 15 }
/// 16-bit set of the cells whose value is v
#[inline(always)] fn eq_cells(b: u64, v: u64) -> u32 { let z = b ^ (v * LOW); let y = z | (z >> 1) | (z >> 2) | (z >> 3); unsafe { _pext_u64(!y & LOW, LOW) as u32 } }

/// a stored value: f32, or 16 bits (0..65535 for 0..1)
pub trait Val: Copy + Send + Sync + Default { fn f(self) -> f32; fn of(x: f32) -> Self; }
impl Val for f32 { #[inline(always)] fn f(self) -> f32 { self } #[inline(always)] fn of(x: f32) -> f32 { x } }
impl Val for u16 { #[inline(always)] fn f(self) -> f32 { self as f32 * (1.0 / 65535.0) } #[inline(always)] fn of(x: f32) -> u16 { (x * 65535.0 + 0.5) as u16 } }

pub struct Lab {
    pub x: Blk, pub g: usize, pub k: usize, pub nl: usize,
    /// the listed arrangements (chain tiles in place, zero elsewhere), one per class of the 8 turns
    pub arr: Vec<u64>,
    /// open addressing: every turn of a listed arrangement -> (index, turn that brings it onto the listed one)
    keys: Vec<u64>, vals: Vec<(u32, u8)>, hmask: usize,
    pub outv: f32, pub far: f32,
    /// per arrangement: class a (it holds the label g)
    pub cls_a: Vec<bool>,
    /// chaining (class b only): the table of the next stage, whose entry values replace the win value 1
    pub next: Option<Next>,
    /// class a: a win also needs the cascade to be able to run (see `cascade`)
    pub ready: bool,
    /// per arrangement: a win is allowed there (its survivors stand as in a home arrangement); the nibble mask of the
    /// cells of its survivors; m (the number of chain tiles the cascade consumes)
    pub home: Vec<bool>, pub surv_mask: Vec<u64>, pub msub: Vec<usize>,
}
/// The low layers of a solved table (half-sum 1..=h0, 16 bits, [rank][arrangement]), written by `blkl --valout`.
pub struct Next { pub t: Box<Lab>, pub v: Vec<Vec<u16>>, pub h0: usize, pub miss: f32 }
impl Next {
    pub fn load(file: &str, miss: f32) -> Next {
        let d = std::fs::read(file).unwrap(); let u = |i: usize| u64::from_le_bytes(d[8 * i..8 * i + 8].try_into().unwrap()) as usize;
        assert!(&d[0..8] == b"BLKV1\0\0\0"); let (g, k, nl, h0) = (u(1), u(2), u(3), u(4));
        let arrs: Vec<u64> = (0..nl).map(|i| u(5 + i) as u64).collect(); let t = Lab::new(g, k, &arrs, 0.0, 0.0); assert!(t.arr == arrs, "the arrangement list of the value file is not in canonical order");
        let mut v = vec![Vec::new(); h0 + 1]; let mut pos = 8 * (5 + nl);
        for h in 1..=h0 { let len = u64::from_le_bytes(d[pos..pos + 8].try_into().unwrap()) as usize; pos += 8; assert!(len == t.x.len(h) * nl);
            v[h] = d[pos..pos + 2 * len].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); pos += 2 * len; }
        Next { t: Box::new(t), v, h0, miss }
    }
    pub fn save(file: &str, t: &Lab, layers: &[Vec<u16>]) { let h0 = layers.len() - 1; let mut d: Vec<u8> = Vec::new(); d.extend_from_slice(b"BLKV1\0\0\0");
        for x in [t.g, t.k, t.nl, h0] { d.extend_from_slice(&(x as u64).to_le_bytes()); } for a in &t.arr { d.extend_from_slice(&a.to_le_bytes()); }
        for h in 1..=h0 { d.extend_from_slice(&(layers[h].len() as u64).to_le_bytes()); for v in &layers[h] { d.extend_from_slice(&v.to_le_bytes()); } }
        std::fs::write(file, &d).unwrap(); }
    /// value of an afterstate of the next table (the board right after the win move of the current one)
    pub fn value(&self, b2: u64) -> f32 { let t = &self.t;
        let Some((tb, l, _)) = t.canon(b2) else { return self.miss };
        let c = unsafe { _pext_u64(tb, t.x.fm[l]) }; let mut h = 0usize; for i in 0..16 { let e = ((b2 >> (4 * i)) & 15) as usize; if e < t.g { h += hv(e); } }
        let (mut sum, mut ne) = (0f32, 0);
        for j in 0..t.x.n { if (c >> (4 * j)) & 15 != 0 { continue; } ne += 1;
            if h + 1 <= self.h0 { sum += 0.9 * self.v[h + 1][t.x.rank(h + 1, c | 1 << (4 * j)) * t.nl + l] as f32 * (1.0 / 65535.0); }
            if h + 2 <= self.h0 { sum += 0.1 * self.v[h + 2][t.x.rank(h + 2, c | 2 << (4 * j)) * t.nl + l] as f32 * (1.0 / 65535.0); } }
        if ne == 0 { 0.0 } else { sum / ne as f32 } }
}
impl Lab {
    /// the canonical form of an arrangement: the smallest of its 8 turns
    pub fn canon_arr(a: u64) -> u64 { (0..8).map(|s| fsym(a, s)).min().unwrap() }
    /// Structural home rule: the largest survivor sits in a corner and the next ones (up to four in all) follow it along
    /// one edge, cell after cell, in decreasing order. No survivor = home.
    pub fn set_home_line(&mut self) {
        for i in 0..self.nl { let a = self.arr[i] & self.surv_mask[i];
            let mut t: Vec<(u64, usize)> = (0..16).filter_map(|c| { let e = (a >> (4 * c)) & 15; if e != 0 { Some((e, c)) } else { None } }).collect(); t.sort_by(|p, q| q.cmp(p)); t.truncate(4);
            self.home[i] = t.is_empty() || { let c0 = t[0].1; [0usize, 3, 12, 15].contains(&c0) && {
                let (r0, q0) = ((c0 / 4) as i32, (c0 % 4) as i32); let steps = [(0i32, if q0 == 0 { 1 } else { -1 }), (if r0 == 0 { 1 } else { -1 }, 0i32)];
                steps.iter().any(|&(dr, dq)| t.iter().enumerate().all(|(j, &(_, c))| (c / 4) as i32 == r0 + dr * j as i32 && (c % 4) as i32 == q0 + dq * j as i32)) } }; } }
    /// Mark as home the arrangements whose survivors stand as in one of the listed home arrangements (any turn).
    pub fn set_home(&mut self, homes: &[u64]) {
        let g = self.g; let surv = |a: u64| -> u64 { let mut m = 0; while eq_cells(a, (g + m) as u64) != 0 { m += 1; }
            let mut o = 0u64; for i in 0..16 { let e = ((a >> (4 * i)) & 15) as usize; if e > g + m { o |= (e as u64) << (4 * i); } } o };
        let mut set = std::collections::HashSet::new(); for &h in homes { for s in 0..8 { set.insert(surv(fsym(h, s))); } }
        for i in 0..self.nl { self.home[i] = set.contains(&(self.arr[i] & self.surv_mask[i])); } }
    pub fn new(g: usize, k: usize, arrs: &[u64], outv: f32, far: f32) -> Lab {
        let mut arr: Vec<u64> = arrs.iter().map(|&a| Self::canon_arr(a)).collect(); arr.sort(); arr.dedup();
        for &a in &arr { let m = ge_mask(a, g); assert!(a & !m == 0 && (m & LOW).count_ones() as usize == k, "an arrangement must hold exactly k tiles of 2^g and more");
            let mut seen = 0u32; for i in 0..16 { let e = (a >> (4 * i)) & 15; if e != 0 { assert!(seen >> e & 1 == 0, "chain tiles must differ"); seen |= 1 << e; } } }
        let nl = arr.len(); let masks: Vec<u32> = arr.iter().map(|&a| unsafe { _pext_u64(ge_mask(a, g) & LOW, LOW) } as u32).collect();
        let x = Blk::new(4, g, k, Some(masks), false);
        let cap = (16 * nl).next_power_of_two().max(64); let (mut keys, mut vals) = (vec![u64::MAX; cap], vec![(0u32, 0u8); cap]);
        for (i, &a) in arr.iter().enumerate() { for s in 0..8 {
            // t = a turned by s. The turn that brings t back onto a is the inverse of s: find it
            let t = fsym(a, s); let inv = (0..8).find(|&q| fsym(t, q) == a).unwrap();
            let mut p = (t.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & (cap - 1);
            loop { if keys[p] == t { break; } if keys[p] == u64::MAX { keys[p] = t; vals[p] = (i as u32, inv as u8); break; } p = (p + 1) & (cap - 1); } } }
        let cls_a = arr.iter().map(|&a| eq_cells(a, g as u64) != 0).collect();
        let msub: Vec<usize> = arr.iter().map(|&a| { let mut m = 0; while eq_cells(a, (g + m) as u64) != 0 { m += 1; } m }).collect();
        // survivors = the chain tiles above the gap at g+m: their cells
        let surv_mask: Vec<u64> = arr.iter().zip(&msub).map(|(&a, &m)| { let mut o = 0u64; for i in 0..16 { let e = ((a >> (4 * i)) & 15) as usize; if e > g + m { o |= 15u64 << (4 * i); } } o }).collect();
        Lab { x, g, k, nl, arr, keys, vals, hmask: cap - 1, outv, far, cls_a, next: None, ready: false, home: vec![true; nl], surv_mask, msub }
    }
    /// the board turned onto its listed arrangement, the arrangement, the turn (None = not listed)
    #[inline(always)] pub fn canon(&self, b: u64) -> Option<(u64, usize, usize)> { unsafe {
        let a = b & ge_mask(b, self.g); let mut p = (a.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & self.hmask;
        loop { let kk = *self.keys.get_unchecked(p); if kk == a { let (i, s) = *self.vals.get_unchecked(p); return Some((if s == 0 { b } else { fsym(b, s as usize) }, i as usize, s as usize)); }
            if kk == u64::MAX { return None; } p = (p + 1) & self.hmask; } } }
    /// value of the board after a winning move: 1 when two tiles 2^g are neighbours, `far` otherwise
    #[inline(always)] fn win_value(&self, b2: u64, cls_a: bool, b: u64, l: usize) -> f32 { let m = eq_cells(b2, self.g as u64);
        // home rule: the survivors stand as in a home arrangement and the winning move leaves them in place
        if !self.home[l] || (b2 ^ b) & self.surv_mask[l] != 0 { return self.far; }
        if self.ready && self.msub[l] >= 1 && self.surv_mask[l] != 0 && !self.cascade(b2, self.g as u64) { return self.far; }
        let near = if !cls_a { let t = eq_cells(b2, self.g as u64 + 1); (m & (((t << 1) & 0xEEEE) | ((t >> 1) & 0x7777) | ((t << 4) & 0xFFFF) | (t >> 4))) != 0 }
            else { (m & (m >> 1) & 0x7777) != 0 || (m & (m >> 4)) != 0 };
        if !near { self.far } else if cls_a { 1.0 } else { match &self.next { Some(nx) => nx.value(b2), None => 1.0 } } }
    /// Can the cascade run on this board? v = the value held by two tiles. Each move must merge the current pair
    /// (no other move, no spawn). It ends when no value is doubled; the last tile made must then be a neighbour of
    /// the smallest tile above it, when there is one (the chain goes on).
    fn cascade(&self, b: u64, v: u64) -> bool { unsafe {
        for d in 0..4 { let (b2, _) = self.x.mv(b, d); if b2 == b { continue; }
            if eq_cells(b2, v).count_ones() + 2 != eq_cells(b, v).count_ones() { continue; }      // this move did not merge the pair
            let up = eq_cells(b2, v + 1);
            if up.count_ones() >= 2 { if v + 1 < 15 && self.cascade(b2, v + 1) { return true; } continue; }
            // no pair left: the new tile v+1 must touch the next chain tile above it, if any
            let mut w = v + 2; let mut t = 0u32; while w <= 15 { t = eq_cells(b2, w); if t != 0 { break; } w += 1; }
            if t == 0 || (up & (((t << 1) & 0xEEEE) | ((t >> 1) & 0x7777) | ((t << 4) & 0xFFFF) | (t >> 4))) != 0 { return true; } }
        false } }
    /// the board with its chain tiles relabelled (see the head of the file), and the map of the values; None when the
    /// tiles of 2^g and more are not k pairwise distinct tiles
    pub fn relabel(g: usize, k: usize, b: u64) -> Option<(u64, [u8; 16])> {
        let mut seen = 0u32; let mut nb = 0;
        for i in 0..16 { let e = ((b >> (4 * i)) & 15) as usize; if e >= g { if seen >> e & 1 == 1 { return None; } seen |= 1 << e; nb += 1; } }
        if nb != k { return None; }
        let mut map = [0u8; 16]; for v in 0..16 { map[v] = v as u8; }
        let mut m = 0; while g + m < 16 && seen >> (g + m) & 1 == 1 { m += 1; }
        let mut next = g + m + 1;
        for v in g + m..16 { if seen >> v & 1 == 1 { if next > 14 { return None; } map[v] = next as u8; next += 1; } }
        Some((Self::apply(b, &map), map))
    }
    #[inline(always)] pub fn apply(b: u64, map: &[u8; 16]) -> u64 { let mut o = 0u64; for i in 0..16 { o |= (map[((b >> (4 * i)) & 15) as usize] as u64) << (4 * i); } o }
    #[inline(always)] unsafe fn move_value<T: Val>(&self, h: usize, a: &[T], b: u64, d: usize, cls_a: bool, l: usize) -> f32 {
        let (b2, win) = self.x.mv(b, d); if b2 == b { return -1.0; }
        if win { return self.win_value(b2, cls_a, b, l); }
        match self.canon(b2) { None => self.outv, Some((tb, l2, _)) => a.get_unchecked(self.x.rank(h, _pext_u64(tb, *self.x.fm.get_unchecked(l2))) * self.nl + l2).f() } }
    /// pass V with the move masks (as blkt::Blk::pass_v)
    /// pass A (values of the boards of layer h seen as afterstates); an empty v1 or v2 = a layer of zeros (above the cap)
    pub fn pass_a<T: Val>(&self, h: usize, v1: &[T], v2: &[T]) -> Vec<T> {
        let nl = self.nl; let n = self.x.n; let mut a = vec![T::default(); self.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        a.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| { let mut acc = vec![0f32; nl];
            for (q, row) in rows.chunks_mut(nl).enumerate() { let c = self.x.unrank(h, blk * rb + q); let mut ne = 0; acc.iter_mut().for_each(|y| *y = 0.0);
                for j in 0..n { if (c >> (4 * j)) & 15 != 0 { continue; } ne += 1;
                    if !v1.is_empty() { let p1 = self.x.rank(h + 1, c | 1 << (4 * j)); for (y, u) in acc.iter_mut().zip(&v1[p1 * nl..(p1 + 1) * nl]) { *y += 0.9 * u.f(); } }
                    if !v2.is_empty() { let p2 = self.x.rank(h + 2, c | 2 << (4 * j)); for (y, u) in acc.iter_mut().zip(&v2[p2 * nl..(p2 + 1) * nl]) { *y += 0.1 * u.f(); } } }
                let sc = if ne > 0 { 1.0 / ne as f32 } else { 0.0 }; for (o, y) in row.iter_mut().zip(&acc) { *o = T::of(*y * sc); } } });
        a
    }
    pub fn pass_v<T: Val>(&self, h: usize, a: &[T], eps: Option<f32>) -> (Vec<T>, Vec<u8>) {
        let nl = self.nl; let mut v0 = vec![T::default(); self.x.len(h) * nl]; let rb = (4096 / nl).max(1);
        let mut mk = vec![0u8; if eps.is_some() { v0.len() } else { 0 }];
        let body = |blk: usize, rows: &mut [T], mrows: &mut [u8]| { for (q, row) in rows.chunks_mut(nl).enumerate() { let c = self.x.unrank(h, blk * rb + q);
            for (l, o) in row.iter_mut().enumerate() { unsafe {
                let b = _pdep_u64(c, *self.x.fm.get_unchecked(l)) | *self.arr.get_unchecked(l); let mut best = 0f32; let mut vals = [-1f32; 4]; let ca = *self.cls_a.get_unchecked(l);
                for d in 0..4 { let v = self.move_value(h, a, b, d, ca, l); vals[d] = v; if v > best { best = v; } }
                *o = T::of(best);
                if let Some(e) = eps { if best > 0.0 { let (mut m, mut legal) = (0u8, 0u8);
                    for d in 0..4 { if vals[d] >= 0.0 { legal |= 1 << d; if vals[d] >= best - e { m |= 1 << d; } } }
                    if m != legal { *mrows.get_unchecked_mut(q * nl + l) = m; } } } } } } };
        if eps.is_some() { v0.par_chunks_mut(nl * rb).zip(mk.par_chunks_mut(nl * rb)).enumerate().for_each(|(blk, (rows, mrows))| body(blk, rows, mrows)); }
        else { v0.par_chunks_mut(nl * rb).enumerate().for_each(|(blk, rows)| body(blk, rows, &mut [])); }
        (v0, mk)
    }
    /// a real board of the table: (half-sum, arrangement, content of the relabelled and turned board, turn, value map)
    pub fn locate(&self, b: u64) -> Option<(usize, usize, u64, usize, [u8; 16])> {
        let (rb, map) = Self::relabel(self.g, self.k, b)?; let mut h = 0usize;
        for i in 0..16 { let e = ((rb >> (4 * i)) & 15) as usize; if e < self.g { h += hv(e); } }
        if h == 0 || h > self.x.hmax { return None; }
        let (tb, l, s) = self.canon(rb)?; Some((h, l, unsafe { _pext_u64(tb, self.x.fm[l]) }, s, map))
    }
    /// values of the four moves (left, right, up, down on the TURNED board); -1 = the move changes nothing
    pub fn moves<T: Val>(&self, h: usize, a: &[T], l: usize, c: u64) -> [f32; 4] { unsafe {
        let b = _pdep_u64(c, self.x.fm[l]) | self.arr[l]; let mut o = [-1f32; 4]; for d in 0..4 { o[d] = self.move_value(h, a, b, d, self.cls_a[l], l); } o } }
}

/// Sparse mask file of a layer: L{h}.bits = one bit per state (the state has advice), L{h}.nib = the masks of those
/// states (four bits each, in order), L{h}.cnt = number of states with advice before each block of 4096 states (u64).
pub fn write_sparse(dir: &str, h: usize, mk: &[u8]) -> u64 {
    let mut bits = vec![0u8; (mk.len() + 7) / 8]; bits.par_iter_mut().enumerate().for_each(|(i, y)| { for j in 0..8 { if 8 * i + j < mk.len() && mk[8 * i + j] != 0 { *y |= 1 << j; } } });
    let nz: Vec<u8> = mk.iter().copied().filter(|&m| m != 0).collect();
    let nib: Vec<u8> = (0..(nz.len() + 1) / 2).map(|i| nz[2 * i] | if 2 * i + 1 < nz.len() { nz[2 * i + 1] << 4 } else { 0 }).collect();
    let (mut cnt, mut acc) = (Vec::with_capacity(8 * (mk.len() / 4096 + 1)), 0u64);
    for blk in mk.chunks(4096) { cnt.extend_from_slice(&acc.to_le_bytes()); acc += blk.iter().filter(|&&m| m != 0).count() as u64; }
    std::fs::write(format!("{dir}/L{h}.bits"), &bits).unwrap(); std::fs::write(format!("{dir}/L{h}.nib"), &nib).unwrap(); std::fs::write(format!("{dir}/L{h}.cnt"), &cnt).unwrap();
    acc
}
/// Compressed sparse mask file of a layer: the bit stream and the nibble stream of write_sparse cut in chunks of 16 KiB,
/// each chunk one zstd frame. L{h}.zb and L{h}.zn hold the frames, L{h}.zi the chunk counts and the frame offsets
/// (u64), L{h}.cnt is as in write_sparse.
pub const ZCH: usize = 16384;
pub fn write_sparse_z(dir: &str, h: usize, mk: &[u8]) -> u64 {
    let n = mk.len();
    let n_blks = (n + 4095) / 4096;
    let mut bits = vec![0u8; (n + 7) / 8];
    let mut blk_cnts = vec![0u64; n_blks];
    bits.par_chunks_mut(512)
        .zip(blk_cnts.par_iter_mut())
        .enumerate()
        .for_each(|(blk, (b_chunk, cnt_out))| {
            let start = blk * 4096;
            let end = (start + 4096).min(n);
            let mut c = 0u64;
            for (bi, byte_out) in b_chunk.iter_mut().enumerate() {
                let base = start + bi * 8;
                let mut mask = 0u8;
                let lim = (end - base).min(8);
                for j in 0..lim {
                    if mk[base + j] != 0 {
                        mask |= 1u8 << j;
                        c += 1;
                    }
                }
                *byte_out = mask;
            }
            *cnt_out = c;
        });
    let mut cnt = Vec::with_capacity(8 * n_blks);
    let mut acc = 0u64;
    for &c in &blk_cnts {
        cnt.extend_from_slice(&acc.to_le_bytes());
        acc += c;
    }
    let nz_len = acc as usize;
    // Collect non-zero masks in large parallel chunks (no Vec realloc thrashing, 100% bit-exact order)
    let parts: Vec<Vec<u8>> = mk
        .par_chunks(1 << 18)
        .map(|ch| {
            let mut v = Vec::with_capacity(ch.len() / 2);
            for &m in ch {
                if m != 0 {
                    v.push(m);
                }
            }
            v
        })
        .collect();
    let mut nz = Vec::with_capacity(nz_len);
    for p in parts {
        nz.extend_from_slice(&p);
    }
    debug_assert_eq!(nz.len(), nz_len);
    let mut nib = vec![0u8; (nz_len + 1) / 2];
    nib.par_iter_mut().enumerate().for_each(|(i, out)| {
        let lo = nz[2 * i];
        let hi = if 2 * i + 1 < nz_len { nz[2 * i + 1] << 4 } else { 0 };
        *out = lo | hi;
    });
    let pack = |data: &[u8]| -> (Vec<u8>, Vec<u64>) { let fr: Vec<Vec<u8>> = data.par_chunks(ZCH).map(|c| crate::zs::compress(c, 3)).collect();
        let mut off = Vec::with_capacity(fr.len() + 1); let mut o = Vec::new(); for f in &fr { off.push(o.len() as u64); o.extend_from_slice(f); } off.push(o.len() as u64); (o, off) };
    let (zb, ob) = pack(&bits); let (zn, on) = pack(&nib);
    let mut zi: Vec<u8> = Vec::new(); zi.extend_from_slice(&((ob.len() - 1) as u64).to_le_bytes()); zi.extend_from_slice(&((on.len() - 1) as u64).to_le_bytes());
    for v in ob.iter().chain(on.iter()) { zi.extend_from_slice(&v.to_le_bytes()); }
    std::fs::write(format!("{dir}/L{h}.zb"), &zb).unwrap(); std::fs::write(format!("{dir}/L{h}.zn"), &zn).unwrap();
    std::fs::write(format!("{dir}/L{h}.zi"), &zi).unwrap(); std::fs::write(format!("{dir}/L{h}.cnt"), &cnt).unwrap();
    acc
}
/// A layer of a masked table. Z = the files of write_sparse_z (16 KB chunks); B = the block form of the data agent
/// (src/repr_zread.rs, L{h}.zk and L{h}.zo, 2026-11-21), used only where a table directory holds .zk files (the
/// converted copies in M/blkz): the same mask for every state, about ten times less work per lookup.
pub enum ZLayer { Z(ZLayerZ), B(crate::repr_zread::BlockZ) }
impl ZLayer {
    pub fn open(dir: &str, h: usize) -> Option<ZLayer> { if let Some(b) = crate::repr_zread::BlockZ::open(dir, h) { return Some(ZLayer::B(b)); } ZLayerZ::open(dir, h).map(ZLayer::Z) }
    #[inline] pub fn read(&self, i: usize) -> u8 { match self { ZLayer::Z(z) => z.read(i), ZLayer::B(b) => b.read(i) } }
}
extern "C" { fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32; }
static NEXT_ZL_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
const ZC_SLOTS: usize = 256; // 256 x 16 KiB = 4 MiB thread-local decompressed chunk cache!
struct ZCacheEntry { id: u64, key: u64, len: u32, raw: Box<[u8; ZCH]> }
struct ZCache { slots: Vec<ZCacheEntry>, comp: Vec<u8> }
impl ZCache {
    fn new() -> Self {
        let slots = (0..ZC_SLOTS).map(|_| ZCacheEntry { id: 0, key: 0, len: 0, raw: vec![0u8; ZCH].into_boxed_slice().try_into().unwrap() }).collect();
        ZCache { slots, comp: Vec::with_capacity(ZCH + 1024) }
    }
    #[inline] fn get<'a>(&'a mut self, id: u64, key: u64, f: &std::fs::File, off: &[u64], c: usize) -> (&'a [u8; ZCH], usize) {
        use std::os::unix::fs::FileExt;
        let idx = ((id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ key.wrapping_mul(0xBF58_476D_1CE4_E5B9)) as usize) & (ZC_SLOTS - 1);
        let e = &mut self.slots[idx];
        if e.id == id && e.key == key { return (&e.raw, e.len as usize); }
        let n = if c + 1 >= off.len() { 0 } else {
            let clen = (off[c + 1] - off[c]) as usize;
            if self.comp.len() < clen { self.comp.resize(clen, 0); }
            f.read_exact_at(&mut self.comp[..clen], off[c]).unwrap();
            crate::zs::decompress(&self.comp[..clen], &mut e.raw[..])
        };
        e.id = id; e.key = key; e.len = n as u32;
        (&e.raw, n)
    }
}
thread_local! { static ZC: std::cell::RefCell<ZCache> = std::cell::RefCell::new(ZCache::new()); }

pub struct ZLayerZ { id: u64, zb: std::fs::File, zn: std::fs::File, cnt: Vec<u64>, ob: Vec<u64>, on: Vec<u64> }
impl ZLayerZ {
    /// the layer h of a directory, None when it has no compressed files
    pub fn open(dir: &str, h: usize) -> Option<ZLayerZ> {
        use std::os::unix::io::AsRawFd;
        let open = |e: &str| { let f = format!("{dir}/L{h}.{e}"); match std::fs::File::open(&f) { Ok(x) => Some(x), Err(er) if er.kind() == std::io::ErrorKind::NotFound => None, Err(er) => panic!("{f}: {er}") } };
        let (zb, zn) = (open("zb")?, open("zn")?);
        let cnt_path = format!("{dir}/L{h}.cnt");
        let cnt_bytes = match std::fs::read(&cnt_path) {
            Ok(b) => b,
            Err(er) if er.kind() == std::io::ErrorKind::NotFound => return None,
            Err(er) => panic!("{cnt_path}: {er}"),
        };
        let cnt: Vec<u64> = cnt_bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        for f in [&zb, &zn] { unsafe { posix_fadvise(f.as_raw_fd(), 0, 0, 1); } }
        let zi: Vec<u64> = std::fs::read(format!("{dir}/L{h}.zi")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (nb, nn) = (zi[0] as usize, zi[1] as usize); assert!(zi.len() == 2 + nb + 1 + nn + 1);
        let id = NEXT_ZL_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(ZLayerZ { id, zb, zn, cnt, ob: zi[2..3 + nb].to_vec(), on: zi[3 + nb..].to_vec() }) }
    pub fn read(&self, i: usize) -> u8 {
        ZC.with(|cell| {
            let mut zc = cell.borrow_mut();
            let byte = i / 8;
            let bc = byte / ZCH;
            let inb = byte % ZCH;
            let before = {
                let (raw, n) = zc.get(self.id, (bc as u64) << 1, &self.zb, &self.ob, bc);
                if inb >= n || (raw[inb] >> (i % 8)) & 1 == 0 { return 0; }
                let blk = i / 4096;
                let bs = (blk * 512) % ZCH;
                let mut acc = (raw[inb] & ((1u8 << (i % 8)) - 1)).count_ones();
                let mut j = bs;
                while j + 8 <= inb {
                    acc += u64::from_le_bytes(raw[j..j + 8].try_into().unwrap()).count_ones();
                    j += 8;
                }
                while j < inb { acc += raw[j].count_ones(); j += 1; }
                acc
            };
            let blk = i / 4096;
            let k = self.cnt[blk] as usize + before as usize;
            let nc = (k / 2) / ZCH;
            let (raw2, n2) = zc.get(self.id, ((nc as u64) << 1) | 1, &self.zn, &self.on, nc);
            assert!((k / 2) % ZCH < n2);
            (raw2[(k / 2) % ZCH] >> (4 * (k & 1))) & 15
        })
    }
}

/// the mask of state i from the sparse files of its layer
pub fn read_sparse(f: &(std::fs::File, std::fs::File, std::fs::File), i: usize) -> u8 {
    use std::os::unix::fs::FileExt;
    let blk = i / 4096; let mut buf = [0u8; 512]; let off = (blk * 512) as u64; let n = f.0.read_at(&mut buf, off).unwrap(); let r = i % 4096;
    if r / 8 >= n || buf[r / 8] >> (r % 8) & 1 == 0 { return 0; }
    let mut before = 0u32; for j in 0..r / 8 { before += buf[j].count_ones(); } before += (buf[r / 8] & ((1u8 << (r % 8)) - 1)).count_ones();
    let mut c8 = [0u8; 8]; f.2.read_exact_at(&mut c8, (8 * blk) as u64).unwrap(); let k = u64::from_le_bytes(c8) as usize + before as usize;
    let mut b1 = [0u8; 1]; f.1.read_exact_at(&mut b1, (k / 2) as u64).unwrap(); (b1[0] >> (4 * (k & 1))) & 15
}

/// Reader of a labelled move-mask table (blkl --maskout DIR)
pub struct LabMask { pub t: Lab, files: Vec<Option<std::fs::File>>, sparse: Vec<Option<(std::fs::File, std::fs::File, std::fs::File)>>, zl: Vec<Option<ZLayer>>, pub eps: f32 }
impl LabMask {
    pub fn open(dir: &str) -> LabMask {
        let meta = std::fs::read_to_string(format!("{dir}/meta.txt")).unwrap(); let p: Vec<&str> = meta.split_whitespace().collect();
        let (g, k): (usize, usize) = (p[0].parse().unwrap(), p[1].parse().unwrap());
        let arrs: Vec<u64> = std::fs::read(format!("{dir}/arr.bin")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let t = Lab::new(g, k, &arrs, 0.0, 0.0); assert!(t.nl == p[2].parse::<usize>().unwrap());
        // a missing file = no such layer; any other error (too many open files) must not pass as "no advice"
        let open = |f: String| match std::fs::File::open(&f) { Ok(x) => Some(x), Err(e) if e.kind() == std::io::ErrorKind::NotFound => None, Err(e) => panic!("{f}: {e}") };
        let files = (0..=t.x.hmax).map(|h| open(format!("{dir}/L{h}.bin"))).collect();
        let op = |h: usize, e: &str| open(format!("{dir}/L{h}.{e}"));
        let sparse = (0..=t.x.hmax).map(|h| match (op(h, "bits"), op(h, "nib"), op(h, "cnt")) { (Some(a), Some(b), Some(c)) => Some((a, b, c)), _ => None }).collect();
        let zl = (0..=t.x.hmax).map(|h| ZLayer::open(dir, h)).collect();
        LabMask { t, files, sparse, zl, eps: p[3].parse().unwrap() }
    }
    /// `after(d)` = the real board after the caller's move d. Some(mask per caller direction) when the table has advice
    pub fn advise(&self, b: u64, after: impl Fn(usize) -> u64) -> Option<[bool; 4]> { unsafe {
        use std::os::unix::fs::FileExt;
        let (h, l, c, s, map) = self.t.locate(b)?; let i = self.t.x.rank(h, c) * self.t.nl + l;
        let mask = if let Some(z) = self.zl[h].as_ref() { z.read(i) } else if let Some(sp) = self.sparse[h].as_ref() { read_sparse(sp, i) } else { let f = self.files[h].as_ref()?; let mut buf = [0u8; 1];
            f.read_exact_at(&mut buf, (i / 2) as u64).unwrap(); (buf[0] >> (4 * (i & 1))) & 15 };
        if mask == 0 { return None; }
        let rb = Lab::apply(b, &map); let tb = if s == 0 { rb } else { fsym(rb, s) }; let mut out = [false; 4]; let mut any = false;
        for d2 in 0..4 { if mask >> d2 & 1 == 0 { continue; } let ta = self.t.x.mv(tb, d2).0;
            for d in 0..4 { let z = after(d); if z == b { continue; } let rz = Lab::apply(z, &map); if (if s == 0 { rz } else { fsym(rz, s) }) == ta { out[d] = true; any = true; } } }
        if any { Some(out) } else { None } } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ge_mask_all_g3_to_g11() {
        // Pack all 16 nibble values 0..=15 into one 64-bit board: cell i holds nibble i
        let mut b = 0u64;
        for i in 0..16u64 {
            b |= i << (4 * i);
        }
        for g in 3..=11usize {
            let m = ge_mask(b, g);
            let mut expected = 0u64;
            for i in 0..16u64 {
                if (i as usize) >= g {
                    expected |= 0xFu64 << (4 * i);
                }
            }
            assert_eq!(m, expected, "ge_mask mismatch for g={g}");
        }
    }
}
