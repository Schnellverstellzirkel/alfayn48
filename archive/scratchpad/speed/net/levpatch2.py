import sys
p = sys.argv[1] + '/src/repr_zread.rs'
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:100]
    s = s.replace(old, new)
rep('extern "C" { fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32; }',
'''extern "C" { fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32;
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8; fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32; }
/// G2048_LEV bits 2 and 32 (architecture agent, 2026-11-24): a read-only mapping of a whole file, made on the first lookup, with
/// MADV_RANDOM (as POSIX_FADV_RANDOM for pread); 0 when the mapping fails (the lookup then uses pread, as before)
fn map_file(f: &File, need: usize) -> usize { let len = f.metadata().map(|m| m.len() as usize).unwrap_or(0); if len == 0 || len < need { return 0; }
    let p = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0) }; if p as isize == -1 || p.is_null() { return 0; }
    unsafe { madvise(p, len, 1); } p as usize }''')
rep('pub struct BlockZ { zk: File, zo: File, nbytes: usize, nblk: usize, dl: usize, dd: std::sync::OnceLock<Option<crate::repr_zdict::DDict>> }',
    'pub struct BlockZ { zk: File, zo: File, nbytes: usize, nblk: usize, dl: usize, dd: std::sync::OnceLock<Option<crate::repr_zdict::DDict>>, mo: std::sync::OnceLock<usize>, mk: std::sync::OnceLock<usize> }')
rep('let b = BlockZ { zk, zo, nbytes, nblk, dl, dd: std::sync::OnceLock::new() };', 'let b = BlockZ { zk, zo, nbytes, nblk, dl, dd: std::sync::OnceLock::new(), mo: std::sync::OnceLock::new(), mk: std::sync::OnceLock::new() };')
rep('''        let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap();
        let (a, b) = (u64::from_le_bytes(o[..8].try_into().unwrap()), u64::from_le_bytes(o[8..].try_into().unwrap())); if a == b { return 0; }''',
'''        let lv = crate::fastgpu::lev(); let mo = if lv & 2 != 0 { *self.mo.get_or_init(|| map_file(&self.zo, 8 * (self.nblk + 1))) } else { 0 };
        let (a, b) = if mo != 0 { unsafe { let p = (mo as *const u64).add(q); (u64::from_le(p.read_unaligned()), u64::from_le(p.add(1).read_unaligned())) } }
            else { let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap(); (u64::from_le_bytes(o[..8].try_into().unwrap()), u64::from_le_bytes(o[8..].try_into().unwrap())) };
        if a == b { return 0; }
        let mk = if lv & 32 != 0 { *self.mk.get_or_init(|| map_file(&self.zk, 0)) } else { 0 };''')
rep('''            self.zk.read_exact_at(&mut comp[..n], a).unwrap();
            let m = match self.ddict() { None => crate::zs::decompress(&comp[..n], &mut raw[..]), Some(d) => d.decompress(&comp[..n], &mut raw[..]) };''',
'''            let src: &[u8] = if mk != 0 { unsafe { std::slice::from_raw_parts((mk as *const u8).add(a as usize), n) } } else { self.zk.read_exact_at(&mut comp[..n], a).unwrap(); &comp[..n] };
            let m = match self.ddict() { None => crate::zs::decompress(src, &mut raw[..]), Some(d) => d.decompress(src, &mut raw[..]) };''')
open(p, 'w').write(s); print('zread ok')
