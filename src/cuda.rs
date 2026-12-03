//! Minimal CUDA driver + NVRTC loader (same approach as the evolution simulator: load at run time, compile the
//! kernel source with NVRTC for the device's exact architecture, launch through the driver API).
use anyhow::{bail, Context, Result};
use std::ffi::{c_char, c_int, c_uint, c_void, CString};
use std::path::PathBuf;

type CuResult = c_int;
pub type DevPtr = u64;

macro_rules! sym {
    ($lib:expr, $name:literal) => {
        *$lib.get(concat!($name, "\0").as_bytes()).with_context(|| format!("symbol {}", $name))?
    };
}

pub struct Cuda {
    init: unsafe extern "C" fn(c_uint) -> CuResult,
    device_get: unsafe extern "C" fn(*mut c_int, c_int) -> CuResult,
    device_attr: unsafe extern "C" fn(*mut c_int, c_int, c_int) -> CuResult,
    primary_retain: unsafe extern "C" fn(*mut *mut c_void, c_int) -> CuResult,
    ctx_set: unsafe extern "C" fn(*mut c_void) -> CuResult,
    module_load: unsafe extern "C" fn(*mut *mut c_void, *const c_void) -> CuResult,
    get_function: unsafe extern "C" fn(*mut *mut c_void, *mut c_void, *const c_char) -> CuResult,
    mem_alloc: unsafe extern "C" fn(*mut DevPtr, usize) -> CuResult,
    mem_alloc_managed: unsafe extern "C" fn(*mut DevPtr, usize, c_uint) -> CuResult,
    mem_free: unsafe extern "C" fn(DevPtr) -> CuResult,
    mem_host_alloc: unsafe extern "C" fn(*mut *mut c_void, usize, c_uint) -> CuResult,
    mem_host_get_dev_ptr: unsafe extern "C" fn(*mut DevPtr, *mut c_void, c_uint) -> CuResult,
    mem_free_host: unsafe extern "C" fn(*mut c_void) -> CuResult,
    htod: unsafe extern "C" fn(DevPtr, *const c_void, usize) -> CuResult,
    dtoh: unsafe extern "C" fn(*mut c_void, DevPtr, usize) -> CuResult,
    htod_async: unsafe extern "C" fn(DevPtr, *const c_void, usize, *mut c_void) -> CuResult,
    dtoh_async: unsafe extern "C" fn(*mut c_void, DevPtr, usize, *mut c_void) -> CuResult,
    memset: unsafe extern "C" fn(DevPtr, u8, usize) -> CuResult,
    stream_create: unsafe extern "C" fn(*mut *mut c_void, c_uint) -> CuResult,
    stream_destroy: unsafe extern "C" fn(*mut c_void) -> CuResult,
    stream_sync: unsafe extern "C" fn(*mut c_void) -> CuResult,
    launch: unsafe extern "C" fn(*mut c_void, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint, *mut c_void,
                                 *mut *mut c_void, *mut *mut c_void) -> CuResult,
    sync: unsafe extern "C" fn() -> CuResult,
    func_attr: unsafe extern "C" fn(*mut c_int, c_int, *mut c_void) -> CuResult,
    // nvrtc
    create_prog: unsafe extern "C" fn(*mut *mut c_void, *const c_char, *const c_char, c_int, *const *const c_char,
                                      *const *const c_char) -> c_int,
    compile: unsafe extern "C" fn(*mut c_void, c_int, *const *const c_char) -> c_int,
    log_size: unsafe extern "C" fn(*mut c_void, *mut usize) -> c_int,
    log: unsafe extern "C" fn(*mut c_void, *mut c_char) -> c_int,
    cubin_size: unsafe extern "C" fn(*mut c_void, *mut usize) -> c_int,
    cubin: unsafe extern "C" fn(*mut c_void, *mut c_char) -> c_int,
    pub arch: String,
    _libs: Vec<libloading::Library>,
}

fn nvrtc_path() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("G2048_NVRTC") { return Ok(p.into()); }
    let home = std::env::var("HOME")?;
    let p = PathBuf::from(home).join(".local/share/evolution-cuda/venv/lib/python3.12/site-packages/nvidia/cu13/lib/libnvrtc.so.13");
    if p.exists() { return Ok(p); }
    bail!("no libnvrtc found; set G2048_NVRTC")
}

pub struct Kernel(*mut c_void);
pub struct Stream {
    raw: *mut c_void,
    destroy: unsafe extern "C" fn(*mut c_void) -> CuResult,
    sync_fn: unsafe extern "C" fn(*mut c_void) -> CuResult,
}
impl Stream {
    pub fn sync(&self) -> Result<()> {
        unsafe { ck((self.sync_fn)(self.raw), "stream_sync") }
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { (self.destroy)(self.raw); }
            self.raw = std::ptr::null_mut();
        }
    }
}
unsafe impl Send for Stream {}
unsafe impl Sync for Stream {}
unsafe impl Send for Cuda {}
unsafe impl Sync for Cuda {}

fn ck(r: CuResult, what: &str) -> Result<()> {
    if r != 0 { bail!("CUDA error {} in {}", r, what) }
    Ok(())
}

impl Cuda {
    pub fn open() -> Result<Self> {
        unsafe {
            let drv = libloading::Library::new("libcuda.so.1")?;
            let np = nvrtc_path()?;
            // the builtins library must be loaded globally first when NVRTC sits outside the loader path
            let mut libs = Vec::new();
            for e in std::fs::read_dir(np.parent().unwrap())?.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("libnvrtc-builtins.so.") {
                    let l = libloading::os::unix::Library::open(Some(e.path()), libc_flags())?;
                    libs.push(libloading::Library::from(l));
                    break;
                }
            }
            let nv = libloading::Library::new(&np)?;
            let mut c = Cuda {
                init: sym!(drv, "cuInit"),
                device_get: sym!(drv, "cuDeviceGet"),
                device_attr: sym!(drv, "cuDeviceGetAttribute"),
                primary_retain: sym!(drv, "cuDevicePrimaryCtxRetain"),
                ctx_set: sym!(drv, "cuCtxSetCurrent"),
                module_load: sym!(drv, "cuModuleLoadData"),
                get_function: sym!(drv, "cuModuleGetFunction"),
                mem_alloc: sym!(drv, "cuMemAlloc_v2"),
                mem_alloc_managed: sym!(drv, "cuMemAllocManaged"),
                mem_free: sym!(drv, "cuMemFree_v2"),
                mem_host_alloc: sym!(drv, "cuMemHostAlloc"),
                mem_host_get_dev_ptr: sym!(drv, "cuMemHostGetDevicePointer_v2"),
                mem_free_host: sym!(drv, "cuMemFreeHost"),
                htod: sym!(drv, "cuMemcpyHtoD_v2"),
                dtoh: sym!(drv, "cuMemcpyDtoH_v2"),
                htod_async: sym!(drv, "cuMemcpyHtoDAsync_v2"),
                dtoh_async: sym!(drv, "cuMemcpyDtoHAsync_v2"),
                memset: sym!(drv, "cuMemsetD8_v2"),
                stream_create: sym!(drv, "cuStreamCreate"),
                stream_destroy: sym!(drv, "cuStreamDestroy_v2"),
                stream_sync: sym!(drv, "cuStreamSynchronize"),
                launch: sym!(drv, "cuLaunchKernel"),
                sync: sym!(drv, "cuCtxSynchronize"),
                func_attr: sym!(drv, "cuFuncGetAttribute"),
                create_prog: sym!(nv, "nvrtcCreateProgram"),
                compile: sym!(nv, "nvrtcCompileProgram"),
                log_size: sym!(nv, "nvrtcGetProgramLogSize"),
                log: sym!(nv, "nvrtcGetProgramLog"),
                cubin_size: sym!(nv, "nvrtcGetCUBINSize"),
                cubin: sym!(nv, "nvrtcGetCUBIN"),
                arch: String::new(),
                _libs: vec![],
            };
            libs.push(drv);
            libs.push(nv);
            c._libs = libs;
            ck((c.init)(0), "cuInit")?;
            let mut dev = 0;
            ck((c.device_get)(&mut dev, 0), "cuDeviceGet")?;
            let (mut ma, mut mi) = (0, 0);
            ck((c.device_attr)(&mut ma, 75, dev), "attr")?;
            ck((c.device_attr)(&mut mi, 76, dev), "attr")?;
            c.arch = format!("sm_{}{}", ma, mi);
            let mut ctx = std::ptr::null_mut();
            ck((c.primary_retain)(&mut ctx, dev), "ctx")?;
            ck((c.ctx_set)(ctx), "ctx set")?;
            Ok(c)
        }
    }

    /// Compile CUDA source with NVRTC; `defines` are extra -D options. Returns the loaded module's kernels by name.
    pub fn compile(&self, src: &str, names: &[&str], opts: &[&str]) -> Result<Vec<Kernel>> {
        unsafe {
            let s = CString::new(src)?;
            let mut prog = std::ptr::null_mut();
            if (self.create_prog)(&mut prog, s.as_ptr(), c"k.cu".as_ptr(), 0, std::ptr::null(), std::ptr::null()) != 0 {
                bail!("nvrtcCreateProgram")
            }
            let mut all: Vec<CString> = vec![CString::new(format!("--gpu-architecture={}", self.arch))?,
                                             CString::new("-std=c++17")?, CString::new("-default-device")?];
            for o in opts { all.push(CString::new(*o)?); }
            let ptrs: Vec<*const c_char> = all.iter().map(|c| c.as_ptr()).collect();
            let r = (self.compile)(prog, ptrs.len() as c_int, ptrs.as_ptr());
            let mut n = 0usize;
            (self.log_size)(prog, &mut n);
            let mut buf = vec![0u8; n.max(1)];
            (self.log)(prog, buf.as_mut_ptr() as *mut c_char);
            let log = String::from_utf8_lossy(&buf[..n.saturating_sub(1)]).to_string();
            if r != 0 { bail!("NVRTC compile failed:\n{}", log) }
            if !log.trim().is_empty() { eprintln!("nvrtc: {}", log.trim()); }
            (self.cubin_size)(prog, &mut n);
            let mut bin = vec![0u8; n];
            (self.cubin)(prog, bin.as_mut_ptr() as *mut c_char);
            let mut module = std::ptr::null_mut();
            ck((self.module_load)(&mut module, bin.as_ptr() as *const c_void), "module load")?;
            let mut out = vec![];
            for name in names {
                let mut f = std::ptr::null_mut();
                let cn = CString::new(*name)?;
                ck((self.get_function)(&mut f, module, cn.as_ptr()), name)?;
                out.push(Kernel(f));
            }
            Ok(out)
        }
    }

    /// Size of the GPU's L2 cache in bytes (device attribute 38).
    pub fn l2_bytes(&self) -> i64 {
        let (mut dev, mut v) = (0, 0);
        unsafe { (self.device_get)(&mut dev, 0); (self.device_attr)(&mut v, 38, dev); }
        v as i64
    }

    /// Registers per thread and local (spill) bytes of a kernel.
    pub fn regs(&self, k: &Kernel) -> (i32, i32) {
        let (mut r, mut l) = (0, 0);
        unsafe { (self.func_attr)(&mut r, 4, k.0); (self.func_attr)(&mut l, 3, k.0); }
        (r, l)
    }

    pub fn alloc(&self, bytes: usize) -> Result<DevPtr> {
        // CUDA_ERROR_OUT_OF_MEMORY (2): wait for room and try again, every 0.5 s for up to G2048_ALLOCWAIT seconds (default 120;
        // architecture agent 2026-11-24: a client that starts while another one still leaves the card)
        let mut p = 0; let t0 = std::time::Instant::now(); let mut said = false;
        loop { let r = unsafe { (self.mem_alloc)(&mut p, bytes.max(1)) };
            if r == 2 { let lim = std::env::var("G2048_ALLOCWAIT").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(120);
                if t0.elapsed().as_secs() < lim { if !said { eprintln!("cuda: no room on the card for {bytes} bytes; waiting up to {lim} s"); said = true; } std::thread::sleep(std::time::Duration::from_millis(500)); continue; } }
            if said && r == 0 { eprintln!("cuda: {bytes} bytes found room after {:.1} s", t0.elapsed().as_secs_f64()); }
            ck(r, "alloc")?; return Ok(p); }
    }
    pub fn try_alloc(&self, bytes: usize) -> Result<DevPtr> {
        let mut p = 0;
        let r = unsafe { (self.mem_alloc)(&mut p, bytes.max(1)) };
        ck(r, "try_alloc")?;
        Ok(p)
    }
    pub fn alloc_managed(&self, bytes: usize) -> Result<DevPtr> {
        let mut p = 0;
        unsafe { ck((self.mem_alloc_managed)(&mut p, bytes.max(1), 1), "alloc_managed")?; }
        Ok(p)
    }
    pub fn free(&self, p: DevPtr) { unsafe { (self.mem_free)(p); } }
    pub fn alloc_pinned(&self, bytes: usize) -> Result<*mut u8> {
        let mut p: *mut c_void = std::ptr::null_mut();
        unsafe { ck((self.mem_host_alloc)(&mut p, bytes.max(1), 1), "cuMemHostAlloc")?; }
        Ok(p as *mut u8)
    }
    /// Allocate zero-copy page-locked host memory mapped directly into GPU device address space (0 bytes GPU VRAM!).
    pub fn alloc_host_mapped(&self, bytes: usize) -> Result<(*mut u8, DevPtr)> {
        let mut hp: *mut c_void = std::ptr::null_mut();
        let mut dp: DevPtr = 0;
        // CU_MEMHOSTALLOC_PORTABLE (1) | CU_MEMHOSTALLOC_DEVICEMAP (2) = 3
        unsafe {
            ck((self.mem_host_alloc)(&mut hp, bytes.max(1), 3), "cuMemHostAlloc(DEVICEMAP)")?;
            if let Err(e) = ck((self.mem_host_get_dev_ptr)(&mut dp, hp, 0), "cuMemHostGetDevicePointer") {
                (self.mem_free_host)(hp);
                return Err(e);
            }
        }
        Ok((hp as *mut u8, dp))
    }
    pub fn free_pinned(&self, ptr: *mut u8) {
        if !ptr.is_null() {
            unsafe { (self.mem_free_host)(ptr as *mut c_void); }
        }
    }
    pub fn create_stream(&self) -> Result<Stream> {
        let mut raw: *mut c_void = std::ptr::null_mut();
        unsafe { ck((self.stream_create)(&mut raw, 0), "cuStreamCreate")?; }
        Ok(Stream { raw, destroy: self.stream_destroy, sync_fn: self.stream_sync })
    }
    pub fn upload<T: Copy>(&self, p: DevPtr, data: &[T]) -> Result<()> {
        unsafe { ck((self.htod)(p, data.as_ptr() as *const c_void, std::mem::size_of_val(data)), "htod") }
    }
    pub fn download<T: Copy>(&self, p: DevPtr, data: &mut [T]) -> Result<()> {
        unsafe { ck((self.dtoh)(data.as_mut_ptr() as *mut c_void, p, std::mem::size_of_val(data)), "dtoh") }
    }
    pub fn upload_async<T: Copy>(&self, p: DevPtr, data: &[T], stream: &Stream) -> Result<()> {
        unsafe {
            ck((self.htod_async)(p, data.as_ptr() as *const c_void, std::mem::size_of_val(data), stream.raw), "htod_async")
        }
    }
    pub fn download_async<T: Copy>(&self, p: DevPtr, data: &mut [T], stream: &Stream) -> Result<()> {
        unsafe {
            ck((self.dtoh_async)(data.as_mut_ptr() as *mut c_void, p, std::mem::size_of_val(data), stream.raw), "dtoh_async")
        }
    }
    pub fn zero(&self, p: DevPtr, bytes: usize) -> Result<()> {
        unsafe { ck((self.memset)(p, 0, bytes), "memset") }
    }
    /// Launch with arguments given as pointers to their values.
    pub fn launch(&self, k: &Kernel, grid: u32, block: u32, shared: u32, args: &mut [*mut c_void]) -> Result<()> {
        unsafe {
            ck((self.launch)(k.0, grid, 1, 1, block, 1, 1, shared, std::ptr::null_mut(), args.as_mut_ptr(),
                             std::ptr::null_mut()), "launch")
        }
    }
    pub fn launch_on(&self, k: &Kernel, grid: u32, block: u32, shared: u32, stream: &Stream, args: &mut [*mut c_void]) -> Result<()> {
        unsafe {
            ck((self.launch)(k.0, grid, 1, 1, block, 1, 1, shared, stream.raw, args.as_mut_ptr(),
                             std::ptr::null_mut()), "launch_on")
        }
    }
    pub fn sync(&self) -> Result<()> { unsafe { ck((self.sync)(), "sync") } }
}

fn libc_flags() -> c_int { 0x00002 | 0x00100 } // RTLD_NOW | RTLD_GLOBAL

/// Shorthand to build a kernel argument list.
#[macro_export]
macro_rules! args {
    ($($x:expr),* $(,)?) => { [$( &$x as *const _ as *mut std::ffi::c_void ),*] };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nvrtc_dag_player_and_td_compile() {
        let cu = match Cuda::open() {
            Ok(c) => c,
            Err(_) => return,
        };
        let dag_src = format!(
            "{}\n{}",
            include_str!("../kernels/gdr1_device.cuh"),
            include_str!("../kernels/dag_player.cu")
        );
        let ks = cu
            .compile(&dag_src, &["sngp_cprob_search", "sngp_eval_lin6_only"], &[])
            .expect("dag_player.cu must compile cleanly via NVRTC");
        eprintln!(
            "NVRTC dag_player.cu OK: sngp_cprob_search regs={:?}, sngp_eval_lin6_only regs={:?}",
            cu.regs(&ks[0]),
            cu.regs(&ks[1])
        );

        let td_src = include_str!("../kernels/td.cu")
            .replace("#include \"board.cuh\"", include_str!("../kernels/board.cuh"))
            .replace("#include \"gdr1_device.cuh\"", include_str!("../kernels/gdr1_device.cuh"));
        let td_opts = [
            "-DREWARD=4",
            "-DTS=6",
            "-DPATS={0,1,2,4,5,6,4,5,6,7,8,9,0,1,2,3,4,5,2,3,4,5,6,9,0,1,2,5,9,10,3,4,5,6,7,8,1,3,4,5,6,7,0,1,4,8,9,10,0,1,2,3,4,7,0,1,2,3,5,6,0,1,2,4,5,8,4,5,6,7,9,10,0,1,2,5,6,9,0,1,2,4,8,9,0,1,5,6,9,10,1,2,5,6,9,10}",
            "-DNP=20",
            "-DNP6=16",
            "-DHAS_REL8",
            "-DR8_MULT=2.0f",
            "-DSTAGES=11",
            "-DLATEONLY",
            "-DSROUND",
            "-DWINK=(300000.0f)",
            "-DVHT2_BOUNDARY",
            "-DVHT2_MINSUM=32512u",
            "-DEXPL",
            "-DEXPL_EPS=0.025f",
            "-DEXPL_MINSUM=28672u",
            "-DFULLW",
            "-DTIGHT=3",
            "-DSUMSPLIT=24576,28672,30720,31744",
            "-DTMAP=1,2,3,4,5,6,7,8,9,10",
            "-DPOOLCROSS",
            "-DPOOLBASE=1024",
        ];
        let ktd = cu
            .compile(&td_src, &["td_run"], &td_opts)
            .expect("td.cu (GDR1 + EXPL_MINSUM + FULLW) must compile cleanly via NVRTC");
        eprintln!("NVRTC td.cu (Job 14 FULLW+GDR1+EXPL_MINSUM) OK: td_run regs={:?}", cu.regs(&ktd[0]));

        let blku_src = include_str!("../kernels/blku_gpu.cu")
            .replace("#include \"board.cuh\"", include_str!("../kernels/board.cuh"));
        let kblku = cu
            .compile(&blku_src, &["uni_pass_a_u16", "uni_pass_v_u16"], &["--fmad=false"])
            .expect("blku_gpu.cu (--fmad=false) must compile cleanly via NVRTC");
        eprintln!(
            "NVRTC blku_gpu.cu OK: pass_a regs={:?}, pass_v regs={:?}",
            cu.regs(&kblku[0]),
            cu.regs(&kblku[1])
        );
    }
}
