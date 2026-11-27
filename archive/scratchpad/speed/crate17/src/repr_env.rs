//! The envelope table (--envpol) read on demand (data agent, 2026-11-21).
//!
//! The table is a file of 9-byte records (board u64 little-endian, move u8), sorted by tile sum, then by board.
//! The old reader maps it with MAP_POPULATE and checks every record at start: 2.03 GB resident in each player job.
//! This reader does not map it: a lookup preads the at most K records of its range (2,304 bytes) into a stack buffer,
//! with POSIX_FADV_RANDOM on the file, so the job holds none of it and the page cache holds only the pages read.
//! (A first version mapped it without MAP_POPULATE and with MADV_RANDOM: 606 MB resident after 1,000 games, because a
//! fault also maps the cached pages around it.)
//! A sidecar file FILE.eix holds the first record of every layer and the board of every K-th record. A lookup is a
//! binary search over the samples of its layer (in RAM), then a binary search over at most K records (1 or 2 pages).
//! Before that, the key of the board (the board with every cell under 2^G cleared, G = 11) is looked up in the sorted keys
//! of its layer, in RAM (77k keys, 0.6 MB). A board whose key is absent is not in the table, so it touches no page: this
//! answers 97.8% of the misses of real games (r4_s30001). The answer is the same as the old reader's: a record's key is in
//! its layer's keys by construction, and the records searched are the same sorted records of the same layer.
//!
//! Sidecar format "G2048EI2": magic, then u64 fields: source length in bytes, source mtime in ns, n records, K, s0 (tile
//! sum of the first record), number of layers L, G, number of keys NK, then L + 1 layer starts, then ceil(n / K) sample
//! boards (record j * K), then L + 1 key starts, then NK keys (sorted within each layer).
//! The sidecar is written by `repr_envidx FILE`, which also runs the full check of the old reader once.

use std::os::unix::fs::MetadataExt;

pub const EIX_MAGIC: &[u8; 8] = b"G2048EI2";
pub const EIX_K: usize = 256;
pub const EIX_G: u64 = 11;
#[inline(always)] pub fn key(b: u64, g: u64) -> u64 { let mut k = 0u64; for c in 0..16 { let x = (b >> (4 * c)) & 15; if x >= g { k |= x << (4 * c); } } k }

extern "C" {
    fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
    fn madvise(a: *mut u8, l: usize, adv: i32) -> i32;
    fn posix_fadvise(fd: i32, o: i64, l: i64, adv: i32) -> i32;
}

pub struct EnvLazy { pub v: &'static [u8], f: std::fs::File, pub reads: std::sync::atomic::AtomicU64, pub s0: u64, pub st: Vec<usize>, k: usize, smp: Vec<u64>, g: u64, kst: Vec<usize>, keys: Vec<u64> }

fn stamp(path: &str) -> (u64, u64) { let m = std::fs::metadata(path).unwrap(); (m.len(), (m.mtime() as u64) * 1_000_000_000 + m.mtime_nsec() as u64) }
#[inline(always)] fn bd(v: &[u8], k: usize) -> u64 { u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap()) }

/// map without MAP_POPULATE, with MADV_RANDOM (no read-ahead around a fault)
pub fn map_lazy(path: &str) -> &'static [u8] {
    let f = std::fs::File::open(path).unwrap(); let len = f.metadata().unwrap().len() as usize;
    assert!(len > 0 && len % 9 == 0, "--envpol: records of 9 bytes");
    let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) };
    assert!(m as isize != -1, "--envpol: mmap failed");
    unsafe { madvise(m, len, 1); }
    unsafe { std::slice::from_raw_parts(m, len) }
}

/// the full check of the old reader and the sidecar contents (for repr_envidx)
pub fn build_index(path: &str) -> Vec<u8> {
    let (len, mt) = stamp(path);
    let v = std::fs::read(path).unwrap(); assert_eq!(v.len() as u64, len); assert!(len > 0 && len % 9 == 0, "records of 9 bytes");
    let n = v.len() / 9; let s0 = crate::net::tile_sum(bd(&v, 0));
    for k in 0..n { assert!(v[9 * k + 8] < 4, "a move is not 0 to 3");
        if k > 0 { let (x, y) = (bd(&v, k - 1), bd(&v, k)); let (sx, sy) = (crate::net::tile_sum(x), crate::net::tile_sum(y));
            assert!(sy > sx || (sy == sx && y > x), "the records are not sorted by tile sum, then by board"); } }
    let lay = |k: usize| ((crate::net::tile_sum(bd(&v, k)) - s0) / 2) as usize; let lmax = lay(n - 1);
    let mut st: Vec<usize> = (0..=lmax).map(|l| { let (mut a, mut b) = (0usize, n); while a < b { let m = (a + b) / 2; if lay(m) < l { a = m + 1 } else { b = m } } a }).collect();
    st.push(n);
    let mut o = Vec::new(); o.extend_from_slice(EIX_MAGIC);
    let mut kst = vec![0usize]; let mut keys: Vec<u64> = Vec::new();
    for l in 0..st.len() - 1 { let mut ks: Vec<u64> = (st[l]..st[l + 1]).map(|k| key(bd(&v, k), EIX_G)).collect(); ks.sort_unstable(); ks.dedup(); keys.extend(ks); kst.push(keys.len()); }
    for x in [len, mt, n as u64, EIX_K as u64, s0, (st.len() - 1) as u64, EIX_G, keys.len() as u64] { o.extend_from_slice(&x.to_le_bytes()); }
    for &s in &st { o.extend_from_slice(&(s as u64).to_le_bytes()); }
    for j in (0..n).step_by(EIX_K) { o.extend_from_slice(&bd(&v, j).to_le_bytes()); }
    for &s in &kst { o.extend_from_slice(&(s as u64).to_le_bytes()); }
    for &x in &keys { o.extend_from_slice(&x.to_le_bytes()); }
    o
}

impl EnvLazy {
    /// None when the sidecar is missing or does not match the file (length or mtime): the caller then uses the old reader.
    pub fn open(path: &str) -> Option<EnvLazy> {
        let d = std::fs::read(format!("{path}.eix")).ok()?; if d.len() < 72 || &d[0..8] != EIX_MAGIC { return None; }
        let u = |i: usize| u64::from_le_bytes(d[8 + 8 * i..16 + 8 * i].try_into().unwrap());
        let (len, mt) = stamp(path); if u(0) != len || u(1) != mt { eprintln!("--envpol: {path}.eix does not match the file, the old reader is used"); return None; }
        let (n, k, s0, nl, g, nk) = (u(2) as usize, u(3) as usize, u(4), u(5) as usize, u(6), u(7) as usize);
        let ns = n.div_ceil(k); if d.len() != 72 + 16 * (nl + 1) + 8 * ns + 8 * nk || n * 9 != len as usize { return None; }
        let st: Vec<usize> = (0..=nl).map(|i| u(8 + i) as usize).collect();
        let smp: Vec<u64> = (0..ns).map(|j| u(9 + nl + j)).collect();
        let kst: Vec<usize> = (0..=nl).map(|i| u(9 + nl + ns + i) as usize).collect();
        let keys: Vec<u64> = (0..nk).map(|j| u(10 + 2 * nl + ns + j)).collect();
        let f = std::fs::File::open(path).ok()?; unsafe { posix_fadvise(std::os::unix::io::AsRawFd::as_raw_fd(&f), 0, 0, 1); }
        eprintln!("--envpol: {n} boards, {nl} layers, tile sums {s0} to {}, read on demand by pread ({:.2} GB file, index {:.1} MB in memory)", s0 + 2 * (nl as u64 - 1), len as f64 / 1e9, d.len() as f64 / 1e6);
        Some(EnvLazy { v: &[], f, reads: Default::default(), s0, st, k, smp, g, kst, keys })
    }
    /// the stored move of board b with tile sum `sum`, as the old envmove
    #[inline] pub fn get(&self, b: u64, sum: u64) -> Option<usize> {
        let (r0, r1) = self.range(b, sum)?;
        let mut buf = [0u8; 9 * EIX_K]; assert!(r1 - r0 <= EIX_K); let v = &mut buf[..9 * (r1 - r0)];
        std::os::unix::fs::FileExt::read_exact_at(&self.f, v, 9 * r0 as u64).unwrap(); self.reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (mut lo, mut hi) = (0usize, r1 - r0);
        while lo < hi { let m = (lo + hi) / 2; let x = bd(v, m);
            if x == b { return Some(v[9 * m + 8] as usize); } if x < b { lo = m + 1; } else { hi = m; } }
        None
    }
    /// the records [r0, r1) that hold b if the table has it; None when the layer or the key says it is absent
    #[inline] pub fn range(&self, b: u64, sum: u64) -> Option<(usize, usize)> {
        if sum < self.s0 { return None; } let l = ((sum - self.s0) / 2) as usize; if l + 1 >= self.st.len() { return None; }
        let (lo, hi) = (self.st[l], self.st[l + 1]); if lo >= hi { return None; }
        if self.keys[self.kst[l]..self.kst[l + 1]].binary_search(&key(b, self.g)).is_err() { return None; }
        // samples j with j * K in [lo, hi): the last one with a board <= b bounds the range
        let (j0, j1) = (lo.div_ceil(self.k), hi.div_ceil(self.k));
        let (mut a, mut z) = (j0, j1); while a < z { let m = (a + z) / 2; if self.smp[m] <= b { a = m + 1 } else { z = m } }
        let (r0, r1) = if a == j0 { (lo, (j0 * self.k).min(hi)) } else { ((a - 1) * self.k, (a * self.k).min(hi)) };
        if r0 >= r1 { return None; } Some((r0, r1))
    }
}
