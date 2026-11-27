//! repr_zread (data agent, 2026-11-21): a reader of the masked-table layers of blkl::write_sparse_z that returns the
//! same mask as blkl::ZLayer::read for every state, with less work per lookup:
//!  - no 16 KB buffer zeroed per chunk and no Vec allocated per chunk (one reusable buffer per thread);
//!  - POSIX_FADV_RANDOM on the three files, so the kernel does not read ahead around each random pread
//!    (the inventory run read 3.2 GB from the disk for 100 games);
//!  - the bitmap chunk is decoded once per lookup and its popcount starts at the 4,096-state block, as before.
//! Files: L{h}.zb (zstd frames of the bitmap of the states with advice), L{h}.zn (zstd frames of their 4-bit masks),
//! L{h}.cnt (u64 per 4,096 states: states with advice before the block), L{h}.zi (frame offsets).
use std::cell::RefCell;
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::os::unix::io::AsRawFd;

pub const ZCH: usize = 16384;
extern "C" { fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32;
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8; fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32; }
/// G2048_LEV bits 2 and 32 (architecture agent, 2026-11-24): a read-only mapping of a whole file, made on the first lookup, with
/// MADV_RANDOM (as POSIX_FADV_RANDOM for pread); 0 when the mapping fails (the lookup then uses pread, as before)
fn map_file(f: &File, need: usize) -> usize { let len = f.metadata().map(|m| m.len() as usize).unwrap_or(0); if len == 0 || len < need { return 0; }
    let p = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0) }; if p as isize == -1 || p.is_null() { return 0; }
    unsafe { madvise(p, len, 1); } p as usize }
thread_local! { static BUF: RefCell<(Vec<u8>, Vec<u8>)> = RefCell::new((vec![0u8; ZCH], Vec::with_capacity(ZCH + 1024))); }

pub struct FastZ { zb: File, zn: File, cnt: File, ob: Vec<u64>, on: Vec<u64> }
impl FastZ {
    pub fn open(dir: &str, h: usize, random: bool) -> Option<FastZ> {
        let op = |e: &str| { let f = format!("{dir}/L{h}.{e}"); match File::open(&f) { Ok(x) => Some(x), Err(er) if er.kind() == std::io::ErrorKind::NotFound => None, Err(er) => panic!("{f}: {er}") } };
        let (zb, zn, cnt) = (op("zb")?, op("zn")?, op("cnt")?);
        if random { for f in [&zb, &zn, &cnt] { unsafe { posix_fadvise(f.as_raw_fd(), 0, 0, 1); } } }   // 1 = POSIX_FADV_RANDOM
        let zi: Vec<u64> = std::fs::read(format!("{dir}/L{h}.zi")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (nb, nn) = (zi[0] as usize, zi[1] as usize); assert!(zi.len() == 2 + nb + 1 + nn + 1);
        Some(FastZ { zb, zn, cnt, ob: zi[2..3 + nb].to_vec(), on: zi[3 + nb..].to_vec() })
    }
    /// decode chunk c of a file into raw (reused), return its length (0 = no such chunk)
    #[inline] fn chunk(f: &File, off: &[u64], c: usize, raw: &mut Vec<u8>, comp: &mut Vec<u8>) -> usize {
        if c + 1 >= off.len() { return 0; }
        let n = (off[c + 1] - off[c]) as usize; if comp.len() < n { comp.resize(n, 0); }
        f.read_exact_at(&mut comp[..n], off[c]).unwrap(); crate::zs::decompress(&comp[..n], &mut raw[..]) }
    pub fn read(&self, i: usize) -> u8 { BUF.with(|b| { let (raw, comp) = &mut *b.borrow_mut();
        let byte = i / 8; let n = Self::chunk(&self.zb, &self.ob, byte / ZCH, raw, comp); let inb = byte % ZCH;
        if inb >= n || raw[inb] >> (i % 8) & 1 == 0 { return 0; }
        let blk = i / 4096; let bs = (blk * 512) % ZCH;
        let mut before = (raw[inb] & ((1u8 << (i % 8)) - 1)).count_ones();
        // 8 bytes at a time from the block start (the same count as the byte loop of blkl)
        let mut j = bs; while j + 8 <= inb { before += u64::from_le_bytes(raw[j..j + 8].try_into().unwrap()).count_ones(); j += 8; }
        while j < inb { before += raw[j].count_ones(); j += 1; }
        let mut c8 = [0u8; 8]; self.cnt.read_exact_at(&mut c8, (8 * blk) as u64).unwrap(); let k = u64::from_le_bytes(c8) as usize + before as usize;
        let n2 = Self::chunk(&self.zn, &self.on, (k / 2) / ZCH, raw, comp); assert!((k / 2) % ZCH < n2); (raw[(k / 2) % ZCH] >> (4 * (k & 1))) & 15 }) }
    /// the chunk ids a lookup decodes (for cache counts): (bitmap chunk, mask chunk or usize::MAX)
    pub fn chunks_of(&self, i: usize, mask_read: bool) -> (usize, usize) { let c = (i / 8) / ZCH; if !mask_read { return (c, usize::MAX); }
        BUF.with(|b| { let (raw, comp) = &mut *b.borrow_mut(); let byte = i / 8; let _ = Self::chunk(&self.zb, &self.ob, c, raw, comp); let inb = byte % ZCH;
            let blk = i / 4096; let bs = (blk * 512) % ZCH; let mut before = (raw[inb] & ((1u8 << (i % 8)) - 1)).count_ones(); for j in bs..inb { before += raw[j].count_ones(); }
            let mut c8 = [0u8; 8]; self.cnt.read_exact_at(&mut c8, (8 * blk) as u64).unwrap(); let k = u64::from_le_bytes(c8) as usize + before as usize; (c, (k / 2) / ZCH) }) }
}

/// The block form of a layer ("G2048ZK1", data agent 2026-11-21): one zstd frame per block of 4,096 states, holding
/// the 512 bytes of the bitmap of the block (fewer for the last block) and then the 4-bit masks of the states of the
/// block whose bit is set, two per byte, low nibble first. A block whose bitmap is all zero has no frame.
/// L{h}.zk: magic "G2048ZK1", u64 length of the bitmap in bytes, u32 length of the dictionary, the dictionary (zstd
/// trained on the blocks of the layer; length 0 = none), then the frames. L{h}.zo: u64 offset in L{h}.zk of the frame
/// of every block, and one more at the end. A lookup reads two offsets and one frame of about 0.5 to 2.5 KB.
/// Claim (for the Lean agent): for every state index i, BlockZ::read(i) == ZLayer::read(i) of the layer it was
/// converted from. The converter (src/bin/repr_zconv.rs) checks that every frame decodes to the block it was made of.
pub const ZK_MAGIC: [u8; 8] = *b"G2048ZK1";
pub const ZK_BLOCK: usize = 4096;
/// G2048_DDLAZY=1 (data agent, 2026-11-21): the dictionary of a layer is read and digested on the first lookup in that
/// layer instead of at open. At open the 11,346 dictionaries of the six block tables cost 414 MB of private memory per job
/// (37.4 KB each). The decoded bytes are the same: the same dictionary decodes the same frame.
pub struct BlockZ { zk: File, zo: File, nbytes: usize, nblk: usize, dl: usize, dd: std::sync::OnceLock<Option<crate::repr_zdict::DDict>>, mo: std::sync::OnceLock<usize>, mk: std::sync::OnceLock<usize> }
fn dd_lazy() -> bool { static L: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *L.get_or_init(|| std::env::var("G2048_DDLAZY").map_or(false, |v| v == "1")) }
impl BlockZ {
    pub fn has_dict(&self) -> bool { self.dl > 0 }
    /// layers whose dictionary is digested now
    pub fn dict_loaded(&self) -> bool { matches!(self.dd.get(), Some(Some(_))) }
    fn ddict(&self) -> &Option<crate::repr_zdict::DDict> { self.dd.get_or_init(|| { if self.dl == 0 { return None; }
        let mut dict = vec![0u8; self.dl]; self.zk.read_exact_at(&mut dict, 20).unwrap(); Some(crate::repr_zdict::DDict::new(&dict)) }) }
    pub fn open(dir: &str, h: usize) -> Option<BlockZ> {
        let zk = File::open(format!("{dir}/L{h}.zk")).ok()?; let zo = File::open(format!("{dir}/L{h}.zo")).expect("L.zo next to L.zk");
        let mut hd = [0u8; 20]; zk.read_exact_at(&mut hd, 0).unwrap(); assert!(hd[..8] == ZK_MAGIC, "not a G2048ZK1 layer");
        let nbytes = u64::from_le_bytes(hd[8..16].try_into().unwrap()) as usize; let dl = u32::from_le_bytes(hd[16..20].try_into().unwrap()) as usize;
        for f in [&zk, &zo] { unsafe { posix_fadvise(f.as_raw_fd(), 0, 0, 1); } }
        let nblk = nbytes.div_ceil(ZK_BLOCK / 8);
        let b = BlockZ { zk, zo, nbytes, nblk, dl, dd: std::sync::OnceLock::new(), mo: std::sync::OnceLock::new(), mk: std::sync::OnceLock::new() }; if !dd_lazy() { b.ddict(); } Some(b)
    }
    pub fn read(&self, i: usize) -> u8 {
        let q = i / ZK_BLOCK; if q >= self.nblk { return 0; } let r = i % ZK_BLOCK;
        let bl = (self.nbytes - q * (ZK_BLOCK / 8)).min(ZK_BLOCK / 8); if r / 8 >= bl { return 0; }
        let lv = crate::fastgpu::lev(); let mo = if lv & 2 != 0 { *self.mo.get_or_init(|| map_file(&self.zo, 8 * (self.nblk + 1))) } else { 0 };
        let (a, b) = if mo != 0 { unsafe { let p = (mo as *const u64).add(q); (u64::from_le(p.read_unaligned()), u64::from_le(p.add(1).read_unaligned())) } }
            else { let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap(); (u64::from_le_bytes(o[..8].try_into().unwrap()), u64::from_le_bytes(o[8..].try_into().unwrap())) };
        if a == b { return 0; }
        let mk = if lv & 32 != 0 { *self.mk.get_or_init(|| map_file(&self.zk, 0)) } else { 0 };
        BUF.with(|bf| { let (raw, comp) = &mut *bf.borrow_mut(); let n = (b - a) as usize; if comp.len() < n { comp.resize(n, 0); }
            let src: &[u8] = if mk != 0 { unsafe { std::slice::from_raw_parts((mk as *const u8).add(a as usize), n) } } else { self.zk.read_exact_at(&mut comp[..n], a).unwrap(); &comp[..n] };
            let m = match self.ddict() { None => crate::zs::decompress(src, &mut raw[..]), Some(d) => d.decompress(src, &mut raw[..]) };
            if raw[r / 8] >> (r % 8) & 1 == 0 { return 0; }
            let mut before = (raw[r / 8] & ((1u8 << (r % 8)) - 1)).count_ones() as usize; for j in 0..r / 8 { before += raw[j].count_ones() as usize; }
            let p = bl + before / 2; assert!(p < m); (raw[p] >> (4 * (before & 1))) & 15 })
    }
}
