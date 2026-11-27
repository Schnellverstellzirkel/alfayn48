//! chainstore (architecture agent, 2026-11-24): the play-time reader of Lean's chain cut, in the format data chose.
//!
//! A scale (chain level L, free tiles below 2^G) holds the kept boards of that level. Keys: a minimal perfect hash over
//! the canonical boards (BBHash, gamma 2, levels of 64-byte blocks: word 0 is the rank of the block, words 1..8 hold 448
//! bits, so a probed hash level is one cache line). Values: one u32 a board, a (32 - b)-bit fingerprint and a b-bit value
//! (code b = 12, 14 or 16, v = c / (2^b - 1); code 0 is 12, data's choice), or one u64 a board, a 32-bit fingerprint and the
//! f32 value (code 1, for exact tests). Below
//! the cut, a bag table per scale: class key -> mean value, exact keys, open addressing.
//!
//! The read (`leaf`) is data's repr_store2ply (scheme 0, Full: G = g0 - L with g0 = 8, symmetric canonical form, bag key =
//! canonical arrangement of the tiles of 2^G and up plus the counts of the smaller tiles) or Lean's minitail laboratory
//! (scheme 1, Lab: G = g0 - L with g0 = 5, no symmetry, minitail's bag key, the last scale reads every board):
//!  - a dead board is 0;
//!  - a board with every level 1..G-1 among its tiles below 2^G (no gap) reads the store, else the bag, else 0;
//!  - a board with a gap (j = its lowest missing level) that sits near the chain (G - j <= d, Lean's d; data's S2P_D is
//!    d - 1) or at the last scale: Full reads the store unshifted first, Lab reads it like a board with no gap;
//!  - otherwise, and on that store miss in Full, every tile above j goes one exponent lower and the board is read one
//!    scale lower; past the last scale, or at a scale with no file, 0.
//! Membership is up to the fingerprint: a board outside the store reads a wrong stored value with chance 2^-(32-b) (2^-20 at b = 12).
use std::io::Write;

#[inline(always)] pub fn mix(mut x: u64) -> u64 { x ^= x >> 30; x = x.wrapping_mul(0xbf58476d1ce4e5b9); x ^= x >> 27; x = x.wrapping_mul(0x94d049bb133111eb); x ^ (x >> 31) }
#[inline(always)] fn fpb(k: u64, bits: u32) -> u32 { (mix(k ^ 0xa5a5_5a5a_c3c3_3c3c) >> (64 - bits)) as u32 }
#[inline(always)] fn fp32(k: u64) -> u32 { (mix(k ^ 0xa5a5_5a5a_c3c3_3c3c) >> 32) as u32 }
/// the 12-bit value code, the same f32 arithmetic as repr_store2ply's u12 arm
#[inline(always)] pub fn q12(v: f32) -> u32 { (v.clamp(0.0, 1.0) * 4095.0).round() as u32 }
#[inline(always)] pub fn dq12(c: u32) -> f32 { c as f32 / 4095.0 }
/// the b-bit value code (b = 12 is q12 and dq12)
#[inline(always)] pub fn qb(v: f32, b: u32) -> u32 { (v.clamp(0.0, 1.0) * ((1u32 << b) - 1) as f32).round() as u32 }
#[inline(always)] pub fn dqb(c: u32, b: u32) -> f32 { c as f32 / ((1u32 << b) - 1) as f32 }
/// the value bits of a code (0 for the f32 code)
pub fn code_bits(code: u32) -> u32 { match code { 0 | 12 => 12, 1 => 0, b @ (4 | 14 | 16) => b, c => panic!("value code {c}") } }

#[inline(always)] fn zero_nib(x: u64) -> bool { (x.wrapping_sub(0x1111_1111_1111_1111) & !x & 0x8888_8888_8888_8888) != 0 }
/// a legal move exists: an empty cell, or two equal tiles side by side in a row or a column
#[inline(always)] pub fn has_move(b: u64) -> bool { zero_nib(b) || zero_nib((b ^ (b >> 4)) | 0xF000_F000_F000_F000) || zero_nib((b ^ (b >> 16)) | 0xFFFF_0000_0000_0000) }
/// the lowest level 1..g-1 absent from the board, 0 when every one is present
#[inline(always)] pub fn lowest_missing(b: u64, g: u32) -> u32 { let mut p = 0u32; let mut x = b; for _ in 0..16 { p |= 1 << (x & 15); x >>= 4; }
    let m = ((1u32 << g) - 2) & !p; if m == 0 { 0 } else { m.trailing_zeros() } }
/// every tile above 2^j one exponent lower
#[inline(always)] pub fn shift(b: u64, j: u32) -> u64 { const L: u64 = 0x0F0F_0F0F_0F0F_0F0F; const O: u64 = 0x0101_0101_0101_0101; let add = (127 - j as u64) * O;
    let (lo, hi) = (b & L, (b >> 4) & L); (lo - (((lo + add) >> 7) & O)) | ((hi - (((hi + add) >> 7) & O)) << 4) }
#[inline(always)] fn mcol(b: u64) -> u64 { ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12) }
#[inline(always)] fn mrow(b: u64) -> u64 { (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | (b << 48) }
#[inline(always)] fn transp(b: u64) -> u64 { let a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12);
    (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24) }
/// the least of the eight turns of the board (the same set as blkt::fsym over k = 0..8)
#[inline(always)] pub fn canon8(b: u64) -> u64 { let t = transp(b); let (b1, t1) = (mcol(b), mcol(t));
    b.min(b1).min(mrow(b)).min(mrow(b1)).min(t).min(t1).min(mrow(t)).min(mrow(t1)) }

/// data's bag key: the canonical arrangement of the tiles of 2^g and up, and the counts of the smaller tiles (nibble e, 0 = empty cells)
#[inline(always)] pub fn bagkey_full(b: u64, g: u32) -> (u64, u64) { let (mut arr, mut cnt) = (0u64, 0u64);
    for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g as u64 { arr |= e << (4 * i); } else { cnt += 1 << (4 * e); } } (canon8(arr), cnt) }
/// minitail's bag key: the placement (7 - the row-1 cell of the fixed 2^g), row 1 exact, the counts of cells 8..16 for every value below 2^g0
#[inline(always)] pub fn bagkey_lab(b: u64, g: u32, g0: u32) -> (u64, u64) { let nib = |c: usize| (b >> (4 * c)) & 15; let c = (4..8).find(|&c| nib(c) == g as u64).unwrap_or(7);
    let mut k = (7 - c) as u64; for c in 4..8 { k = k * 17 + nib(c); } let mut cnt = [0u64; 16]; for c in 8..16 { cnt[nib(c) as usize] += 1; }
    for v in 0..g0 as usize { k = k * 17 + cnt[v]; } (k, 0) }

#[repr(C, align(64))] #[derive(Clone, Copy, Default)] pub struct Blk(pub [u64; 8]);
const BB: u64 = 448;
const SEED: u64 = 0x9e37_79b9_7f4a_7c15;
#[inline(always)] fn hpos(k: u64, level: usize, m: u64) -> u64 { ((mix(k ^ (level as u64 + 1).wrapping_mul(SEED)) as u128 * m as u128) >> 64) as u64 }
/// BBHash with the rank inside each block
#[derive(Default)] pub struct Mph { pub lv: Vec<(u32, u32)>, pub blk: Vec<Blk>, pub rest: Vec<(u64, u64)>, pub n: usize }
impl Mph {
    pub fn build(keys: &[u64], gamma: f64) -> Mph { // distinct keys
        let mut cur: Vec<u64> = keys.to_vec(); let mut m = Mph { n: keys.len(), ..Default::default() }; let mut rank = 0u64;
        for level in 0..40usize { if cur.is_empty() { break; }
            let nb = ((cur.len() as f64 * gamma / BB as f64).ceil() as usize).max(1); let mb = nb as u64 * BB;
            let (mut a, mut c) = (vec![0u64; nb * 7], vec![0u64; nb * 7]);
            for &k in &cur { let i = hpos(k, level, mb) as usize; let (w, s) = (i / 64, i % 64); if a[w] >> s & 1 == 1 { c[w] |= 1 << s; } else { a[w] |= 1 << s; } }
            for i in 0..a.len() { a[i] &= !c[i]; }
            cur.retain(|&k| { let i = hpos(k, level, mb) as usize; a[i / 64] >> (i % 64) & 1 == 0 });
            m.lv.push((m.blk.len() as u32, nb as u32));
            for bi in 0..nb { let mut x = Blk::default(); x.0[0] = rank; for w in 0..7 { x.0[1 + w] = a[bi * 7 + w]; rank += a[bi * 7 + w].count_ones() as u64; } m.blk.push(x); } }
        cur.sort_unstable(); for &k in &cur { m.rest.push((k, rank)); rank += 1; }
        assert_eq!(rank as usize, keys.len()); m }
    /// the rank of a member key; for another key some rank, or None
    #[inline(always)] pub fn find(&self, k: u64) -> Option<usize> {
        for (level, &(b0, nb)) in self.lv.iter().enumerate() { let i = hpos(k, level, nb as u64 * BB); let x = &self.blk[b0 as usize + (i / BB) as usize].0;
            let o = (i % BB) as u32; let w = 1 + (o >> 6) as usize; let s = o & 63;
            if x[w] >> s & 1 != 0 { let mut r = x[0]; for j in 1..w { r += x[j].count_ones() as u64; } r += (x[w] & ((1u64 << s) - 1)).count_ones() as u64; return Some(r as usize); } }
        if self.rest.is_empty() { return None; }
        self.rest.binary_search_by_key(&k, |e| e.0).ok().map(|p| self.rest[p].1 as usize) }
    /// the blocks of hash levels 0 .. levels-1 for key k
    #[inline(always)] pub fn prefetch(&self, k: u64, levels: usize) { for (level, &(b0, nb)) in self.lv.iter().enumerate().take(levels) { let i = hpos(k, level, nb as u64 * BB);
        #[cfg(target_arch = "x86_64")] unsafe { std::arch::x86_64::_mm_prefetch(self.blk.as_ptr().add(b0 as usize + (i / BB) as usize) as *const i8, std::arch::x86_64::_MM_HINT_T0); } } }
    pub fn bytes(&self) -> usize { 64 * self.blk.len() + 16 * self.rest.len() + 8 * self.lv.len() }
}

#[derive(Clone, Copy, Default)] pub struct BagE { pub k1: u64, pub k2: u64, pub v: f32, pub used: u32 }
#[derive(Default)] pub struct Scale { pub present: bool, pub g: u32, pub vb: u32, pub mph: Mph, pub v12: Vec<u32>, pub v32: Vec<u64>, pub bag: Vec<BagE> }
impl Scale {
    #[inline(always)] pub fn get(&self, k: u64) -> Option<f32> { let r = self.mph.find(k)?; self.slot(r, k) }
    /// the value at rank r when its fingerprint is k's
    #[inline(always)] pub fn slot(&self, r: usize, k: u64) -> Option<f32> {
        if !self.v12.is_empty() { let s = self.v12[r]; let b = self.vb; if s >> b == fpb(k, 32 - b) { Some(dqb(s & ((1 << b) - 1), b)) } else { None } }
        else { let s = self.v32[r]; if (s >> 32) as u32 == fp32(k) { Some(f32::from_bits(s as u32)) } else { None } } }
    #[inline(always)] pub fn prefetch_slot(&self, r: usize) { #[cfg(target_arch = "x86_64")] unsafe { let p = if !self.v12.is_empty() { self.v12.as_ptr().add(r) as *const i8 } else { self.v32.as_ptr().add(r) as *const i8 };
        std::arch::x86_64::_mm_prefetch(p, std::arch::x86_64::_MM_HINT_T0); } }
    #[inline(always)] pub fn prefetch_bag(&self, k1: u64, k2: u64) { if self.bag.is_empty() { return; } let i = (mix(k1 ^ mix(k2 ^ 0x51ed)) as usize) & (self.bag.len() - 1);
        #[cfg(target_arch = "x86_64")] unsafe { std::arch::x86_64::_mm_prefetch(self.bag.as_ptr().add(i) as *const i8, std::arch::x86_64::_MM_HINT_T0); } }
    #[inline(always)] pub fn bag(&self, k1: u64, k2: u64) -> Option<f32> { if self.bag.is_empty() { return None; } let mask = self.bag.len() - 1;
        let mut i = (mix(k1 ^ mix(k2 ^ 0x51ed)) as usize) & mask; loop { let e = &self.bag[i]; if e.used == 0 { return None; } if e.k1 == k1 && e.k2 == k2 { return Some(e.v); } i = (i + 1) & mask; } }
    pub fn bytes(&self) -> (usize, usize) { (self.mph.bytes() + 4 * self.v12.len() + 8 * self.v32.len(), 24 * self.bag.len()) }
}
/// the input of one scale: (canonical board, value; NaN = not stored), (bag key 1, bag key 2, mean value)
#[derive(Default)] pub struct ScaleIn { pub present: bool, pub keep: Vec<(u64, f32)>, pub bag: Vec<(u64, u64, f32)> }
pub struct ChainStore { pub scheme: u32, pub g0: u32, pub d: u32, pub code: u32, pub sc: Vec<Scale> }
impl ChainStore {
    /// scheme 0 Full / 1 Lab; d = Lean's near distance (0 = none); code 0 or 12, 14, 16: b-bit values and (32-b)-bit fingerprints; 1: f32 and fp32
    pub fn build(scheme: u32, g0: u32, d: u32, code: u32, ins: Vec<ScaleIn>) -> ChainStore {
        let mut sc = Vec::new(); let vb = code_bits(code);
        for (l, si) in ins.into_iter().enumerate() { let mut s = Scale { present: si.present, g: g0 - l as u32, vb, ..Default::default() };
            let mut kv: Vec<(u64, f32)> = si.keep.into_iter().filter(|x| !x.1.is_nan()).collect(); kv.sort_unstable_by_key(|x| x.0);
            kv.dedup_by(|a, b| { if a.0 == b.0 { assert!(a.1.to_bits() == b.1.to_bits(), "key {:016x} with two values", a.0); true } else { false } });
            let keys: Vec<u64> = kv.iter().map(|x| x.0).collect(); s.mph = Mph::build(&keys, 2.0);
            if vb > 0 { s.v12 = vec![0; keys.len()]; for &(k, v) in &kv { let r = s.mph.find(k).unwrap(); s.v12[r] = fpb(k, 32 - vb) << vb | qb(v, vb); } }
            else { s.v32 = vec![0; keys.len()]; for &(k, v) in &kv { let r = s.mph.find(k).unwrap(); s.v32[r] = (fp32(k) as u64) << 32 | v.to_bits() as u64; } }
            if !si.bag.is_empty() { let cap = (2 * si.bag.len()).next_power_of_two(); s.bag = vec![BagE::default(); cap];
                for &(k1, k2, v) in &si.bag { let v = if vb > 0 { dqb(qb(v, vb), vb) } else { v }; let mut i = (mix(k1 ^ mix(k2 ^ 0x51ed)) as usize) & (cap - 1);
                    while s.bag[i].used != 0 { assert!(!(s.bag[i].k1 == k1 && s.bag[i].k2 == k2), "bag key twice"); i = (i + 1) & (cap - 1); } s.bag[i] = BagE { k1, k2, v, used: 1 }; } }
            sc.push(s); }
        ChainStore { scheme, g0, d, code, sc } }
    #[inline(always)] pub fn canon(&self, b: u64) -> u64 { if self.scheme == 0 { canon8(b) } else { b } }
    #[inline(always)] pub fn bagkey(&self, b: u64, g: u32) -> (u64, u64) { if self.scheme == 0 { bagkey_full(b, g) } else { bagkey_lab(b, g, self.g0) } }
    /// the value of a board after the spawn, read at scale l0
    #[inline] pub fn leaf(&self, b: u64, l0: usize) -> f32 {
        if !has_move(b) { return 0.0; }
        let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;
        loop { let Some(s) = self.sc.get(l) else { return 0.0 }; if !s.present { return 0.0; }
            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);
            if j == 0 || (lab && near) { if let Some(v) = s.get(self.canon(b)) { return v; } let (k1, k2) = self.bagkey(b, g); return s.bag(k1, k2).unwrap_or(0.0); }
            if near { if let Some(v) = s.get(self.canon(b)) { return v; } }
            b = shift(b, j); l += 1; } }
    /// `leaf`, with None where no stored value reads the board (`leaf` reads 0 there); a dead board is Some(0)
    #[inline] pub fn leaf_found(&self, b: u64, l0: usize) -> Option<f32> {
        if !has_move(b) { return Some(0.0); }
        let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;
        loop { let s = self.sc.get(l)?; if !s.present { return None; }
            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);
            if j == 0 || (lab && near) { if let Some(v) = s.get(self.canon(b)) { return Some(v); } let (k1, k2) = self.bagkey(b, g); return s.bag(k1, k2); }
            if near { if let Some(v) = s.get(self.canon(b)) { return Some(v); } }
            b = shift(b, j); l += 1; } }
    /// the store holds a board to move: the scale it resolves to (through the gap shift, as `leaf`) has its value stored; a bag
    /// read does not count, and a dead board is not held
    #[inline] pub fn held(&self, b: u64, l0: usize) -> bool {
        if !has_move(b) { return false; }
        let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;
        loop { let Some(s) = self.sc.get(l) else { return false }; if !s.present { return false; }
            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);
            if j == 0 || (lab && near) { return s.get(self.canon(b)).is_some(); }
            if near && s.get(self.canon(b)).is_some() { return true; }
            b = shift(b, j); l += 1; } }
    /// the 2-ply read of a board to move at scale l0 of the Full scheme, as data's repr_store2ply: per move, the expectation over
    /// the spawns (2 at 0.9, 4 at 0.1, cells in order) of the leaf values; 1 when the afterstate holds 2^(15-l0) or the dup cascade
    /// from 2^(10-l0); -1 for an illegal move. Second array: the spawn weight that a stored value reads (1 for won and illegal moves).
    pub fn moves2(&self, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) { self.moves2x(None, b, l0, mv) }
    /// moves2 with a second store fr read for values only (data's fringe, boards below the cut) on a child this store has no value for
    pub fn moves2x(&self, fr: Option<&ChainStore>, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) {
        let (target, dup) = (15 - l0 as u64, 10 - l0 as u64); let (mut q, mut f) = ([-1f64; 4], [1f64; 4]);
        for d in 0..4 { let a = mv(b, d); if a == b { continue; }
            if (0..16).any(|i| (a >> (4 * i)) & 15 == target) || crate::blku::doubled_t(a, dup, target) { q[d] = 1.0; continue; }
            let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64; let (mut s, mut w) = (0f64, 0f64);
            for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; }
                for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { let c = a | tile << (4 * i); if let Some(v) = self.leaf_found(c, l0).or_else(|| fr.and_then(|f| f.leaf_found(c, l0))) { s += p / ne * v as f64; w += p / ne; } } }
            q[d] = s; f[d] = w; }
        (q, f) }
    /// where a leaf would be read
    /// where a live board is read, with no memory access: (kind, scale, board at that scale, its gap level). Kind 0: 0;
    /// 1: the store, then the bag, then 0; 2: the store, then the board shifted at j and read one scale lower (Full, near or last)
    #[inline(always)] fn resolve(&self, b: u64, l0: usize) -> (u8, usize, u64, u32) { let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;
        loop { let Some(s) = self.sc.get(l) else { return (0, 0, 0, 0) }; if !s.present { return (0, 0, 0, 0); }
            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);
            if j == 0 || (lab && near) { return (1, l, b, 0); } if near { return (2, l, b, j); } b = shift(b, j); l += 1; } }
    /// `leaf` for many boards at once (the leaves of a search node): every key is placed first and its first PF hash levels
    /// prefetched, then the ranks are found and the value slots prefetched, then the values are read. The same values as `leaf`.
    pub fn leaf_batch<const PF: usize, const BAGPF: bool>(&self, bs: &[u64], l0: usize, out: &mut [f32]) { const C: usize = 64;
        for (cb, co) in bs.chunks(C).zip(out.chunks_mut(C)) { let n = cb.len();
            let (mut kind, mut sc, mut bd, mut jj, mut key, mut rk) = ([0u8; C], [0usize; C], [0u64; C], [0u32; C], [0u64; C], [usize::MAX; C]);
            for i in 0..n { let b = cb[i]; if !has_move(b) { continue; } let (k, s, x, j) = self.resolve(b, l0); kind[i] = k; if k == 0 { continue; }
                sc[i] = s; bd[i] = x; jj[i] = j; key[i] = self.canon(x); self.sc[s].mph.prefetch(key[i], PF); }
            let mut bk = [(0u64, 0u64); C];
            for i in 0..n { if kind[i] == 0 { continue; } let s = &self.sc[sc[i]]; match s.mph.find(key[i]) { Some(r) => { rk[i] = r; s.prefetch_slot(r); }
                None => if kind[i] == 1 && BAGPF { bk[i] = self.bagkey(bd[i], s.g); s.prefetch_bag(bk[i].0, bk[i].1); } } }
            for i in 0..n { co[i] = match kind[i] { 0 => 0.0, k => { let s = &self.sc[sc[i]]; match if rk[i] != usize::MAX { s.slot(rk[i], key[i]) } else { None } { Some(v) => v,
                None => if k == 1 { let (k1, k2) = if BAGPF && rk[i] == usize::MAX { bk[i] } else { self.bagkey(bd[i], s.g) }; s.bag(k1, k2).unwrap_or(0.0) } else { self.leaf(shift(bd[i], jj[i]), sc[i] + 1) } } } }; } } }
    pub fn bytes(&self) -> (usize, usize, usize) { let mut t = (0, 0, 0); for s in &self.sc { let (a, b) = s.bytes(); t.0 += a; t.1 += b; t.2 += s.mph.n; } t }

    pub fn save(&self, path: &str) -> std::io::Result<()> { let mut o = std::io::BufWriter::new(std::fs::File::create(path)?);
        let w32 = |o: &mut std::io::BufWriter<std::fs::File>, x: u32| o.write_all(&x.to_le_bytes()); let w64 = |o: &mut std::io::BufWriter<std::fs::File>, x: u64| o.write_all(&x.to_le_bytes());
        o.write_all(b"G2048CS2")?; for x in [self.scheme, self.g0, self.d, self.code, self.sc.len() as u32] { w32(&mut o, x)?; }
        for s in &self.sc { w32(&mut o, s.present as u32)?; w32(&mut o, s.g)?; w64(&mut o, s.mph.n as u64)?; w32(&mut o, s.mph.lv.len() as u32)?;
            for &(a, b) in &s.mph.lv { w32(&mut o, a)?; w32(&mut o, b)?; }
            w64(&mut o, s.mph.blk.len() as u64)?; for x in &s.mph.blk { for &y in &x.0 { w64(&mut o, y)?; } }
            w64(&mut o, s.mph.rest.len() as u64)?; for &(a, b) in &s.mph.rest { w64(&mut o, a)?; w64(&mut o, b)?; }
            w64(&mut o, s.v12.len() as u64)?; for &x in &s.v12 { w32(&mut o, x)?; } w64(&mut o, s.v32.len() as u64)?; for &x in &s.v32 { w64(&mut o, x)?; }
            w64(&mut o, s.bag.len() as u64)?; for e in &s.bag { w64(&mut o, e.k1)?; w64(&mut o, e.k2)?; w32(&mut o, e.v.to_bits())?; w32(&mut o, e.used)?; } }
        o.flush() }
    pub fn load(path: &str) -> anyhow::Result<ChainStore> { let d = std::fs::read(path)?; anyhow::ensure!(d.len() >= 28 && &d[0..8] == b"G2048CS2", "{path}: not a chain store");
        let r32 = |p: &mut usize| { let x = u32::from_le_bytes(d[*p..*p + 4].try_into().unwrap()); *p += 4; x }; let r64 = |p: &mut usize| { let x = u64::from_le_bytes(d[*p..*p + 8].try_into().unwrap()); *p += 8; x };
        let mut p = 8usize; let (scheme, g0, dd, code, ns) = (r32(&mut p), r32(&mut p), r32(&mut p), r32(&mut p), r32(&mut p));
        let mut sc = Vec::new(); let vb = code_bits(code);
        for _ in 0..ns { let mut s = Scale { present: r32(&mut p) != 0, g: r32(&mut p), vb, ..Default::default() }; s.mph.n = r64(&mut p) as usize;
            let nl = r32(&mut p); for _ in 0..nl { let a = r32(&mut p); let b = r32(&mut p); s.mph.lv.push((a, b)); }
            let nb = r64(&mut p) as usize; s.mph.blk = vec![Blk::default(); nb]; for x in s.mph.blk.iter_mut() { for y in x.0.iter_mut() { *y = r64(&mut p); } }
            let nr = r64(&mut p) as usize; for _ in 0..nr { let a = r64(&mut p); let b = r64(&mut p); s.mph.rest.push((a, b)); }
            let n12 = r64(&mut p) as usize; s.v12 = (0..n12).map(|_| r32(&mut p)).collect(); let n32 = r64(&mut p) as usize; s.v32 = (0..n32).map(|_| r64(&mut p)).collect();
            let nbag = r64(&mut p) as usize; s.bag = (0..nbag).map(|_| BagE { k1: r64(&mut p), k2: r64(&mut p), v: f32::from_bits(r32(&mut p)), used: r32(&mut p) }).collect();
            sc.push(s); }
        anyhow::ensure!(p == d.len(), "{path}: {} bytes left", d.len() - p);
        Ok(ChainStore { scheme, g0, d: dd, code, sc }) }
}
