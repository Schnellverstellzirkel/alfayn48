//! Network overlays (data agent, 2026-11-21): a derived network stored as its changes against a base network.
//!
//! The weights are cut in blocks of 2^24 weights (one pattern block of an 8x6 network, the unit of `Net::relabel`).
//! A block that differs from the base has one record: a list of constants added in turn to every weight of the block
//! (an offset net has one; an offset of an offset net has two, made with `diff --via`), then exceptions, slots whose
//! value is not what the constants give. An exception stores its slot and the XOR of its bits with the bits of the base
//! weight, so small changes compress well. Base + overlay gives the derived file bit for bit.
//!
//! File: "G2048OV2", then u64 LE: base bytes, base checksum (`net::w_checksum`), derived checksum, block length,
//! record count, name length, then the base name, then the records. A record: u32 block, u32 constant count, the
//! constants (f32 bits), u32 exception count, u32 raw payload length, u32 compressed length, then the zstd payload
//! (slot deltas as LEB128 varints, then the XORs as u32 LE).

use std::io::Read;

pub const MAGIC: &[u8; 8] = b"G2048OV2";
pub const BLK: usize = 1 << 24;

pub struct Rec { pub blk: u32, pub cs: Vec<f32>, pub slots: Vec<u32>, pub xors: Vec<u32> }
pub struct Ovl { pub base_len: u64, pub base_sum: u64, pub full_sum: u64, pub name: String, pub recs: Vec<Rec>, pub file_sum: u64 }

extern "C" {
    fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
    fn madvise(a: *mut u8, l: usize, adv: i32) -> i32;
}
/// a weight file mapped read-only as f32 (MADV_SEQUENTIAL), for the tools
pub fn map_f32(path: &str) -> &'static [f32] {
    let f = std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let len = f.metadata().unwrap().len() as usize; assert!(len > 0 && len % 4 == 0, "{path}: not f32 weights");
    let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) };
    assert!(m as isize != -1, "{path}: mmap failed");
    unsafe { madvise(m, len, 2); }
    unsafe { std::slice::from_raw_parts(m as *const f32, len / 4) }
}
pub fn bytes_of(w: &[f32]) -> &[u8] { unsafe { std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 4) } }

fn put_var(o: &mut Vec<u8>, mut x: u32) { loop { let b = (x & 127) as u8; x >>= 7; if x == 0 { o.push(b); return; } o.push(b | 128); } }
fn get_var(s: &[u8], p: &mut usize) -> u32 { let mut x = 0u32; let mut k = 0; loop { let b = s[*p]; *p += 1; x |= ((b & 127) as u32) << k; if b < 128 { return x; } k += 7; } }

/// base weight + the constants in turn (none: the base weight itself, so -0.0 stays -0.0)
#[inline(always)] fn add(x: f32, cs: &[f32]) -> f32 { cs.iter().fold(x, |x, &c| x + c) }
/// the exceptions of block `b` against base + constants
fn excs(b: &[f32], d: &[f32], cs: &[f32]) -> Vec<u32> {
    (0..b.len()).filter(|&i| add(b[i], cs).to_bits() != d[i].to_bits()).map(|i| i as u32).collect()
}
/// the best constant c to add to `m` to reach `d`, if half the block or more differs: the most common differences
/// among the first changed slots and their neighbours within 2 ulp (fl(w + c) - w is not always c), scored on the
/// first 2^16 slots
fn best_c(m: &[f32], d: &[f32]) -> Option<f32> {
    let e0 = (0..m.len()).filter(|&i| m[i].to_bits() != d[i].to_bits()).count();
    if e0 * 2 <= m.len() { return None; }
    let mut h = std::collections::HashMap::new();
    for i in (0..m.len()).filter(|&i| m[i].to_bits() != d[i].to_bits()).take(1 << 16) { *h.entry((d[i] - m[i]).to_bits()).or_insert(0usize) += 1; }
    let mut top: Vec<(usize, u32)> = h.into_iter().map(|(k, n)| (n, k)).collect(); top.sort_unstable_by(|x, y| y.cmp(x));
    let n = m.len().min(1 << 16);
    let score = |c: f32| (0..n).filter(|&i| (m[i] + c).to_bits() != d[i].to_bits()).count();
    let mut best = (usize::MAX, 0.0f32);
    for &(_, k) in top.iter().take(8) { for dk in -2i64..=2 { let c = f32::from_bits((k as i64 + dk) as u32); if !c.is_finite() || c.to_bits() == 0 { continue; } let sc = score(c); if sc < best.0 { best = (sc, c); } } }
    if best.0 < usize::MAX { Some(best.1) } else { None }
}
/// the record of one block (None when the block is the same). `via`: the record of this block in an overlay of a
/// network that `d` was made from, so its constants can be followed by one more
pub fn diff_block(blk: u32, b: &[f32], d: &[f32], via: Option<&Rec>) -> Option<Rec> {
    let e0 = (0..b.len()).filter(|&i| b[i].to_bits() != d[i].to_bits()).count();
    if e0 == 0 { return None; }
    let mut cands: Vec<Vec<f32>> = vec![vec![]];
    if let Some(c) = best_c(b, d) { cands.push(vec![c]); }
    if let Some(v) = via {
        let mut m = b.to_vec(); v.apply(&mut m, 63);
        cands.push(v.cs.clone());
        if let Some(c) = best_c(&m, d) { let mut cs = v.cs.clone(); cs.push(c); cands.push(cs); }
    }
    let (slots, cs) = cands.into_iter().map(|cs| (excs(b, d, &cs), cs)).min_by_key(|x| x.0.len()).unwrap();
    let xors = slots.iter().map(|&s| b[s as usize].to_bits() ^ d[s as usize].to_bits()).collect();
    Some(Rec { blk, cs, slots, xors })
}

impl Rec {
    fn payload(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.slots.len() * 6); let mut last = 0u32;
        for (k, &s) in self.slots.iter().enumerate() { put_var(&mut o, if k == 0 { s } else { s - last - 1 }); last = s; }
        for &x in &self.xors { o.extend_from_slice(&x.to_le_bytes()); }
        o
    }
    /// apply to block `blk` of weights in the order of relabelling shift `sh` (63 = file order): the weight of file
    /// slot i sits at i ^ (i >> sh)
    pub fn apply(&self, blk: &mut [f32], sh: u32) {
        assert_eq!(blk.len(), BLK, "overlay: a block of 2^24 weights");
        let at = |i: usize| if sh >= 63 { i } else { i ^ (i >> sh) };
        let vals: Vec<f32> = self.slots.iter().zip(&self.xors).map(|(&s, &x)| f32::from_bits(blk[at(s as usize)].to_bits() ^ x)).collect();
        if !self.cs.is_empty() { let cs = &self.cs[..]; for x in blk.iter_mut() { *x = add(*x, cs); } }
        for (&s, v) in self.slots.iter().zip(vals) { blk[at(s as usize)] = v; }
    }
}

impl Ovl {
    /// the overlay of `full` against `base` (both mapped files), records made in parallel
    pub fn diff(base_path: &str, full_path: &str, via: Option<&Ovl>) -> Ovl { Self::diff_mem(base_path, map_f32(full_path), via) }
    /// the overlay of weights in memory (for example the weights tdtrace has just trained) against the base file
    pub fn diff_mem(base_path: &str, d: &[f32], via: Option<&Ovl>) -> Ovl {
        use rayon::prelude::*;
        let b = map_f32(base_path);
        assert_eq!(b.len(), d.len(), "base and derived differ in size");
        assert_eq!(b.len() % BLK, 0, "the weights are not whole blocks of 2^24");
        let recs: Vec<Rec> = (0..b.len() / BLK).into_par_iter().filter_map(|k| diff_block(k as u32, &b[k * BLK..(k + 1) * BLK], &d[k * BLK..(k + 1) * BLK], via.and_then(|v| v.rec(k)))).collect();
        let name = std::fs::canonicalize(base_path).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| base_path.into());
        Ovl { base_len: 4 * b.len() as u64, base_sum: crate::net::w_checksum(bytes_of(b)), full_sum: crate::net::w_checksum(bytes_of(d)), name, recs, file_sum: 0 }
    }
    /// write the overlay to `path` (through a temporary file and a rename)
    pub fn write(&self, path: &str) -> std::io::Result<usize> {
        let v = self.to_bytes(); let tmp = format!("{path}.tmp{}", std::process::id());
        std::fs::write(&tmp, &v)?; std::fs::rename(&tmp, path)?; Ok(v.len())
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        use rayon::prelude::*;
        let mut o = Vec::new(); o.extend_from_slice(MAGIC);
        for v in [self.base_len, self.base_sum, self.full_sum, BLK as u64, self.recs.len() as u64, self.name.len() as u64] { o.extend_from_slice(&v.to_le_bytes()); }
        o.extend_from_slice(self.name.as_bytes());
        let comp: Vec<(usize, Vec<u8>)> = self.recs.par_iter().map(|r| { let p = r.payload(); (p.len(), crate::zs::compress(&p, 9)) }).collect();
        for (r, (raw, z)) in self.recs.iter().zip(comp) {
            o.extend_from_slice(&r.blk.to_le_bytes()); o.extend_from_slice(&(r.cs.len() as u32).to_le_bytes());
            for c in &r.cs { o.extend_from_slice(&c.to_bits().to_le_bytes()); }
            for v in [r.slots.len() as u32, raw as u32, z.len() as u32] { o.extend_from_slice(&v.to_le_bytes()); }
            o.extend_from_slice(&z);
        }
        o
    }
    pub fn read(path: &str) -> std::io::Result<Ovl> { Self::read_opt(path, true) }
    /// the header only (name, sizes, checksums, and the checksum of the whole file), no records
    pub fn head(path: &str) -> std::io::Result<Ovl> { Self::read_opt(path, false) }
    fn read_opt(path: &str, decode: bool) -> std::io::Result<Ovl> {
        let mut v = Vec::new(); std::fs::File::open(path)?.read_to_end(&mut v)?;
        let bad = |m: &str| std::io::Error::other(format!("{path}: {m}"));
        if v.len() < 56 || &v[0..8] != MAGIC { return Err(bad("not an overlay")); }
        let g = |k: usize| u64::from_le_bytes(v[8 + 8 * k..16 + 8 * k].try_into().unwrap());
        if g(3) != BLK as u64 { return Err(bad("another block length")); }
        let (nrec, nl) = (g(4) as usize, g(5) as usize); let mut p = 56 + nl;
        let name = String::from_utf8_lossy(&v[56..p]).into_owned();
        let u = |p: usize| u32::from_le_bytes(v[p..p + 4].try_into().unwrap());
        let mut recs = Vec::with_capacity(nrec);
        if !decode { return Ok(Ovl { base_len: g(0), base_sum: g(1), full_sum: g(2), name, recs, file_sum: crate::net::w_checksum(&v) }); }
        for _ in 0..nrec {
            let (blk, nc) = (u(p), u(p + 4) as usize); p += 8;
            let cs: Vec<f32> = (0..nc).map(|k| f32::from_bits(u(p + 4 * k))).collect(); p += 4 * nc;
            let (ne, raw, zl) = (u(p) as usize, u(p + 4) as usize, u(p + 8) as usize); p += 12;
            let mut pl = vec![0u8; raw]; if crate::zs::decompress(&v[p..p + zl], &mut pl) != raw { return Err(bad("a damaged record")); } p += zl;
            let mut q = 0; let mut slots = Vec::with_capacity(ne); let mut last = 0u32;
            for k in 0..ne { let x = get_var(&pl, &mut q); let s = if k == 0 { x } else { last + 1 + x }; slots.push(s); last = s; }
            let xors = (0..ne).map(|k| u32::from_le_bytes(pl[q + 4 * k..q + 4 * k + 4].try_into().unwrap())).collect();
            if q + 4 * ne != raw || slots.last().map_or(false, |&s| s as usize >= BLK) { return Err(bad("a damaged record")); }
            recs.push(Rec { blk, cs, slots, xors });
        }
        if p != v.len() { return Err(bad("trailing bytes")); }
        Ok(Ovl { base_len: g(0), base_sum: g(1), full_sum: g(2), name, recs, file_sum: crate::net::w_checksum(&v) })
    }
    /// the record of block k, if any
    pub fn rec(&self, k: usize) -> Option<&Rec> { self.recs.iter().find(|r| r.blk as usize == k) }
    /// apply to all weights `w` (relabelling shift `sh`, 63 = file order), skipping the blocks where `keep` is false
    /// (tables that were not loaded stay zero and unallocated)
    pub fn apply(&self, w: &mut [f32], sh: u32, keep: impl Fn(usize) -> bool + Sync) {
        use rayon::prelude::*;
        assert_eq!(4 * w.len() as u64, self.base_len, "overlay: the base has another size");
        let mut blocks: Vec<(usize, &mut [f32])> = w.chunks_mut(BLK).enumerate().collect();
        blocks.par_iter_mut().for_each(|(k, b)| if let Some(r) = self.rec(*k) { if keep(*k) { r.apply(b, sh); } });
    }
    /// the number of weights the overlay writes (constant blocks count whole)
    pub fn written(&self) -> usize { self.recs.iter().map(|r| if !r.cs.is_empty() { BLK } else { r.slots.len() }).sum() }
}
