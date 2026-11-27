//! repr_zdict (data agent, 2026-11-21): zstd with a trained dictionary, from the system libzstd.so.1 (as src/zs.rs).
//! Small frames (one block of 4,096 states) lose the context of their neighbours; a dictionary trained on the blocks
//! of a layer gives it back. Functions: train, compress with a dictionary, decompress with a prepared dictionary.
use std::ffi::c_void;
use std::sync::OnceLock;
type Train = unsafe extern "C" fn(*mut u8, usize, *const u8, *const usize, u32) -> usize;
type CCtxNew = unsafe extern "C" fn() -> *mut c_void;
type CDict = unsafe extern "C" fn(*mut c_void, *mut u8, usize, *const u8, usize, *const u8, usize, i32) -> usize;
type DDictNew = unsafe extern "C" fn(*const u8, usize) -> *mut c_void;
type DCtxNew = unsafe extern "C" fn() -> *mut c_void;
type DUse = unsafe extern "C" fn(*mut c_void, *mut u8, usize, *const u8, usize, *const c_void) -> usize;
type IsErr = unsafe extern "C" fn(usize) -> u32;
type Bound = unsafe extern "C" fn(usize) -> usize;
struct L { _lib: libloading::Library, train: Train, cnew: CCtxNew, cdict: CDict, ddnew: DDictNew, dnew: DCtxNew, duse: DUse, err: IsErr, bound: Bound }
unsafe impl Send for L {}
unsafe impl Sync for L {}
static LZ: OnceLock<L> = OnceLock::new();
fn l() -> &'static L { LZ.get_or_init(|| unsafe {
    let lib = libloading::Library::new("libzstd.so.1").expect("libzstd.so.1");
    let train = *lib.get::<Train>(b"ZDICT_trainFromBuffer\0").unwrap(); let cnew = *lib.get::<CCtxNew>(b"ZSTD_createCCtx\0").unwrap();
    let cdict = *lib.get::<CDict>(b"ZSTD_compress_usingDict\0").unwrap(); let ddnew = *lib.get::<DDictNew>(b"ZSTD_createDDict\0").unwrap();
    let dnew = *lib.get::<DCtxNew>(b"ZSTD_createDCtx\0").unwrap(); let duse = *lib.get::<DUse>(b"ZSTD_decompress_usingDDict\0").unwrap();
    let err = *lib.get::<IsErr>(b"ZSTD_isError\0").unwrap(); let bound = *lib.get::<Bound>(b"ZSTD_compressBound\0").unwrap();
    L { _lib: lib, train, cnew, cdict, ddnew, dnew, duse, err, bound } }) }

/// a dictionary of at most cap bytes trained on the samples
pub fn train(samples: &[&[u8]], cap: usize) -> Vec<u8> { try_train(samples, cap).expect("ZDICT_trainFromBuffer failed") }
/// None when the samples are too few or too small for a dictionary
pub fn try_train(samples: &[&[u8]], cap: usize) -> Option<Vec<u8>> { let z = l(); let mut flat = Vec::new(); let mut sz = Vec::new();
    for s in samples { flat.extend_from_slice(s); sz.push(s.len()); } let mut d = vec![0u8; cap];
    let n = unsafe { (z.train)(d.as_mut_ptr(), cap, flat.as_ptr(), sz.as_ptr(), sz.len() as u32) }; if unsafe { (z.err)(n) } != 0 { return None; } d.truncate(n); Some(d) }
pub struct Comp { cctx: *mut c_void, dict: Vec<u8>, level: i32 }
impl Comp { pub fn new(dict: &[u8], level: i32) -> Comp { Comp { cctx: unsafe { (l().cnew)() }, dict: dict.to_vec(), level } }
    pub fn compress(&mut self, src: &[u8]) -> Vec<u8> { let z = l(); unsafe { let cap = (z.bound)(src.len()); let mut o = vec![0u8; cap];
        let n = (z.cdict)(self.cctx, o.as_mut_ptr(), cap, src.as_ptr(), src.len(), self.dict.as_ptr(), self.dict.len(), self.level); assert!((z.err)(n) == 0, "compress"); o.truncate(n); o } } }
pub struct Dec { dctx: *mut c_void, ddict: *mut c_void }
unsafe impl Send for Dec {}
impl Dec { pub fn new(dict: &[u8]) -> Dec { let z = l(); unsafe { Dec { dctx: (z.dnew)(), ddict: (z.ddnew)(dict.as_ptr(), dict.len()) } } }
    pub fn decompress(&mut self, src: &[u8], dst: &mut [u8]) -> usize { let z = l(); unsafe { let n = (z.duse)(self.dctx, dst.as_mut_ptr(), dst.len(), src.as_ptr(), src.len(), self.ddict); assert!((z.err)(n) == 0, "decompress"); n } } }

/// a prepared dictionary shared by all threads; each thread decodes with its own context
pub struct DDict(*mut c_void);
unsafe impl Send for DDict {}
unsafe impl Sync for DDict {}
thread_local! { static DCTX: *mut c_void = unsafe { (l().dnew)() }; }
impl DDict { pub fn new(dict: &[u8]) -> DDict { DDict(unsafe { (l().ddnew)(dict.as_ptr(), dict.len()) }) }
    pub fn decompress(&self, src: &[u8], dst: &mut [u8]) -> usize { let z = l(); DCTX.with(|&c| unsafe { let n = (z.duse)(c, dst.as_mut_ptr(), dst.len(), src.as_ptr(), src.len(), self.0); assert!((z.err)(n) == 0, "decompress"); n }) } }
