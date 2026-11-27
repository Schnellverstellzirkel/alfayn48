//! n-tuple value network on the CPU: the same function as `value()` in kernels/td.cu.
use crate::board::*;

pub const PATS_4X6: [&str; 4] = ["012345", "456789", "012456", "45689a"];
pub const PATS_8X6: [&str; 8] = ["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"];
pub const PATS_4X7: [&str; 4] = ["0123456", "456789a", "0124568", "45689ad"];
pub fn patterns(net: &str) -> Vec<&'static str> {
    match net { "8x6" => PATS_8X6.to_vec(), "4x7" => PATS_4X7.to_vec(), "4x6" => PATS_4X6.to_vec(), _ => panic!("unknown net {net}") }
}

/// `sumsplits` and `tight` choose the rule of the late tables of a file with 3 or more stages, as -DSUMSPLIT and -DTIGHT
/// do in td.cu. They are read from G2048_SUMSPLIT (one tile sum or a rising list "S1,S2,...") and G2048_TIGHT when the
/// network is loaded (empty and -1 = off: the published rule).
/// `fast8`: the network is the 8x6 one, so `v` uses the constant index code `idx8` (about 5x faster than the pattern loop).
/// `id`: a number no other network object of the process has (the search tables are tied to it).
pub struct Net { pub w: Vec<f32>, pub pats: Vec<Vec<u32>>, pub stages: usize, pub sh: usize, pub downgrade: bool, pub sumsplits: Vec<u64>, pub tight: i32, pub tmap: Vec<usize>, pub fast8: bool, pub id: usize,
    /// G2048_CHAINBAND (see `band`): 0 = bands by tile sum, 1 = by the tiles made, 2 = the same but the last sum stays a tile sum
    pub chainband: u8, pub split_exp: Vec<u32> }
/// a new network id (never 0)
pub fn fresh_id() -> usize { static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }
/// networks whose weights are relabelled in memory (bit = network id; runs/speed_apply_fold.py)
pub static FOLDED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// the shift of the relabelling: the weight of table index i sits at i ^ (i >> FOLD_SH) inside its pattern block
pub const FOLD_SH: u32 = 7;

const fn mask_of(p: &str) -> u64 {
    let b = p.as_bytes(); let mut m = 0u64; let mut i = 0;
    while i < b.len() { let d = if b[i] >= b'a' { b[i] - b'a' + 10 } else { b[i] - b'0' }; m |= 0xF << (4 * d as u64); i += 1; }
    m
}
/// the cells of each 8x6 pattern as a nibble mask. The cells of every pattern are listed in rising order, so the
/// table index of a pattern is the parallel bit extract of the board under its mask.
pub const M8: [u64; 8] = [mask_of(PATS_8X6[0]), mask_of(PATS_8X6[1]), mask_of(PATS_8X6[2]), mask_of(PATS_8X6[3]), mask_of(PATS_8X6[4]), mask_of(PATS_8X6[5]), mask_of(PATS_8X6[6]), mask_of(PATS_8X6[7])];
/// the 8 table indices of the 8x6 patterns on one oriented board: the same values as `index(x, 0..8)`
#[cfg(target_feature = "bmi2")]
#[inline(always)] pub fn idx8(x: u64) -> [usize; 8] {
    use core::arch::x86_64::_pext_u64;
    unsafe { [_pext_u64(x, M8[0]) as usize, _pext_u64(x, M8[1]) as usize, _pext_u64(x, M8[2]) as usize, _pext_u64(x, M8[3]) as usize,
              _pext_u64(x, M8[4]) as usize, _pext_u64(x, M8[5]) as usize, _pext_u64(x, M8[6]) as usize, _pext_u64(x, M8[7]) as usize] }
}
#[cfg(not(target_feature = "bmi2"))]
#[inline(always)] pub fn idx8(x: u64) -> [usize; 8] {
    [((x & 0xFFF) | ((x >> 4) & 0xFFF000)) as usize, ((x >> 16) & 0xFFFFFF) as usize, (x & 0xFFFFFF) as usize,
     (((x >> 8) & 0xFFFFF) | ((x >> 16) & 0xF00000)) as usize, ((x & 0xFFF) | ((x >> 8) & 0xF000) | ((x >> 20) & 0xFF0000)) as usize,
     ((x >> 12) & 0xFFFFFF) as usize, (((x >> 4) & 0xF) | ((x >> 8) & 0xFFFFF0)) as usize, ((x & 0xFF) | ((x >> 8) & 0xF00) | ((x >> 20) & 0xFFF000)) as usize]
}
/// sum of the tile values of a board
#[inline(always)] pub fn tile_sum(b: u64) -> u64 { let mut s = 0u64; let mut x = b; for _ in 0..16 { s += (1u64 << (x & 0xF)) & !1; x >>= 4; } s }
extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
/// ask the kernel for 2 MiB pages on a buffer that is not touched yet (transparent huge pages in `madvise` mode).
/// A table lookup then misses the TLB far less often. G2048_HUGE=0 turns it off.
pub fn advise_huge<T>(p: *mut T, len: usize) {
    if std::env::var("G2048_HUGE").map_or(false, |v| v == "0") { return; }
    let a = (p as usize + 4095) & !4095; let e = (p as usize + len * std::mem::size_of::<T>()) & !4095;
    if e > a + (1 << 21) { unsafe { madvise(a as *mut _, e - a, 14); } }
}
/// the network stays on 4 KiB pages: on 2 MiB pages its reads collide in the cache sets (SPEED.md, "Ready to merge" 2). G2048_NETHUGE=1 gives the old behaviour.
pub fn advise_small<T>(p: *mut T, len: usize) { if std::env::var("G2048_NETHUGE").map_or(false, |v| v == "1") { return advise_huge(p, len); } let a = (p as usize + 4095) & !4095; let e = (p as usize + len * std::mem::size_of::<T>()) & !4095; if e > a { unsafe { madvise(a as *mut _, e - a, 15); } } }

#[inline(always)] pub fn flip_h(b: u64) -> u64 {
    ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12)
}
#[inline(always)] pub fn flip_v(b: u64) -> u64 {
    (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48)
}
/// the 8 symmetric boards, in the same order as syms() in td.cu
#[inline(always)] pub fn syms(b: u64) -> [u64; 8] {
    let t = transpose(b);
    let v = flip_v(b); let tv = flip_v(t);
    [b, flip_h(b), v, flip_h(v), t, flip_h(t), tv, flip_h(tv)]
}

/// read a file of little-endian f32 straight into its final buffer: one copy in memory (the old way held two at the
/// peak), on 2 MiB pages where the kernel can give them
pub fn load_f32(path: &str) -> Vec<f32> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).expect("weights");
    let n = f.metadata().expect("weights").len() as usize / 4;
    let mut w: Vec<f32> = vec![0.0; n];
    advise_small(w.as_mut_ptr(), n);
    f.read_exact(unsafe { std::slice::from_raw_parts_mut(w.as_mut_ptr() as *mut u8, 4 * n) }).expect("weights");
    if cfg!(target_endian = "big") { for x in w.iter_mut() { *x = f32::from_bits(u32::from_le(x.to_bits())); } }
    w
}

/// read only some tables of a weight file (`tl` numbers per table). The other tables stay untouched zero pages and take
/// no memory. For runs whose boards can never read them (`Net::tables_from_sum`).
pub fn load_f32_tables(path: &str, tl: usize, tables: &[usize]) -> Vec<f32> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).expect("weights");
    let n = f.metadata().expect("weights").len() as usize / 4;
    let mut w: Vec<f32> = vec![0.0; n];
    advise_small(w.as_mut_ptr(), n);
    for &t in tables {
        assert!((t + 1) * tl <= n, "table {t} is not in the file");
        f.seek(SeekFrom::Start((4 * t * tl) as u64)).expect("weights");
        f.read_exact(unsafe { std::slice::from_raw_parts_mut(w.as_mut_ptr().add(t * tl) as *mut u8, 4 * tl) }).expect("weights");
    }
    if cfg!(target_endian = "big") { for x in w.iter_mut() { *x = f32::from_bits(u32::from_le(x.to_bits())); } }
    w
}

impl Net {
    /// G2048_LOADFROM=SUM: every board of the run holds a 16384 and has a tile sum of SUM or more, so only the tables
    /// of `tables_from_sum` are loaded. The caller answers for the claim: a board outside it would read zeros.
    pub fn load(path: &str, net: &str) -> Self {
        if let Some(ms) = std::env::var("G2048_LOADFROM").ok().and_then(|s| s.parse::<u64>().ok()) {
            let (n, tables) = Self::load_from_sum(path, net, ms);
            eprintln!("G2048_LOADFROM={ms}: tables {tables:?} of {} loaded", n.stages);
            return n;
        }
        Self::from_weights(load_f32(path), net)
    }
    /// The tables that a game can read once its board holds a 16384 and has a tile sum of `min_sum` or more, by the
    /// table rule of the environment (the rule of `stage_base`). The largest tile never shrinks and the tile sum never
    /// goes down, so the band of a board never goes back: the tables of the band of `min_sum` and of the later
    /// bands, open and tight, and table 1 (boards with a 32768).
    pub fn tables_from_sum(stages: usize, min_sum: u64) -> Vec<usize> {
        let sumsplits: Vec<u64> = std::env::var("G2048_SUMSPLIT").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_SUMSPLIT")).collect()).unwrap_or_default();
        let tight: i32 = std::env::var("G2048_TIGHT").ok().and_then(|s| s.parse().ok()).unwrap_or(-1);
        let tmap: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_TMAP")).collect()).unwrap_or_default();
        let k0 = sumsplits.iter().filter(|&&s| min_sum >= s).count();
        // with G2048_CHAINBAND a board past a sum can still read the tables of the band before it
        let k0 = if std::env::var("G2048_CHAINBAND").map_or(false, |s| s != "0") { k0.saturating_sub(1) } else { k0 };
        let mut t = vec![1usize];
        if stages >= 3 {
            if !tmap.is_empty() { let n = tmap.len() / 2; for k in k0..n { t.push(tmap[k]); t.push(tmap[n + k]); } }
            else if !sumsplits.is_empty() || tight >= 0 {
                for k in k0.max(1)..=sumsplits.len() { t.push(1 + k); }
                if k0 == 0 && tight >= 0 { t.push(stages - 1); }
            } else { t.push(2); }
        }
        t.sort(); t.dedup(); t
    }
    /// load only the tables of `tables_from_sum` (the others read as 0 and take no memory). Returns the list too.
    pub fn load_from_sum(path: &str, net: &str, min_sum: u64) -> (Self, Vec<usize>) {
        let pats = patterns(net); let tl = pats.len() << (4 * pats[0].len());
        let stages = std::fs::metadata(path).expect("weights").len() as usize / 4 / tl;
        let tables = Self::tables_from_sum(stages, min_sum);
        (Self::from_weights(load_f32_tables(path, tl, &tables), net), tables)
    }
    /// the number of the table a board reads
    pub fn table_of(&self, b: u64) -> usize { self.stage_base(b) / (self.pats.len() << self.sh) }
    pub fn from_weights(w: Vec<f32>, net: &str) -> Self {
        let pats = patterns(net);
        let sh = 4 * pats[0].len();
        let pats: Vec<Vec<u32>> = pats.iter().map(|p| p.chars().map(|c| c.to_digit(16).unwrap()).collect()).collect();
        let stages = w.len() / (pats.len() << sh);
        assert_eq!(w.len(), stages * (pats.len() << sh), "weight file size does not match the network");
        let sumsplits: Vec<u64> = std::env::var("G2048_SUMSPLIT").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_SUMSPLIT")).collect()).unwrap_or_default();
        let tight: i32 = std::env::var("G2048_TIGHT").ok().and_then(|s| s.parse().ok()).unwrap_or(-1);
        assert!(sumsplits.windows(2).all(|p| p[0] < p[1]), "G2048_SUMSPLIT must rise");
        // G2048_TMAP=o_0,...,o_n,t_0,...,t_n (n = number of sums): any layout of the late tables. An open board of band k
        // (k = number of sums at or below its tile sum) uses table o_k, a tight board table t_k (td.cu `TMAP`).
        let tmap: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_TMAP")).collect()).unwrap_or_default();
        if !tmap.is_empty() {
            assert_eq!(tmap.len(), 2 * (sumsplits.len() + 1), "G2048_TMAP needs two entries per band");
            assert!(tmap.iter().all(|&t| t >= 1 && t < stages) && tmap.iter().max() == Some(&(stages - 1)), "G2048_TMAP does not match the tables of the file");
        } else if stages >= 3 && (!sumsplits.is_empty() || tight >= 0) {
            assert_eq!(stages, 2 + sumsplits.len() + (tight >= 0) as usize, "the file must hold 2 tables, one per tile sum of G2048_SUMSPLIT and one for G2048_TIGHT");
        }
        let fast8 = net == "8x6" && stages <= 31;
        let chainband: u8 = std::env::var("G2048_CHAINBAND").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let split_exp: Vec<u32> = sumsplits.iter().map(|s| s.trailing_zeros()).collect();
        let n = Net { w, pats, stages, sh, downgrade: false, sumsplits, tight, tmap, fast8, id: fresh_id(), chainband, split_exp };
        // self-checks at every load: the constant index code against the pattern lists, and the fast table choice against
        // the reference rule on boards with one or two big tiles, any number of empty cells and tile sums around the bands
        let mut r = Rng(0x2048);
        if fast8 { for _ in 0..4096 { let x = r.next(); let i = idx8(x); for p in 0..8 { assert_eq!(i[p], n.index(x, p), "idx8 does not match the patterns"); } } }
        for k in 0..20000u64 {
            let mut x = 0u64; let q = r.next(); let dense = 2 + (q >> 60) % 14;
            for c in 0..16 { let e = r.next(); let v = if (e >> 8) % 16 < dense { 1 + (e >> 16) % 13 } else { 0 }; x |= v << (4 * c); }
            if k % 8 != 7 { let c = (q >> 4) % 16; x = (x & !(0xF << (4 * c))) | ((if k % 16 == 3 { 15 } else { 14 }) << (4 * c)); }
            if k % 32 == 5 { let c = (q >> 12) % 16; x = (x & !(0xF << (4 * c))) | (14 << (4 * c)); }
            if k % 4 == 1 { let c = (q >> 20) % 16; x = (x & !(0xF << (4 * c))) | (13 << (4 * c)); }
            if k % 4 == 2 { let c = (q >> 28) % 16; x = (x & !(0xF << (4 * c))) | (12 << (4 * c)); let c = (q >> 36) % 16; x = (x & !(0xF << (4 * c))) | (13 << (4 * c)); }
            assert_eq!(n.stage_base(x), n.stage_base_ref(x), "stage_base does not match the reference rule on board {x:016x}");
        }
        n
    }
    /// table index of pattern p on one oriented board
    #[inline(always)] pub fn index(&self, x: u64, p: usize) -> usize {
        let mut i = 0usize;
        for (j, &c) in self.pats[p].iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
        i ^ (i >> self.fsh())
    }
    /// the first version of `stage_base`, kept as the reference for checks
    pub fn stage_base_ref(&self, b: u64) -> usize {
        let mx = if self.stages > 1 { max_exp(b) } else { 0 };
        if mx >= 14 {
            // the same rules as stage_of() in td.cu: tile-sum bands (Lemma 104) and empty cells, or the published 16384 + 8192
            let st = if self.stages < 3 { 1 }
                else if self.sumsplits.is_empty() && self.tight < 0 && self.tmap.is_empty() { if (0..16).any(|i| (b >> (4 * i)) & 0xF == 13) { 2 } else { 1 } }
                else {
                    let k = if mx == 14 && !self.sumsplits.is_empty() {
                        let ts: u64 = (0..16).map(|i| (b >> (4 * i)) & 0xF).filter(|&e| e > 0).map(|e| 1u64 << e).sum();
                        if self.chainband != 0 { self.band(b) } else { self.sumsplits.iter().filter(|&&s| ts >= s).count() } } else { 0 };
                    if mx > 14 { 1 }
                    else if !self.tmap.is_empty() {
                        let tb = self.tight >= 0 && (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count() as i32 <= self.tight;
                        self.tmap[if tb { self.tmap.len() / 2 + k } else { k }]
                    }
                    else if k > 0 { 1 + k }
                    else if self.tight >= 0 && (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).count() as i32 <= self.tight { self.stages - 1 }
                    else { 1 }
                };
            st * (self.pats.len() << self.sh)
        } else { 0 }
    }
    /// The band of a board with a 16384 and no 32768: the number of sums of G2048_SUMSPLIT it has passed. With
    /// G2048_CHAINBAND a sum s counts only when the tiles of 2^e and above hold s or more, e being the lowest exponent
    /// of s (the tile that the crossing of s makes: 24576 makes the 8192, 31744 the 1024). A board whose tile sum has
    /// passed s before that tile is made (a jam, or a cascade in progress) stays in the band of the boards before s,
    /// whose tables have played that squeeze. With G2048_CHAINBAND=2 the last sum stays a plain tile sum.
    #[inline(always)] pub fn band(&self, b: u64) -> usize {
        if self.sumsplits.is_empty() { return 0; }
        let ts = tile_sum(b); let k = self.sumsplits.iter().filter(|&&s| ts >= s).count();
        if self.chainband == 0 || k == 0 { return k; }
        let mut ge = [0u64; 17];
        for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as usize; if e > 0 { ge[e] += 1u64 << e; } }
        for e in (1..16).rev() { ge[e] += ge[e + 1]; }
        let lim = if self.chainband == 2 { self.sumsplits.len() - 1 } else { self.sumsplits.len() };
        (0..k).filter(|&j| j >= lim || ge[(self.split_exp[j] as usize).min(16)] >= self.sumsplits[j]).count()
    }
    /// offset of the table a board uses (the same value as `stage_base_ref`, with bit tricks instead of loops)
    #[inline(always)] pub fn stage_base(&self, b: u64) -> usize {
        if self.stages <= 1 { return 0; }
        let m = b & (b >> 1) & (b >> 2) & 0x2222_2222_2222_2222;   // cells with a 16384 or a 32768
        if m == 0 { return 0; }
        let st = if self.stages < 3 { 1 }
            else if self.sumsplits.is_empty() && self.tight < 0 && self.tmap.is_empty() { if b & (b >> 2) & (b >> 3) & !(b >> 1) & 0x1111_1111_1111_1111 != 0 { 2 } else { 1 } }
            else if m & (b << 1) != 0 { 1 }   // a 32768
            else {
                let k = self.band(b);
                let tb = self.tight >= 0 && count_empty(b) as i32 <= self.tight;
                if !self.tmap.is_empty() { self.tmap[if tb { self.tmap.len() / 2 + k } else { k }] }
                else if k > 0 { 1 + k }
                else if tb { self.stages - 1 }
                else { 1 }
            };
        st * (self.pats.len() << self.sh)
    }
    /// the number of sums of G2048_SUMSPLIT at or below the tile sum `ts`
    #[inline(always)] pub fn sums_passed(&self, ts: u64) -> usize { self.sumsplits.iter().filter(|&&s| ts >= s).count() }
    /// `band` of a board whose tile sum is known: k = sums_passed(tile_sum(b))
    #[inline(always)] pub fn band_k(&self, b: u64, k: usize) -> usize {
        if self.chainband == 0 || k == 0 { return k; }
        let mut ge = [0u64; 17];
        for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as usize; if e > 0 { ge[e] += 1u64 << e; } }
        for e in (1..16).rev() { ge[e] += ge[e + 1]; }
        let lim = if self.chainband == 2 { self.sumsplits.len() - 1 } else { self.sumsplits.len() };
        (0..k).filter(|&j| j >= lim || ge[(self.split_exp[j] as usize).min(16)] >= self.sumsplits[j]).count()
    }
    /// `stage_base` of a board whose tile sum is known: k = sums_passed(tile_sum(b)). A move keeps the tile sum, so
    /// the search computes k once per chance node (the tile sum of the afterstate plus 2 or 4) for all the leaves
    /// under it. Everything else (a 16384, a 32768, the empty cells, the tiles of the chain rule) is read on the board.
    #[inline(always)] pub fn stage_base_k(&self, b: u64, k: usize) -> usize {
        if self.stages <= 1 { return 0; }
        let m = b & (b >> 1) & (b >> 2) & 0x2222_2222_2222_2222;   // cells with a 16384 or a 32768
        if m == 0 { return 0; }
        let st = if self.stages < 3 { 1 }
            else if self.sumsplits.is_empty() && self.tight < 0 && self.tmap.is_empty() { if b & (b >> 2) & (b >> 3) & !(b >> 1) & 0x1111_1111_1111_1111 != 0 { 2 } else { 1 } }
            else if m & (b << 1) != 0 { 1 }   // a 32768
            else {
                let k = self.band_k(b, k);
                let tb = self.tight >= 0 && count_empty(b) as i32 <= self.tight;
                if !self.tmap.is_empty() { self.tmap[if tb { self.tmap.len() / 2 + k } else { k }] }
                else if k > 0 { 1 + k }
                else if tb { self.stages - 1 }
                else { 1 }
            };
        st * (self.pats.len() << self.sh)
    }
    #[inline(always)] pub fn v(&self, b0: u64) -> f32 {
        let b = if self.downgrade { downgrade(b0) } else { b0 };
        let base = self.stage_base(b);
        let mut v = 0.0;
        // same summation order as td.cu: symmetry outer, pattern inner
        if self.fast8 {
            let w = unsafe { self.w.as_ptr().add(base) };
            let sh = self.fsh();
            for x in syms(b) { let i = idx8(x); for p in 0..8 { v += unsafe { *w.add((p << 24) | (i[p] ^ (i[p] >> sh))) }; } }
            return v;
        }
        for x in syms(b) {
            for p in 0..self.pats.len() {
                v += unsafe { *self.w.get_unchecked(base + ((p << self.sh) | self.index(x, p))) };
            }
        }
        v
    }
}

impl Net {
    /// 63 for a network in file order (i >> 63 is 0 for a table index), FOLD_SH for a relabelled one
    #[inline(always)] pub fn fsh(&self) -> u32 { if self.id < 64 && FOLDED.load(std::sync::atomic::Ordering::Relaxed) >> self.id & 1 != 0 { FOLD_SH } else { 63 } }
    /// move every weight to its relabelled place (once). Blocks that hold only zeros (tables that were not loaded) are
    /// left untouched, so they stay unallocated. The pattern blocks are done in parallel, one block of scratch memory each.
    pub fn relabel(&mut self) {
        use rayon::prelude::*;
        assert!(self.fast8 && self.sh == 24 && self.id < 64 && self.fsh() == 63, "relabel: an 8x6 network in file order is needed");
        self.w.par_chunks_mut(1 << 24).for_each(|blk| { if blk.len() < (1 << 24) || blk.iter().all(|&x| x == 0.0) { return; }
            let tmp = blk.to_vec(); for i in 0..(1usize << 24) { blk[i ^ (i >> FOLD_SH)] = tmp[i]; } });
        FOLDED.fetch_or(1u64 << self.id, std::sync::atomic::Ordering::Relaxed);
    }
    /// the values of several boards: the addresses of all their weights are computed and prefetched first, then each
    /// value is summed in the same order as `v`, so the results are the same bit for bit. `idx` is scratch space.
    #[inline(always)] pub fn v_batch(&self, xs: &[u64], out: &mut [f32], idx: &mut Vec<u32>) { self.v_batch_k(xs, None, out, idx) }
    /// `v_batch` with the table choice of `stage_base_k`: ks[i] = sums_passed(tile_sum(xs[i])), given by the caller,
    /// one entry per board. With `downgrade` the tile sums change, and the table comes from `stage_base` as before.
    #[inline(always)] pub fn v_batch_k(&self, xs: &[u64], ks: Option<&[u8]>, out: &mut [f32], idx: &mut Vec<u32>) {
        if !self.fast8 { for (o, &x) in out.iter_mut().zip(xs) { *o = self.v(x); } return; }
        use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
        if let Some(ks) = ks { assert!(ks.len() >= xs.len(), "v_batch_k: one entry of ks per board"); }
        let w = self.w.as_ptr(); let sh = self.fsh();
        if idx.len() < 64 * 16 { idx.resize(64 * 16, 0); }
        let ip = idx.as_mut_ptr();   // a raw pointer: through the Vec the compiler reloads the buffer pointer before each store
        for (ci, (cx, co)) in xs.chunks(16).zip(out.chunks_mut(16)).enumerate() {
            let mut j = 0;
            for (k, &b0) in cx.iter().enumerate() {
                let b = if self.downgrade { downgrade(b0) } else { b0 };
                let base = match ks {
                    Some(ks) if !self.downgrade => { let s = self.stage_base_k(b, unsafe { *ks.get_unchecked(16 * ci + k) } as usize); debug_assert_eq!(s, self.stage_base(b), "stage_base_k on board {b:016x}"); s }
                    _ => self.stage_base(b) };
                for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let i = base + ((p << 24) | (i8[p] ^ (i8[p] >> sh))); unsafe { *ip.add(j) = i as u32; _mm_prefetch(w.add(i) as *const i8, _MM_HINT_T0); } j += 1; } }
            }
            for (k, o) in co.iter_mut().enumerate() { let mut v = 0.0f32; for q in 0..64 { v += unsafe { *w.add(*ip.add(64 * k + q) as usize) }; } *o = v; }
        }
    }
}

/// The board with its highest gap closed (MATH.md Lemma 129): for a board with one or more 16384, an 8192 and no
/// 32768, let h be the largest exponent below 13 that no tile has. Every tile above 2^h and below 16384 moves down one
/// step. The result is a board of the first stage (no 8192) with the same cells, the same small tiles and the same
/// equalities between tiles, so the same moves make the same merges on both boards until a tile 2^h is made.
/// A board without an 8192, or with every exponent 1 to 13 present, is returned as it is.
pub fn gapdown(b: u64) -> u64 {
    let mut have = 0u32;
    for i in 0..16 { have |= 1 << ((b >> (4 * i)) & 0xF); }
    if have & (1 << 14) == 0 || have & (1 << 15) != 0 || have & (1 << 13) == 0 { return b; }
    let mut h = 12u64; while h > 0 && have & (1 << h) != 0 { h -= 1; }
    if h == 0 { return b; }
    let mut out = 0u64;
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; out |= (if e > h && e < 14 { e - 1 } else { e }) << (4 * i); }
    out
}

/// A board is overdue when its tile sum has passed the sum at which its next large tile is made and the tile is not
/// there: with h the largest exponent up to 13 that no tile has, the tiles below 2^h hold 2^h or more (a cascade is
/// pending or jammed), or the tile sum is 32768 or more without a 32768. Boards with a 16384 and no 32768 only.
/// In the trace of 2,048 games (journal 2026-11-12) 1.7% of the boards are overdue and 66% of the lost games end there.
pub fn overdue(b: u64) -> bool {
    let (mut have, mut ts) = (0u32, 0u64);
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; have |= 1 << e; if e > 0 { ts += 1 << e; } }
    if have & (1 << 14) == 0 || have & (1 << 15) != 0 { return false; }
    if ts >= 32768 { return true; }
    let mut h = 13u64; while h > 0 && have & (1 << h) != 0 { h -= 1; }
    if h == 0 { return false; }
    let mut hi = 0u64;
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; if e > h { hi += 1 << e; } }
    ts >= hi + (1 << h)
}

/// tile downgrading (TDL2048): when a big tile is on the board and some smaller tile value from 2048 up is missing,
/// every tile above the gap moves down one step, so the network sees a board like the ones it trained on
pub fn downgrade(b: u64) -> u64 {
    let mx = max_exp(b) as u64;
    if mx < 14 { return b; }
    let mut have = 0u32;
    for i in 0..16 { have |= 1 << ((b >> (4 * i)) & 0xF); }
    let mut gap = 0u64;
    for k in 11..mx { if have & (1 << k) == 0 { gap = k; break; } }
    if gap == 0 { return b; }
    let mut out = 0u64;
    for i in 0..16 { let e = (b >> (4 * i)) & 0xF; out |= (if e > gap { e - 1 } else { e }) << (4 * i); }
    out
}

/// Device layout of the tables (journal 2026-11-11). The L2 cache of the GPU holds 128-byte lines and fetches 32-byte
/// sectors, so the weights whose indices differ only in the lowest digit share a sector or a line. Which cell of a
/// pattern is that digit is free: the trainer can give the kernel the cells of each pattern in another order and
/// keep its tables in that order on the device, while every file stays in the order of the pattern strings.
/// `spec` = "aaaaaaaa" or "aaaaaaaa:bbbbbbbb": per pattern, the position (in the pattern string) of the cell that
/// becomes the lowest digit, and of the cell that becomes the second digit (default: the first other cell).
/// Returns per pattern the order: device digit k = file digit order[k].
pub fn digit_orders(spec: &str, np: usize, ts: usize) -> Vec<Vec<usize>> {
    let f: Vec<&str> = spec.split(':').collect();
    let dg = |x: &str| -> Vec<usize> { let v: Vec<usize> = x.chars().map(|c| c.to_digit(10).expect("digit") as usize).collect(); assert_eq!(v.len(), np, "one digit per pattern"); v };
    let a = dg(f[0]); let b: Option<Vec<usize>> = f.get(1).map(|x| dg(x));
    (0..np).map(|p| {
        let j0 = a[p]; let j1 = b.as_ref().map_or(if j0 == 0 { 1 } else { 0 }, |b| b[p]);
        assert!(j0 < ts && j1 < ts && j0 != j1);
        let mut o = vec![j0, j1]; o.extend((0..ts).filter(|&d| d != j0 && d != j1)); o
    }).collect()
}
/// the device index of file index i under `order`
#[inline(always)] pub fn device_index(i: usize, order: &[usize]) -> usize {
    let mut o = 0usize; for (k, &d) in order.iter().enumerate() { o |= ((i >> (4 * d)) & 0xF) << (4 * k); } o
}
/// Reorder whole tables in place between the file layout and the device layout. `buf` starts at a table boundary and
/// holds a whole number of pattern tables (np per table, 16^ts weights each).
pub fn permute_tables(buf: &mut [f32], np: usize, ts: usize, orders: &[Vec<usize>], to_device: bool) {
    use rayon::prelude::*;
    let t6 = 1usize << (4 * ts);
    assert_eq!(buf.len() % (np * t6), 0);
    buf.par_chunks_mut(t6).enumerate().for_each(|(c, chunk)| {
        let ord = &orders[c % np];
        if ord.iter().enumerate().all(|(k, &d)| k == d) { return; }
        let src = chunk.to_vec();
        if to_device { for i in 0..t6 { chunk[device_index(i, ord)] = src[i]; } }
        else { for i in 0..t6 { chunk[i] = src[device_index(i, ord)]; } }
    });
}
