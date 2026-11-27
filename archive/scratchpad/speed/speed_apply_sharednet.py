#!/usr/bin/env python3
"""runs/speed_apply_sharednet.py [CRATE]: one copy of a big network in memory for all the runs of the machine (speed agent,
2026-11-19 evening, asked by the coordinator).

Before: every process that loads a network reads the whole weight file into a private buffer (5.9 GB for f94), so three
runs of the network hold 17.6 GB and the memory budget, not the cores, decides how many run side by side.
After: `Net.w` is a `W`, which reads as a `[f32]` (every `net.w[i]`, `net.w.as_ptr()`, `net.w.len()` works as before). For
a weight file of 1 GiB or more the weights are a read-only mapping of a copy of the file on the data disk
(G2048_NETSHARE_DIR, default /mnt/steamlibrary/g2048math/shared), shared by every process that maps it: the kernel keeps
one copy of the pages in its page cache. The copy is made once, in 64 MB blocks, under a lock; it is never written after
its rename, so a trainer that rewrites the source in place cannot change a running player. Its 4096-byte header holds
the size, modification time, inode and device of the source and a checksum of the source's bytes; at each load the
source is checked against it (a stat; if the stat differs, the full checksum), and a copy that no longer matches is
made again under the same name (the running mappings keep the old one). With --fold (`Net::relabel`) the network maps
a second copy that holds the relabelled weights, made the same way, so --fold costs no private memory either.
A write through `DerefMut` (trainers) goes to private pages of the writer (MAP_PRIVATE): the copy and the other
processes never see it. G2048_NETSHARE=0: the private buffer, as before. G2048_NETSHARE=1: also for small files.
Same values: the mapping holds the same bytes as the private buffer (and the folded copy the bytes `relabel` writes).
A lazy load (G2048_LOADFROM, luck --lazy) maps the whole copy; the tables a run never reads are never brought in.
Also changed: two lines that empty a network's weights (src/net16.rs, src/bin/envfit.rs) and two clones into a plain
vector (src/gpuleaf.rs, src/bin/splitcheck.rs), which the new type needs.
Check: runs/speed_check_sharednet.sh OLD_LUCK NEW_LUCK.
"""
import sys
root = (sys.argv[1] if len(sys.argv) > 1 else '.').rstrip('/') + '/'
def patch(path, pairs):
    p = root + path; s = open(p).read()
    if 'G2048_NETSHARE' in s or 'Vec::new().into()' in s or 'net.w.to_vec()' in s: print(f'{path}: already applied'); return
    for old, new in pairs:
        assert s.count(old) == 1, (path, old[:70], s.count(old)); s = s.replace(old, new)
    open(p, 'w').write(s); print(f'{path}: patched')

W_CODE = r'''
/// The weights of a network (runs/speed_apply_sharednet.py, 2026-11-19): a private buffer, or a mapping of a copy of the
/// weight file on the data disk that all processes share. Reads as a `[f32]`. A write goes to a private page (MAP_PRIVATE).
pub struct W { p: *mut f32, n: usize, #[allow(dead_code)] own: Vec<f32>, map: Option<WMap> }   // own: holds the private buffer that p points into
struct WMap { base: usize, bytes: usize, src: String, sh: u32 }
unsafe impl Send for W {}
unsafe impl Sync for W {}
impl std::ops::Deref for W { type Target = [f32]; #[inline(always)] fn deref(&self) -> &[f32] { unsafe { std::slice::from_raw_parts(self.p, self.n) } } }
impl std::ops::DerefMut for W { #[inline(always)] fn deref_mut(&mut self) -> &mut [f32] { unsafe { std::slice::from_raw_parts_mut(self.p, self.n) } } }
impl From<Vec<f32>> for W { fn from(mut v: Vec<f32>) -> W { W { p: v.as_mut_ptr(), n: v.len(), own: v, map: None } } }
impl Clone for W {
    /// a shared network maps its copy again (no memory); a private one is copied, as a Vec was
    fn clone(&self) -> W {
        match &self.map { Some(m) => W::map_copy(&m.src, m.sh).unwrap_or_else(|e| panic!("shared network {}: {e}", m.src)), None => W::from(self.to_vec()) }
    }
}
impl Drop for W { fn drop(&mut self) { if let Some(m) = &self.map { unsafe { w_munmap(m.base as *mut _, m.bytes); } } } }
extern "C" {
    #[link_name = "mmap"] fn w_mmap(addr: *mut core::ffi::c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut core::ffi::c_void;
    #[link_name = "munmap"] fn w_munmap(addr: *mut core::ffi::c_void, len: usize) -> i32;
    #[link_name = "flock"] fn w_flock(fd: i32, op: i32) -> i32;
}
const W_HEAD: usize = 4096;
const W_MAGIC: &[u8; 8] = b"G2048W01";
/// the checksum of the weight files: 64 MB blocks hashed in parallel (four lanes of 64-bit words each), combined in order
pub fn w_checksum(bytes: &[u8]) -> u64 {
    use rayon::prelude::*;
    let hs: Vec<u64> = bytes.par_chunks(1 << 26).map(w_block_hash).collect();
    hs.iter().fold(0x2048_5EED_u64 ^ bytes.len() as u64, |h, &x| w_mix(h ^ x))
}
#[inline(always)] fn w_mix(h: u64) -> u64 { let h = (h ^ (h >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15); h ^ (h >> 29) }
fn w_block_hash(b: &[u8]) -> u64 {
    let mut l = [1u64, 2, 3, 4];
    let mut it = b.chunks_exact(32);
    for c in &mut it { for k in 0..4 { let x = u64::from_le_bytes(c[8 * k..8 * k + 8].try_into().unwrap()); l[k] = (l[k] ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29); } }
    let mut h = w_mix(l[0] ^ w_mix(l[1] ^ w_mix(l[2] ^ w_mix(l[3]))));
    for &x in it.remainder() { h = w_mix(h ^ x as u64); }
    w_mix(h ^ b.len() as u64)
}
/// the checksum of a file, read in 64 MB blocks
fn w_file_checksum(path: &str) -> std::io::Result<(u64, u64)> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?; let n = f.metadata()?.len();
    let mut buf = vec![0u8; 1 << 26]; let mut hs = Vec::new(); let mut left = n as usize;
    while left > 0 { let k = left.min(1 << 26); f.read_exact(&mut buf[..k])?; hs.push(w_block_hash(&buf[..k])); left -= k; }
    Ok((n, hs.iter().fold(0x2048_5EED_u64 ^ n, |h, &x| w_mix(h ^ x))))
}
fn w_stat(path: &str) -> std::io::Result<[u64; 5]> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path)?;
    Ok([m.len(), m.mtime() as u64, m.mtime_nsec() as u64, m.ino(), m.dev()])
}
impl W {
    /// true when the weights are the shared mapping of a copy on the data disk
    pub fn is_shared(&self) -> bool { self.map.is_some() }
    /// G2048_NETSHARE: 0 = private, 1 = always shared, unset = shared for files of 1 GiB or more
    fn share_wanted(path: &str) -> bool {
        match std::env::var("G2048_NETSHARE").as_deref() { Ok("0") => false, Ok("1") => true,
            _ => std::fs::metadata(path).map_or(false, |m| m.len() >= 1 << 30) }
    }
    /// the weights of a file: shared when wanted and the data disk takes the copy, else private (load_f32)
    pub fn load(path: &str) -> W {
        if Self::share_wanted(path) {
            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        W::from(load_f32(path))
    }
    /// `load_f32_tables` for a private load; a shared one maps the whole copy (the other tables are never brought in)
    pub fn load_tables(path: &str, tl: usize, tables: &[usize]) -> W {
        if Self::share_wanted(path) {
            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        W::from(load_f32_tables(path, tl, tables))
    }
    /// the relabelled weights (`Net::relabel`) of a shared network: its folded copy, mapped
    pub fn folded(&self) -> Option<W> {
        let m = self.map.as_ref()?; if m.sh != 63 { return None; }
        Some(Self::map_copy(&m.src, FOLD_SH).unwrap_or_else(|e| panic!("shared network {}: the folded copy: {e}", m.src)))
    }
    /// the path of the copy of `src` with relabelling shift `sh` (63 = file order)
    fn copy_path(src: &str, sh: u32) -> std::io::Result<String> {
        let dir = std::env::var("G2048_NETSHARE_DIR").unwrap_or_else(|_| "/mnt/steamlibrary/g2048math/shared".into());
        let canon = std::fs::canonicalize(src)?; let cs = canon.to_string_lossy();
        let base = canon.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        let key = w_block_hash(cs.as_bytes());
        Ok(format!("{dir}/{base}.{key:016x}.{}", if sh == 63 { "plain".to_string() } else { format!("fold{sh}") }))
    }
    /// is the copy at `cp` made from the file `src` as it is now? (header: magic, shift, stat and checksum of the source)
    fn copy_ok(cp: &str, src: &str, sh: u32) -> std::io::Result<bool> {
        use std::io::Read;
        let mut h = [0u8; 72];
        let mut f = match std::fs::File::open(cp) { Ok(f) => f, Err(_) => return Ok(false) };
        if f.read_exact(&mut h).is_err() { return Ok(false); }
        let g = |k: usize| u64::from_le_bytes(h[8 * k..8 * k + 8].try_into().unwrap());
        let st = w_stat(src)?;
        if &h[0..8] != W_MAGIC || g(1) != sh as u64 || g(2) != st[0] || f.metadata()?.len() != W_HEAD as u64 + st[0] { return Ok(false); }
        if (g(3), g(4), g(5), g(6)) == (st[1], st[2], st[3], st[4]) { return Ok(true); }
        // the source was touched (copied, rewritten): its bytes decide
        Ok(w_file_checksum(src)?.1 == g(7))
    }
    /// write the copy: the source in 64 MB blocks, relabelled block by block when sh != 63, then renamed into place
    fn make_copy(cp: &str, src: &str, sh: u32) -> std::io::Result<()> {
        use std::io::{Read, Write};
        let t0 = std::time::Instant::now();
        let st = w_stat(src)?; let tmp = format!("{cp}.tmp{}", std::process::id());
        let mut fi = std::fs::File::open(src)?;
        let mut fo = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(&tmp)?);
        fo.write_all(&[0u8; W_HEAD])?;
        let blk = 4usize << 24;   // one pattern block of an 8x6 network (2^24 weights)
        let mut buf = vec![0u8; blk]; let mut out = vec![0u8; blk]; let mut hs = Vec::new(); let mut left = st[0] as usize;
        while left > 0 {
            let k = left.min(blk); fi.read_exact(&mut buf[..k])?; hs.push(w_block_hash(&buf[..k]));
            if sh != 63 && k == blk {
                // the move of `Net::relabel`: the weight of index i goes to i ^ (i >> sh)
                let s: &[f32] = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const f32, 1 << 24) };
                let d: &mut [f32] = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr() as *mut f32, 1 << 24) };
                for i in 0..(1usize << 24) { d[i ^ (i >> sh)] = s[i]; }
                fo.write_all(&out)?;
            } else { fo.write_all(&buf[..k])?; }
            left -= k;
        }
        let sum = hs.iter().fold(0x2048_5EED_u64 ^ st[0], |h, &x| w_mix(h ^ x));
        let mut f = fo.into_inner().map_err(|e| e.into_error())?;
        let mut h = [0u8; 72]; h[0..8].copy_from_slice(W_MAGIC);
        for (k, v) in [sh as u64, st[0], st[1], st[2], st[3], st[4], sum].iter().enumerate() { h[8 * (k + 1)..8 * (k + 2)].copy_from_slice(&v.to_le_bytes()); }
        use std::io::{Seek, SeekFrom}; f.seek(SeekFrom::Start(0))?; f.write_all(&h)?; f.sync_all()?; drop(f);
        // the source must not have changed while it was read
        if w_stat(src)? != st { let _ = std::fs::remove_file(&tmp); return Err(std::io::Error::other(format!("{src} changed while its copy was made"))); }
        std::fs::rename(&tmp, cp)?;
        eprintln!("shared network: {cp} made from {src} in {:.1} s", t0.elapsed().as_secs_f64());
        Ok(())
    }
    /// map the copy of `src` (made or made again first when needed, under a lock)
    fn map_copy(src: &str, sh: u32) -> std::io::Result<W> {
        use std::os::unix::io::AsRawFd;
        if cfg!(target_endian = "big") { return Err(std::io::Error::other("big-endian machine")); }
        let cp = Self::copy_path(src, sh)?;
        if !Self::copy_ok(&cp, src, sh)? {
            if let Some(d) = std::path::Path::new(&cp).parent() { std::fs::create_dir_all(d)?; }
            let lk = std::fs::OpenOptions::new().create(true).write(true).open(format!("{cp}.lock"))?;
            if unsafe { w_flock(lk.as_raw_fd(), 2) } != 0 { return Err(std::io::Error::last_os_error()); }
            if !Self::copy_ok(&cp, src, sh)? { Self::make_copy(&cp, src, sh)?; }
            drop(lk);
        }
        let f = std::fs::File::open(&cp)?; let bytes = f.metadata()?.len() as usize;
        if bytes < W_HEAD || (bytes - W_HEAD) % 4 != 0 { return Err(std::io::Error::other(format!("{cp}: bad size"))); }
        let base = unsafe { w_mmap(std::ptr::null_mut(), bytes, 1 | 2, 2, f.as_raw_fd(), 0) };   // PROT_READ | PROT_WRITE, MAP_PRIVATE
        if base as isize == -1 { return Err(std::io::Error::last_os_error()); }
        let n = (bytes - W_HEAD) / 4; let p = unsafe { (base as *mut u8).add(W_HEAD) as *mut f32 };
        advise_small(p, n);
        Ok(W { p, n, own: Vec::new(), map: Some(WMap { base: base as usize, bytes, src: src.to_string(), sh }) })
    }
}
'''

patch('src/net.rs', [
    ("pub struct Net { pub w: Vec<f32>, ", "pub struct Net { pub w: W, "),
    ("    pub fn from_weights(w: Vec<f32>, net: &str) -> Self {\n", "    pub fn from_weights(w: impl Into<W>, net: &str) -> Self {\n        let w: W = w.into();\n"),
    ("        Self::from_weights(load_f32(path), net)\n", "        Self::from_weights(W::load(path), net)\n"),
    ("        (Self::from_weights(load_f32_tables(path, tl, &tables), net), tables)", "        (Self::from_weights(W::load_tables(path, tl, &tables), net), tables)"),
    ("""        assert!(self.fast8 && self.sh == 24 && self.id < 64 && self.fsh() == 63, "relabel: an 8x6 network in file order is needed");\n""",
     """        assert!(self.fast8 && self.sh == 24 && self.id < 64 && self.fsh() == 63, "relabel: an 8x6 network in file order is needed");\n"""
     """        // a shared network maps its relabelled copy instead (runs/speed_apply_sharednet.py): no private memory\n"""
     """        if let Some(f) = self.w.folded() { assert_eq!(f.len(), self.w.len(), "relabel: the folded copy has another size"); self.w = f; FOLDED.fetch_or(1u64 << self.id, std::sync::atomic::Ordering::Relaxed); return; }\n"""),
    ("\nimpl Net {\n    /// G2048_LOADFROM=SUM:", W_CODE + "\nimpl Net {\n    /// G2048_LOADFROM=SUM:"),
])
patch('src/net16.rs', [("        rule.w = Vec::new();\n", "        rule.w = Vec::new().into();\n")])
patch('src/bin/envfit.rs', [("n.w = Vec::new(); n };", "n.w = Vec::new().into(); n };")])
patch('src/bin/splitcheck.rs', [("let h = n2.w.len() / 2; let mut w = n2.w.clone();", "let h = n2.w.len() / 2; let mut w = n2.w.to_vec();")])
patch('src/gpuleaf.rs', [("        let w = net.w.clone(); let stages = net.stages;", "        let w = net.w.to_vec(); let stages = net.stages;")])
