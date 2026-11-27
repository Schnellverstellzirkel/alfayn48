//! A CUDA graph for the chance-layer chain of the flight (speed agent, 2026-11-20, G2048_GPUGRAPH=1 in src/fastgpu.rs).
//! The chain is a fixed line of memsets and kernels; only its sizes, grids and scalar arguments change from request to
//! request. The graph is built and instantiated at the first request, and every later request sets the parameters of each
//! node in the instantiated graph, then launches it once on the legacy stream (so it stays ordered with the synchronous
//! upload before it and the download after it). The kernels and their arguments are those of the launches it replaces, so
//! the card computes the same values.
//!
//! Driver entry points of the CUDA 11 ABI (CUDA_KERNEL_NODE_PARAMS v1, still exported by the driver), loaded here so that
//! src/cuda.rs stays as it is.
use anyhow::{bail, Result};
use std::ffi::c_void;

type P = *mut c_void;

#[repr(C)]
struct KernelNodeParams { func: P, gx: u32, gy: u32, gz: u32, bx: u32, by: u32, bz: u32, shared: u32, params: *mut P, extra: *mut P }
#[repr(C)]
struct MemsetNodeParams { dst: u64, pitch: usize, value: u32, element_size: u32, width: usize, height: usize }

/// one node of the line: a memset of 32-bit words to zero, or a kernel with its block size
pub enum Step { Zero, Kernel(P, u32) }

pub struct Chain {
    _lib: libloading::Library,
    ctx: P,
    graph: P,
    exec: P,
    nodes: Vec<P>,
    steps: Vec<Step>,
    add_kernel: unsafe extern "C" fn(*mut P, P, *const P, usize, *const KernelNodeParams) -> i32,
    add_memset: unsafe extern "C" fn(*mut P, P, *const P, usize, *const MemsetNodeParams, P) -> i32,
    set_kernel: unsafe extern "C" fn(P, P, *const KernelNodeParams) -> i32,
    set_memset: unsafe extern "C" fn(P, P, *const MemsetNodeParams, P) -> i32,
    instantiate: unsafe extern "C" fn(*mut P, P, u64) -> i32,
    launch: unsafe extern "C" fn(P, P) -> i32,
    // the parameters of the request being set up, applied by `run`
    pending: Vec<Option<Pend>>,
}
unsafe impl Send for Chain {}

enum Pend { Zero(u64, usize), Kernel(u32, Vec<u8>, Vec<usize>) }

/// the CUfunction inside a crate::cuda::Kernel (a struct of one pointer)
pub fn func(k: &crate::cuda::Kernel) -> P { unsafe { *(k as *const crate::cuda::Kernel as *const P) } }

impl Chain {
    pub fn new(steps: Vec<Step>) -> Result<Self> {
        unsafe {
            let lib = libloading::Library::new("libcuda.so.1")?;
            macro_rules! s { ($n:literal) => { *lib.get(concat!($n, "\0").as_bytes())? } }
            let ctx_get: unsafe extern "C" fn(*mut P) -> i32 = s!("cuCtxGetCurrent");
            let create: unsafe extern "C" fn(*mut P, u32) -> i32 = s!("cuGraphCreate");
            let mut ctx = std::ptr::null_mut(); if ctx_get(&mut ctx) != 0 || ctx.is_null() { bail!("fastgraph: no current context"); }
            let mut graph = std::ptr::null_mut(); let r = create(&mut graph, 0); if r != 0 { bail!("cuGraphCreate failed: {r}"); }
            let n = steps.len();
            Ok(Chain { add_kernel: s!("cuGraphAddKernelNode"), add_memset: s!("cuGraphAddMemsetNode"), set_kernel: s!("cuGraphExecKernelNodeSetParams"),
                       set_memset: s!("cuGraphExecMemsetNodeSetParams"), instantiate: s!("cuGraphInstantiateWithFlags"), launch: s!("cuGraphLaunch"),
                       _lib: lib, ctx, graph, exec: std::ptr::null_mut(), nodes: Vec::with_capacity(n), steps, pending: (0..n).map(|_| None).collect() })
        }
    }
    /// node i zeroes `bytes` (a multiple of 4) at `dst`
    pub fn zero(&mut self, i: usize, dst: u64, bytes: usize) {
        assert!(matches!(self.steps[i], Step::Zero) && bytes % 4 == 0 && bytes > 0, "fastgraph: node {i} is not a memset, or a bad size");
        self.pending[i] = Some(Pend::Zero(dst, bytes));
    }
    /// node i runs its kernel on `grid` blocks with these arguments (pointers to the values, as for Cuda::launch); the values
    /// are copied here
    pub fn kernel(&mut self, i: usize, grid: u32, args: &[*mut c_void], sizes: &[usize]) {
        assert!(matches!(self.steps[i], Step::Kernel(..)) && args.len() == sizes.len() && grid > 0, "fastgraph: node {i} is not a kernel, or bad arguments");
        let mut buf = Vec::new(); let mut offs = Vec::new();
        for (a, &sz) in args.iter().zip(sizes) { while buf.len() % 8 != 0 { buf.push(0); } offs.push(buf.len()); buf.extend_from_slice(unsafe { std::slice::from_raw_parts(*a as *const u8, sz) }); }
        self.pending[i] = Some(Pend::Kernel(grid, buf, offs));
    }
    /// set every node from the pending parameters (built and instantiated at the first call) and launch the graph
    pub fn run(&mut self) -> Result<()> {
        unsafe {
            let first = self.exec.is_null();
            for i in 0..self.steps.len() {
                let Some(p) = &self.pending[i] else { bail!("fastgraph: node {i} has no parameters") };
                match (p, &self.steps[i]) {
                    (Pend::Zero(dst, bytes), Step::Zero) => {
                        let m = MemsetNodeParams { dst: *dst, pitch: 0, value: 0, element_size: 4, width: bytes / 4, height: 1 };
                        if first { let mut node = std::ptr::null_mut(); let dep = self.nodes.last().copied();
                            let r = (self.add_memset)(&mut node, self.graph, dep.as_ref().map_or(std::ptr::null(), |d| d as *const P), dep.is_some() as usize, &m, self.ctx);
                            if r != 0 { bail!("cuGraphAddMemsetNode failed: {r}"); } self.nodes.push(node); }
                        else { let r = (self.set_memset)(self.exec, self.nodes[i], &m, self.ctx); if r != 0 { bail!("cuGraphExecMemsetNodeSetParams failed: {r}"); } }
                    }
                    (Pend::Kernel(grid, buf, offs), Step::Kernel(f, block)) => {
                        let mut ptrs: Vec<P> = offs.iter().map(|&o| buf.as_ptr().add(o) as P).collect();
                        let k = KernelNodeParams { func: *f, gx: *grid, gy: 1, gz: 1, bx: *block, by: 1, bz: 1, shared: 0, params: ptrs.as_mut_ptr(), extra: std::ptr::null_mut() };
                        if first { let mut node = std::ptr::null_mut(); let dep = self.nodes.last().copied();
                            let r = (self.add_kernel)(&mut node, self.graph, dep.as_ref().map_or(std::ptr::null(), |d| d as *const P), dep.is_some() as usize, &k);
                            if r != 0 { bail!("cuGraphAddKernelNode failed: {r}"); } self.nodes.push(node); }
                        else { let r = (self.set_kernel)(self.exec, self.nodes[i], &k); if r != 0 { bail!("cuGraphExecKernelNodeSetParams failed: {r}"); } }
                    }
                    _ => bail!("fastgraph: node {i} has parameters of the wrong kind"),
                }
            }
            if first { let r = (self.instantiate)(&mut self.exec, self.graph, 0); if r != 0 { bail!("cuGraphInstantiateWithFlags failed: {r}"); } }
            let r = (self.launch)(self.exec, std::ptr::null_mut()); if r != 0 { bail!("cuGraphLaunch failed: {r}"); }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // the argument packing (CPU only): each value lands at an 8-byte aligned offset with its own bytes
    #[test]
    fn packs_arguments() {
        let mut c = Chain { _lib: unsafe { libloading::Library::new("libc.so.6").unwrap() }, ctx: std::ptr::null_mut(), graph: std::ptr::null_mut(), exec: std::ptr::null_mut(),
            nodes: vec![], steps: vec![Step::Kernel(std::ptr::null_mut(), 128)], pending: vec![None],
            add_kernel: dummy5, add_memset: dummy6, set_kernel: dummy3k, set_memset: dummy4, instantiate: dummy_i, launch: dummy_l };
        let (a, b, d) = (7u64, 3i32, 0xDEADBEEFu32);
        c.kernel(0, 5, &crate::args!(a, b, d), &[8, 4, 4]);
        let Some(Pend::Kernel(g, buf, offs)) = &c.pending[0] else { panic!() };
        assert_eq!((*g, offs.clone()), (5, vec![0, 8, 16]));
        assert_eq!(u64::from_le_bytes(buf[0..8].try_into().unwrap()), 7); assert_eq!(i32::from_le_bytes(buf[8..12].try_into().unwrap()), 3);
        assert_eq!(u32::from_le_bytes(buf[16..20].try_into().unwrap()), 0xDEADBEEF);
    }
    unsafe extern "C" fn dummy5(_: *mut P, _: P, _: *const P, _: usize, _: *const KernelNodeParams) -> i32 { 1 }
    unsafe extern "C" fn dummy6(_: *mut P, _: P, _: *const P, _: usize, _: *const MemsetNodeParams, _: P) -> i32 { 1 }
    unsafe extern "C" fn dummy3k(_: P, _: P, _: *const KernelNodeParams) -> i32 { 1 }
    unsafe extern "C" fn dummy4(_: P, _: P, _: *const MemsetNodeParams, _: P) -> i32 { 1 }
    unsafe extern "C" fn dummy_i(_: *mut P, _: P, _: u64) -> i32 { 1 }
    unsafe extern "C" fn dummy_l(_: P, _: P) -> i32 { 1 }
}
