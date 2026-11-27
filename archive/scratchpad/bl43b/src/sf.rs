#![allow(dead_code)]
//! Static function (retrieval data structure) over u64 keys with small values.
//!
//! A query with a key of the build set returns the value stored for it. A
//! query with any other key returns an arbitrary value. The keys are not
//! stored.
//!
//! Method: 3-wise binary fuse layout (Graf and Lemire, "Binary Fuse Filters",
//! arXiv 2201.01174) used as a retrieval structure. A key owns three cells in
//! three consecutive segments of its shard and its value is the XOR of the
//! three cells. Construction is by peeling. The cost is about 1.125 cells per
//! key, so about 2.25 bits per key with 2-bit cells.
//!
//! Scale: keys are cut into shards by a hash. `SfBuilder::push` spills records
//! of 8 bytes to one temporary file per shard. `finish` builds the shards in
//! parallel with rayon and writes one file. A shard whose peeling fails is
//! built again with a new seed. Working memory of one shard under
//! construction is about 23 bytes per key of the shard.
//!
//! File image (all little endian):
//!   header, 64 bytes:
//!     0  magic "G2048SF\0"
//!     8  u32 version
//!     12 u32 cell width in bits
//!     16 u64 number of shards
//!     24 u64 total keys
//!     32 u64 hash seed
//!     40 u32 flags (bit 0: the value of a key is its fingerprint)
//!     44 u32 size of one shard descriptor (32)
//!     48 u64 offset of the descriptor table (64)
//!     56 u64 length of the image
//!   descriptor table, 32 bytes per shard:
//!     0  u64 offset of the shard array from the start of the image
//!     8  u64 seed
//!     16 u64 keys in the shard
//!     24 u32 segment count
//!     28 u32 log2 of the segment length
//!   shard arrays: packed cells, cell i at bit i * width, each array padded
//!   to a multiple of 8 bytes, then 8 zero bytes.
//!
//! Query: h = mix64(key ^ hash_seed). shard = mulhi(h, nshards). The key part
//! is the low 62 bits of h. hs = mix64(key part + shard seed). The three cells
//! are positions(hs). The answer is the XOR of the three cells.

use rayon::prelude::*;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

#[cfg(target_endian = "big")]
compile_error!("sf.rs writes native words and needs a little endian target");

pub const SF_MAGIC: [u8; 8] = *b"G2048SF\0";
pub const SFX_MAGIC: [u8; 8] = *b"G2048SFX";
pub const SF_VERSION: u32 = 1;
pub const DEFAULT_HASH_SEED: u64 = 0x6a09_e667_f3bc_c908;
/// Target mean number of keys per shard.
pub const DEFAULT_SHARD_KEYS: u64 = 1 << 23;

const HEADER_LEN: u64 = 64;
const DESC_LEN: u64 = 32;
/// A record is (key part << 2) | value. The key part is 62 bits.
const KEY_SHIFT: u32 = 2;
const KEY_MASK: u64 = u64::MAX >> KEY_SHIFT;
const GOLD: u64 = 0x9e37_79b9_7f4a_7c15;
const FP_SALT: u64 = 0x3c6e_f372_fe94_f82b;
const MAX_ATTEMPTS: u32 = 200;
/// The key part is unique inside a shard only with at least 4 shards.
pub const MIN_SHARDS: u32 = 4;

/// 64-bit mixer (the splitmix64 finalizer). It is a bijection on u64.
#[inline(always)]
pub fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[inline(always)]
fn mulhi(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) >> 64) as u64
}

/// The three cells of a key. Cell j is in segment s + j. The array has
/// (seg_count + 2) << seg_log cells.
#[inline(always)]
fn positions(hs: u64, seg_count: u32, seg_log: u32) -> [u32; 3] {
    let lmask = (1u64 << seg_log) - 1;
    let p0 = mulhi(hs, (seg_count as u64) << seg_log);
    let s = p0 >> seg_log;
    let p1 = ((s + 1) << seg_log) | ((hs >> 18) & lmask);
    let p2 = ((s + 2) << seg_log) | (hs & lmask);
    [p0 as u32, p1 as u32, p2 as u32]
}

#[inline(always)]
fn fingerprint_of(key_part: u64) -> u8 {
    (mix64(key_part ^ FP_SALT) >> 32) as u8
}

#[inline(always)]
fn rec_value(rec: u64, fp: bool, mask: u8) -> u8 {
    if fp {
        fingerprint_of(rec >> KEY_SHIFT) & mask
    } else {
        (rec as u8) & 3 & mask
    }
}

/// Segment length (log2) and segment count for n keys. `factor` 0 means the
/// rule of the paper. `grow` adds 2% of cells per step after failed attempts.
pub fn geometry(n: u64, factor: f64, grow: u32) -> (u32, u32) {
    if n == 0 {
        return (0, 1);
    }
    let nf = n.max(2) as f64;
    let seg_log = ((nf.ln() / 3.33f64.ln() + 2.25).floor() as i64).clamp(0, 18) as u32;
    let f = if factor > 0.0 { factor } else { (0.875 + 0.25 * 1e6f64.ln() / nf.ln()).max(1.125) };
    let f = f * (1.0 + 0.02 * grow as f64);
    let l = 1u64 << seg_log;
    let cap = (n as f64 * f).ceil() as u64;
    let total = ((cap + l - 1) / l).max(3);
    (seg_log, (total - 2) as u32)
}

fn as_bytes(v: &[u64]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 8) }
}

fn as_bytes_mut(v: &mut [u64]) -> &mut [u8] {
    unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, v.len() * 8) }
}

#[inline(always)]
fn out_get(data: &[u8], p: u32, w: u32) -> u8 {
    let bit = p as usize * w as usize;
    let b = bit >> 3;
    let sh = (bit & 7) as u32;
    let mut x = data[b] as u32;
    if sh + w > 8 {
        x |= (data[b + 1] as u32) << 8;
    }
    (x >> sh) as u8
}

#[inline(always)]
fn out_or(data: &mut [u8], p: u32, w: u32, v: u8) {
    let bit = p as usize * w as usize;
    let b = bit >> 3;
    let sh = (bit & 7) as u32;
    let x = (v as u32) << sh;
    data[b] |= x as u8;
    if sh + w > 8 {
        data[b + 1] |= (x >> 8) as u8;
    }
}

/// Counting sort of the records by start segment. The fill pass then touches
/// three consecutive segments at a time and stays in cache.
fn sort_by_segment(recs: &mut Vec<u64>, seed: u64, seg_log: u32, seg_count: u32) {
    let sl = (seg_count as u64) << seg_log;
    let mut start = vec![0usize; seg_count as usize + 1];
    for &r in recs.iter() {
        let hs = mix64((r >> KEY_SHIFT).wrapping_add(seed));
        start[(mulhi(hs, sl) >> seg_log) as usize + 1] += 1;
    }
    for i in 0..seg_count as usize {
        start[i + 1] += start[i];
    }
    let mut out = vec![0u64; recs.len()];
    for &r in recs.iter() {
        let hs = mix64((r >> KEY_SHIFT).wrapping_add(seed));
        let s = (mulhi(hs, sl) >> seg_log) as usize;
        out[start[s]] = r;
        start[s] += 1;
    }
    *recs = out;
}

/// One construction attempt for one shard. Returns the packed cell array, or
/// None if the peeling does not reach every key.
fn try_build(
    recs: &[u64],
    w: u32,
    fp: bool,
    seed: u64,
    seg_log: u32,
    seg_count: u32,
    verify: bool,
) -> Option<Vec<u8>> {
    let n = recs.len();
    let m = (seg_count as usize + 2) << seg_log;
    let mask = ((1u32 << w) - 1) as u8;
    let out_len = ((m * w as usize + 63) / 64) * 8;
    let mut out = vec![0u8; out_len];
    if n == 0 {
        return Some(out);
    }
    // Each cell holds the XOR of the records that use it and their count.
    let mut xor = vec![0u64; m];
    let mut cnt = vec![0u8; m];
    for &r in recs {
        let p = positions(mix64((r >> KEY_SHIFT).wrapping_add(seed)), seg_count, seg_log);
        for &q in &p {
            // q < m by the definition of positions.
            unsafe {
                *xor.get_unchecked_mut(q as usize) ^= r;
                let c = cnt.get_unchecked_mut(q as usize);
                *c = c.wrapping_add(1);
            }
        }
    }
    // `order` is first a queue of cells whose count reached 1, and its prefix
    // of length k becomes the list of peeled cells in peeling order.
    let mut order = vec![0u32; m];
    let mut wq = 0usize;
    let mut total = 0usize;
    for i in 0..m {
        let c = cnt[i];
        total += c as usize;
        if c == 1 {
            order[wq] = i as u32;
            wq += 1;
        }
    }
    if total != 3 * n {
        // A count wrapped around (more than 255 records on one cell).
        return None;
    }
    let mut rq = 0usize;
    let mut k = 0usize;
    // A cell enters the queue at most once (counts only go down), so wq <= m.
    // k <= rq < wq, so the peeled list never overtakes the queue head.
    unsafe {
        while rq < wq {
            let c = *order.get_unchecked(rq) as usize;
            rq += 1;
            if *cnt.get_unchecked(c) != 1 {
                continue;
            }
            let r = *xor.get_unchecked(c);
            *order.get_unchecked_mut(k) = c as u32;
            k += 1;
            let p = positions(mix64((r >> KEY_SHIFT).wrapping_add(seed)), seg_count, seg_log);
            for &q in &p {
                let q = q as usize;
                *xor.get_unchecked_mut(q) ^= r;
                let cq = cnt.get_unchecked_mut(q);
                *cq = cq.wrapping_sub(1);
                if *cq == 1 {
                    *order.get_unchecked_mut(wq) = q as u32;
                    wq += 1;
                }
            }
            // Keep the record in its own cell for the assignment pass.
            *xor.get_unchecked_mut(c) = r;
        }
    }
    if k != n {
        return None;
    }
    drop(cnt);
    // Assign in reverse peeling order. The cell of a key is still zero when
    // the key is assigned and its two other cells are final.
    for i in (0..k).rev() {
        let c = order[i];
        let r = xor[c as usize];
        let p = positions(mix64((r >> KEY_SHIFT).wrapping_add(seed)), seg_count, seg_log);
        let x = rec_value(r, fp, mask) ^ out_get(&out, p[0], w) ^ out_get(&out, p[1], w) ^ out_get(&out, p[2], w);
        out_or(&mut out, c, w, x & mask);
    }
    drop(xor);
    drop(order);
    if verify {
        for &r in recs {
            let p = positions(mix64((r >> KEY_SHIFT).wrapping_add(seed)), seg_count, seg_log);
            let x = (out_get(&out, p[0], w) ^ out_get(&out, p[1], w) ^ out_get(&out, p[2], w)) & mask;
            if x != rec_value(r, fp, mask) {
                return None;
            }
        }
    }
    Some(out)
}

/// Sort the records and remove exact duplicates. Err if one key has two
/// different values.
fn dedup(recs: &mut Vec<u64>) -> Result<u64, ()> {
    recs.sort_unstable();
    for w in recs.windows(2) {
        if w[0] >> KEY_SHIFT == w[1] >> KEY_SHIFT && w[0] != w[1] {
            return Err(());
        }
    }
    let before = recs.len();
    recs.dedup();
    Ok((before - recs.len()) as u64)
}

#[derive(Clone, Debug)]
pub struct SfConfig {
    /// Cell width in bits. 1 or 2 for stored values. 1 to 8 with `fingerprint`.
    pub cell_bits: u32,
    /// Number of shards, at least `MIN_SHARDS`.
    pub nshards: u32,
    /// Cells per key. 0 means the rule of the paper (1.125 for large shards).
    pub size_factor: f64,
    /// Threads for `finish`. 0 means the global rayon pool.
    pub threads: usize,
    /// Read every key back after a shard is built and retry on a mismatch.
    pub verify: bool,
    /// The value of a key is a fingerprint of the key (filter use).
    pub fingerprint: bool,
    pub hash_seed: u64,
}

impl SfConfig {
    pub fn new(cell_bits: u32, expected_keys: u64) -> Self {
        Self::with_shard_keys(cell_bits, expected_keys, DEFAULT_SHARD_KEYS)
    }

    pub fn with_shard_keys(cell_bits: u32, expected_keys: u64, shard_keys: u64) -> Self {
        let shard_keys = shard_keys.max(1);
        let n = ((expected_keys + shard_keys - 1) / shard_keys).max(MIN_SHARDS as u64);
        SfConfig {
            cell_bits,
            nshards: n.min(u32::MAX as u64) as u32,
            size_factor: 0.0,
            threads: 0,
            verify: true,
            fingerprint: false,
            hash_seed: DEFAULT_HASH_SEED,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BuildStats {
    pub keys: u64,
    /// Length of the image in bytes (header, table and arrays).
    pub bytes: u64,
    pub bits_per_key: f64,
    /// Bits per key of the cell arrays alone.
    pub array_bits_per_key: f64,
    pub nshards: u32,
    pub max_shard_keys: u64,
    pub failed_attempts: u64,
    pub duplicates_removed: u64,
    pub finish_secs: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Desc {
    offset: u64,
    seed: u64,
    nkeys: u64,
    seg_count: u32,
    seg_log: u32,
}

static BUILDER_ID: AtomicU64 = AtomicU64::new(0);

/// Builder. Feed (key, value) pairs in any order with `push`, then `finish`.
pub struct SfBuilder {
    cfg: SfConfig,
    dir: PathBuf,
    tag: String,
    bufs: Vec<Vec<u64>>,
    counts: Vec<u64>,
    buf_cap: usize,
}

impl SfBuilder {
    /// `tmp_dir` receives one spill file per shard (8 bytes per key in total).
    pub fn new(tmp_dir: &Path, cfg: SfConfig) -> io::Result<Self> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidInput, m.to_string());
        if cfg.nshards < MIN_SHARDS {
            return Err(bad("nshards must be at least 4"));
        }
        if cfg.cell_bits == 0 || cfg.cell_bits > 8 || (!cfg.fingerprint && cfg.cell_bits > 2) {
            return Err(bad("cell_bits must be 1 or 2 (1 to 8 in fingerprint mode)"));
        }
        fs::create_dir_all(tmp_dir)?;
        let n = cfg.nshards as usize;
        // About 64 MB of buffers in total, between 64 and 8192 records each.
        let buf_cap = ((8usize << 20) / n).clamp(64, 8192);
        let tag = format!("sf{}_{}", std::process::id(), BUILDER_ID.fetch_add(1, Relaxed));
        Ok(SfBuilder {
            cfg,
            dir: tmp_dir.to_path_buf(),
            tag,
            bufs: (0..n).map(|_| Vec::new()).collect(),
            counts: vec![0; n],
            buf_cap,
        })
    }

    /// Builder with the default shard size for about `expected_keys` keys.
    pub fn for_keys(tmp_dir: &Path, cell_bits: u32, expected_keys: u64) -> io::Result<Self> {
        Self::new(tmp_dir, SfConfig::new(cell_bits, expected_keys))
    }

    fn shard_path(&self, s: usize) -> PathBuf {
        self.dir.join(format!("{}_{:06}.tmp", self.tag, s))
    }

    fn flush(&mut self, s: usize) -> io::Result<()> {
        if self.bufs[s].is_empty() {
            return Ok(());
        }
        let mut f = OpenOptions::new().create(true).append(true).open(self.shard_path(s))?;
        f.write_all(as_bytes(&self.bufs[s]))?;
        self.bufs[s].clear();
        Ok(())
    }

    #[inline(always)]
    fn push_one(&mut self, key: u64, value: u8) -> io::Result<()> {
        let h = mix64(key ^ self.cfg.hash_seed);
        let s = mulhi(h, self.cfg.nshards as u64) as usize;
        let buf = &mut self.bufs[s];
        if buf.capacity() == 0 {
            buf.reserve_exact(self.buf_cap);
        }
        buf.push((h << KEY_SHIFT) | (value & 3) as u64);
        self.counts[s] += 1;
        if buf.len() >= self.buf_cap {
            self.flush(s)?;
        }
        Ok(())
    }

    /// Add (key, value) pairs. The value uses the low `cell_bits` bits.
    pub fn push(&mut self, pairs: &[(u64, u8)]) -> io::Result<()> {
        for &(k, v) in pairs {
            self.push_one(k, v)?;
        }
        Ok(())
    }

    /// Add keys without values (fingerprint mode, or all values zero).
    pub fn push_keys(&mut self, keys: &[u64]) -> io::Result<()> {
        for &k in keys {
            self.push_one(k, 0)?;
        }
        Ok(())
    }

    pub fn pushed(&self) -> u64 {
        self.counts.iter().sum()
    }

    /// Build every shard and write the file at `path`.
    pub fn finish(self, path: &Path) -> io::Result<BuildStats> {
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path)?;
        self.finish_at(&file, 0)
    }

    /// Build every shard and write the image at offset `base` of `file`.
    pub fn finish_at(mut self, file: &File, base: u64) -> io::Result<BuildStats> {
        let t0 = Instant::now();
        let nsh = self.cfg.nshards as usize;
        for s in 0..nsh {
            self.flush(s)?;
        }
        self.bufs = Vec::new();
        let table_end = HEADER_LEN + DESC_LEN * nsh as u64;
        let next = AtomicU64::new(table_end);
        let failed = AtomicU64::new(0);
        let dups = AtomicU64::new(0);
        let this = &self;
        let build_one = |s: usize| -> io::Result<Desc> {
            let cfg = &this.cfg;
            let path = this.shard_path(s);
            let mut recs = vec![0u64; this.counts[s] as usize];
            if !recs.is_empty() {
                File::open(&path)?.read_exact_at(as_bytes_mut(&mut recs), 0)?;
            }
            let mut attempt = 0u32;
            let mut deduped = false;
            let (out, seed, seg_log, seg_count) = loop {
                let (seg_log, seg_count) = geometry(recs.len() as u64, cfg.size_factor, attempt / 4);
                if (((seg_count as u64) + 2) << seg_log) > u32::MAX as u64 {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "shard too large, use more shards"));
                }
                let seed = mix64(mix64(cfg.hash_seed ^ (s as u64 + 1)).wrapping_add((attempt as u64 + 1).wrapping_mul(GOLD)));
                if recs.len() >= 1 << 16 {
                    sort_by_segment(&mut recs, seed, seg_log, seg_count);
                }
                if let Some(out) = try_build(&recs, cfg.cell_bits, cfg.fingerprint, seed, seg_log, seg_count, cfg.verify) {
                    break (out, seed, seg_log, seg_count);
                }
                failed.fetch_add(1, Relaxed);
                attempt += 1;
                if !deduped {
                    deduped = true;
                    match dedup(&mut recs) {
                        Ok(d) => {
                            dups.fetch_add(d, Relaxed);
                        }
                        Err(()) => {
                            return Err(io::Error::new(io::ErrorKind::InvalidData, "one key was pushed with two different values"));
                        }
                    }
                }
                if attempt >= MAX_ATTEMPTS {
                    return Err(io::Error::new(io::ErrorKind::Other, format!("shard {} failed {} construction attempts", s, attempt)));
                }
            };
            let off = next.fetch_add(out.len() as u64, Relaxed);
            file.write_all_at(&out, base + off)?;
            let _ = fs::remove_file(&path);
            Ok(Desc { offset: off, seed, nkeys: recs.len() as u64, seg_count, seg_log })
        };
        let run = || -> io::Result<Vec<Desc>> { (0..nsh).into_par_iter().with_max_len(1).map(build_one).collect() };
        let descs = if self.cfg.threads > 0 {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(self.cfg.threads)
                .build()
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
            pool.install(run)?
        } else {
            run()?
        };
        let data_end = next.load(Relaxed);
        let total_len = data_end + 8;
        let keys: u64 = descs.iter().map(|d| d.nkeys).sum();
        let mut head = vec![0u8; table_end as usize];
        head[0..8].copy_from_slice(&SF_MAGIC);
        head[8..12].copy_from_slice(&SF_VERSION.to_le_bytes());
        head[12..16].copy_from_slice(&self.cfg.cell_bits.to_le_bytes());
        head[16..24].copy_from_slice(&(nsh as u64).to_le_bytes());
        head[24..32].copy_from_slice(&keys.to_le_bytes());
        head[32..40].copy_from_slice(&self.cfg.hash_seed.to_le_bytes());
        head[40..44].copy_from_slice(&(self.cfg.fingerprint as u32).to_le_bytes());
        head[44..48].copy_from_slice(&(DESC_LEN as u32).to_le_bytes());
        head[48..56].copy_from_slice(&HEADER_LEN.to_le_bytes());
        head[56..64].copy_from_slice(&total_len.to_le_bytes());
        for (i, d) in descs.iter().enumerate() {
            let o = (HEADER_LEN + DESC_LEN * i as u64) as usize;
            head[o..o + 8].copy_from_slice(&d.offset.to_le_bytes());
            head[o + 8..o + 16].copy_from_slice(&d.seed.to_le_bytes());
            head[o + 16..o + 24].copy_from_slice(&d.nkeys.to_le_bytes());
            head[o + 24..o + 28].copy_from_slice(&d.seg_count.to_le_bytes());
            head[o + 28..o + 32].copy_from_slice(&d.seg_log.to_le_bytes());
        }
        file.write_all_at(&head, base)?;
        file.write_all_at(&[0u8; 8], base + data_end)?;
        let kf = keys.max(1) as f64;
        Ok(BuildStats {
            keys,
            bytes: total_len,
            bits_per_key: total_len as f64 * 8.0 / kf,
            array_bits_per_key: (data_end - table_end) as f64 * 8.0 / kf,
            nshards: nsh as u32,
            max_shard_keys: descs.iter().map(|d| d.nkeys).max().unwrap_or(0),
            failed_attempts: failed.load(Relaxed),
            duplicates_removed: dups.load(Relaxed),
            finish_secs: t0.elapsed().as_secs_f64(),
        })
    }
}

impl Drop for SfBuilder {
    fn drop(&mut self) {
        for s in 0..self.counts.len() {
            if self.counts[s] > 0 {
                let _ = fs::remove_file(self.shard_path(s));
            }
        }
    }
}

#[inline(always)]
fn prefetch(p: *const u8) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_prefetch(p as *const i8, core::arch::x86_64::_MM_HINT_T0);
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = p;
}

/// Reader.
pub struct Sf {
    file: File,
    base: u64,
    cell_bits: u32,
    mask: u8,
    nshards: u64,
    total_keys: u64,
    hash_seed: u64,
    fingerprint: bool,
    len: u64,
    descs: Vec<Desc>,
    mem: Vec<u8>,
    in_mem: bool,
}

impl Sf {
    /// Open the file and load the shard descriptors. Queries then use
    /// positioned reads (three per query) until `load` is called.
    pub fn open(path: &Path) -> io::Result<Sf> {
        Self::open_at(path, 0)
    }

    /// Open an image that starts at offset `base` of the file.
    pub fn open_at(path: &Path, base: u64) -> io::Result<Sf> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let file = File::open(path)?;
        let mut h = [0u8; HEADER_LEN as usize];
        file.read_exact_at(&mut h, base)?;
        let u32at = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let u64at = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
        if h[0..8] != SF_MAGIC {
            return Err(bad("not a static function file"));
        }
        if u32at(&h, 8) != SF_VERSION {
            return Err(bad("unknown version"));
        }
        let cell_bits = u32at(&h, 12);
        let nshards = u64at(&h, 16);
        let total_keys = u64at(&h, 24);
        let hash_seed = u64at(&h, 32);
        let flags = u32at(&h, 40);
        let desc_len = u32at(&h, 44) as u64;
        let table_off = u64at(&h, 48);
        let len = u64at(&h, 56);
        if cell_bits == 0 || cell_bits > 8 || nshards == 0 || desc_len != DESC_LEN || nshards > (1 << 32) {
            return Err(bad("bad header"));
        }
        let table_end = table_off + DESC_LEN * nshards;
        if table_end + 8 > len {
            return Err(bad("bad header"));
        }
        let mut t = vec![0u8; (DESC_LEN * nshards) as usize];
        file.read_exact_at(&mut t, base + table_off)?;
        let mut descs = Vec::with_capacity(nshards as usize);
        for i in 0..nshards as usize {
            let o = i * DESC_LEN as usize;
            let d = Desc {
                offset: u64at(&t, o),
                seed: u64at(&t, o + 8),
                nkeys: u64at(&t, o + 16),
                seg_count: u32at(&t, o + 24),
                seg_log: u32at(&t, o + 28),
            };
            if d.seg_log > 18 || d.seg_count == 0 {
                return Err(bad("bad shard descriptor"));
            }
            let m = (d.seg_count as u64 + 2) << d.seg_log;
            let bytes = (m * cell_bits as u64 + 7) / 8;
            if m > u32::MAX as u64 || d.offset < table_end || d.offset + bytes + 8 > len {
                return Err(bad("bad shard descriptor"));
            }
            descs.push(d);
        }
        Ok(Sf {
            file,
            base,
            cell_bits,
            mask: ((1u32 << cell_bits) - 1) as u8,
            nshards,
            total_keys,
            hash_seed,
            fingerprint: flags & 1 != 0,
            len,
            descs,
            mem: Vec::new(),
            in_mem: false,
        })
    }

    /// Open and load the whole image into memory.
    pub fn open_in_memory(path: &Path) -> io::Result<Sf> {
        let mut sf = Self::open(path)?;
        sf.load()?;
        Ok(sf)
    }

    /// Load the whole image into memory. Queries then make no system call.
    pub fn load(&mut self) -> io::Result<()> {
        if !self.in_mem {
            let mut mem = vec![0u8; self.len as usize];
            self.file.read_exact_at(&mut mem, self.base)?;
            self.mem = mem;
            self.in_mem = true;
        }
        Ok(())
    }

    pub fn is_in_memory(&self) -> bool {
        self.in_mem
    }
    pub fn total_keys(&self) -> u64 {
        self.total_keys
    }
    pub fn nshards(&self) -> u64 {
        self.nshards
    }
    pub fn cell_bits(&self) -> u32 {
        self.cell_bits
    }
    /// Length of the image in bytes.
    pub fn len_bytes(&self) -> u64 {
        self.len
    }
    pub fn bits_per_key(&self) -> f64 {
        self.len as f64 * 8.0 / self.total_keys.max(1) as f64
    }

    /// Bit offsets, from the start of the image, of the three cells of a key.
    #[inline(always)]
    fn locate(&self, key: u64) -> [u64; 3] {
        let h = mix64(key ^ self.hash_seed);
        let s = mulhi(h, self.nshards) as usize;
        // s < nshards = descs.len()
        let d = unsafe { self.descs.get_unchecked(s) };
        let p = positions(mix64((h & KEY_MASK).wrapping_add(d.seed)), d.seg_count, d.seg_log);
        let w = self.cell_bits as u64;
        let b = d.offset * 8;
        [b + p[0] as u64 * w, b + p[1] as u64 * w, b + p[2] as u64 * w]
    }

    /// Cell at a bit offset checked by `open` to lie inside the image.
    #[inline(always)]
    unsafe fn mem_cell(&self, bit: u64) -> u8 {
        let b = (bit >> 3) as usize;
        let sh = (bit & 7) as u32;
        let p = self.mem.as_ptr();
        let mut x = *p.add(b) as u32;
        if sh + self.cell_bits > 8 {
            x |= (*p.add(b + 1) as u32) << 8;
        }
        (x >> sh) as u8
    }

    fn file_cell(&self, bit: u64) -> io::Result<u8> {
        let sh = (bit & 7) as u32;
        let mut buf = [0u8; 2];
        let nb = if sh + self.cell_bits > 8 { 2 } else { 1 };
        self.file.read_exact_at(&mut buf[..nb], self.base + (bit >> 3))?;
        Ok((u16::from_le_bytes(buf) >> sh) as u8)
    }

    /// Value of a key. Three positioned reads if the image is not in memory.
    pub fn try_get(&self, key: u64) -> io::Result<u8> {
        let b = self.locate(key);
        if self.in_mem {
            Ok(unsafe { self.mem_cell(b[0]) ^ self.mem_cell(b[1]) ^ self.mem_cell(b[2]) } & self.mask)
        } else {
            Ok((self.file_cell(b[0])? ^ self.file_cell(b[1])? ^ self.file_cell(b[2])?) & self.mask)
        }
    }

    /// Value of a key. Panics on a read error of the file.
    #[inline]
    pub fn get(&self, key: u64) -> u8 {
        if self.in_mem {
            let b = self.locate(key);
            unsafe { (self.mem_cell(b[0]) ^ self.mem_cell(b[1]) ^ self.mem_cell(b[2])) & self.mask }
        } else {
            self.try_get(key).expect("static function file read")
        }
    }

    /// Values of many keys. With the image in memory the keys are handled 16
    /// at a time: all cells of a group are prefetched, then read.
    pub fn get_batch(&self, keys: &[u64], out: &mut [u8]) {
        assert_eq!(keys.len(), out.len());
        if !self.in_mem {
            for (k, o) in keys.iter().zip(out.iter_mut()) {
                *o = self.get(*k);
            }
            return;
        }
        const B: usize = 16;
        let ptr = self.mem.as_ptr();
        for (kc, oc) in keys.chunks(B).zip(out.chunks_mut(B)) {
            let mut bits = [[0u64; 3]; B];
            for (i, &k) in kc.iter().enumerate() {
                let b = self.locate(k);
                for j in 0..3 {
                    prefetch(unsafe { ptr.add((b[j] >> 3) as usize) });
                }
                bits[i] = b;
            }
            for (i, o) in oc.iter_mut().enumerate() {
                let b = &bits[i];
                *o = unsafe { self.mem_cell(b[0]) ^ self.mem_cell(b[1]) ^ self.mem_cell(b[2]) } & self.mask;
            }
        }
    }

    /// Fingerprint mode: true for every key of the build set, and true for
    /// another key with probability 2^-cell_bits.
    #[inline]
    pub fn contains(&self, key: u64) -> bool {
        let h = mix64(key ^ self.hash_seed);
        self.get(key) == fingerprint_of(h & KEY_MASK) & self.mask
    }
}

// ---------------------------------------------------------------------------
// Predicted plus exceptions.
//
// The caller has a predictor of the value. For each key it gives the value
// and a flag "the predictor is right". The file holds a 1-bit static function
// over all keys (1 = exception) and a 2-bit static function over the
// exceptions. Space is about 1.125 + 2.25 * e bits per key for an exception
// rate e.
//
// Container: 64-byte header, then the two images.
//   0  magic "G2048SFX"
//   8  u32 version, 12 u32 zero
//   16 u64 offset of the 1-bit image, 24 u64 its length
//   32 u64 offset of the 2-bit image, 40 u64 its length
//   48 u64 total keys, 56 u64 exceptions
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct ExcStats {
    pub keys: u64,
    pub exceptions: u64,
    pub bytes: u64,
    pub bits_per_key: f64,
    pub flag: BuildStats,
    pub exc: BuildStats,
}

pub struct ExcBuilder {
    flag: SfBuilder,
    exc: SfBuilder,
}

impl ExcBuilder {
    /// `expected_exceptions` only sizes the shards of the exception function.
    pub fn new(tmp_dir: &Path, expected_keys: u64, expected_exceptions: u64) -> io::Result<Self> {
        Self::with_configs(tmp_dir, SfConfig::new(1, expected_keys), SfConfig::new(2, expected_exceptions))
    }

    pub fn with_configs(tmp_dir: &Path, flag: SfConfig, exc: SfConfig) -> io::Result<Self> {
        if flag.cell_bits != 1 || exc.cell_bits != 2 || flag.fingerprint || exc.fingerprint {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "need a 1-bit and a 2-bit configuration"));
        }
        Ok(ExcBuilder { flag: SfBuilder::new(tmp_dir, flag)?, exc: SfBuilder::new(tmp_dir, exc)? })
    }

    /// Add (key, value, predictor is right) triples in any order.
    pub fn push(&mut self, items: &[(u64, u8, bool)]) -> io::Result<()> {
        for &(k, v, right) in items {
            self.flag.push_one(k, !right as u8)?;
            if !right {
                self.exc.push_one(k, v)?;
            }
        }
        Ok(())
    }

    pub fn finish(self, path: &Path) -> io::Result<ExcStats> {
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path)?;
        let off_a = 64u64;
        let a = self.flag.finish_at(&file, off_a)?;
        let off_b = off_a + a.bytes;
        let b = self.exc.finish_at(&file, off_b)?;
        let mut h = [0u8; 64];
        h[0..8].copy_from_slice(&SFX_MAGIC);
        h[8..12].copy_from_slice(&SF_VERSION.to_le_bytes());
        h[16..24].copy_from_slice(&off_a.to_le_bytes());
        h[24..32].copy_from_slice(&a.bytes.to_le_bytes());
        h[32..40].copy_from_slice(&off_b.to_le_bytes());
        h[40..48].copy_from_slice(&b.bytes.to_le_bytes());
        h[48..56].copy_from_slice(&a.keys.to_le_bytes());
        h[56..64].copy_from_slice(&b.keys.to_le_bytes());
        file.write_all_at(&h, 0)?;
        let bytes = off_b + b.bytes;
        Ok(ExcStats {
            keys: a.keys,
            exceptions: b.keys,
            bytes,
            bits_per_key: bytes as f64 * 8.0 / a.keys.max(1) as f64,
            flag: a,
            exc: b,
        })
    }
}

pub struct ExcSf {
    flag: Sf,
    exc: Sf,
    keys: u64,
    exceptions: u64,
    bytes: u64,
}

impl ExcSf {
    pub fn open(path: &Path) -> io::Result<ExcSf> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let file = File::open(path)?;
        let mut h = [0u8; 64];
        file.read_exact_at(&mut h, 0)?;
        let u64at = |o: usize| u64::from_le_bytes(h[o..o + 8].try_into().unwrap());
        if h[0..8] != SFX_MAGIC {
            return Err(bad("not a predicted plus exceptions file"));
        }
        if u32::from_le_bytes(h[8..12].try_into().unwrap()) != SF_VERSION {
            return Err(bad("unknown version"));
        }
        let flag = Sf::open_at(path, u64at(16))?;
        let exc = Sf::open_at(path, u64at(32))?;
        if flag.cell_bits != 1 || exc.cell_bits != 2 {
            return Err(bad("bad cell widths"));
        }
        Ok(ExcSf { flag, exc, keys: u64at(48), exceptions: u64at(56), bytes: u64at(32) + u64at(40) })
    }

    /// Load both images into memory.
    pub fn load(&mut self) -> io::Result<()> {
        self.flag.load()?;
        self.exc.load()
    }

    pub fn total_keys(&self) -> u64 {
        self.keys
    }
    pub fn exceptions(&self) -> u64 {
        self.exceptions
    }
    pub fn len_bytes(&self) -> u64 {
        self.bytes
    }
    pub fn bits_per_key(&self) -> f64 {
        self.bytes as f64 * 8.0 / self.keys.max(1) as f64
    }

    /// None if the predictor is right for this key, else the stored value.
    #[inline]
    pub fn lookup(&self, key: u64) -> Option<u8> {
        if self.flag.get(key) == 0 {
            None
        } else {
            Some(self.exc.get(key))
        }
    }

    /// Value of a key. `predicted` is called only if the predictor is right.
    #[inline]
    pub fn get_with<F: FnOnce() -> u8>(&self, key: u64, predicted: F) -> u8 {
        match self.lookup(key) {
            Some(v) => v,
            None => predicted(),
        }
    }
}
