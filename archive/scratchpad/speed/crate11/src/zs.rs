//! zs: zstd from the system library (libzstd.so.1), loaded at run time through libloading (no crate, nothing downloaded).
use std::sync::OnceLock;
type CFn = unsafe extern "C" fn(*mut u8, usize, *const u8, usize, i32) -> usize;
type DFn = unsafe extern "C" fn(*mut u8, usize, *const u8, usize) -> usize;
type BFn = unsafe extern "C" fn(usize) -> usize;
type EFn = unsafe extern "C" fn(usize) -> u32;
struct Z { _lib: libloading::Library, c: CFn, d: DFn, b: BFn, e: EFn }
static ZL: OnceLock<Z> = OnceLock::new();
fn z() -> &'static Z { ZL.get_or_init(|| unsafe {
    let lib = libloading::Library::new("libzstd.so.1").expect("libzstd.so.1 not found");
    let c = *lib.get::<CFn>(b"ZSTD_compress\0").unwrap(); let d = *lib.get::<DFn>(b"ZSTD_decompress\0").unwrap();
    let b = *lib.get::<BFn>(b"ZSTD_compressBound\0").unwrap(); let e = *lib.get::<EFn>(b"ZSTD_isError\0").unwrap();
    Z { _lib: lib, c, d, b, e } }) }
pub fn compress(src: &[u8], level: i32) -> Vec<u8> { let z = z(); unsafe {
    let cap = (z.b)(src.len()); let mut o = vec![0u8; cap]; let n = (z.c)(o.as_mut_ptr(), cap, src.as_ptr(), src.len(), level);
    assert!((z.e)(n) == 0, "zstd compress failed"); o.truncate(n); o } }
/// decompress one frame into dst, return the number of bytes written
pub fn decompress(src: &[u8], dst: &mut [u8]) -> usize { let z = z(); unsafe {
    let n = (z.d)(dst.as_mut_ptr(), dst.len(), src.as_ptr(), src.len()); assert!((z.e)(n) == 0, "zstd decompress failed"); n } }
