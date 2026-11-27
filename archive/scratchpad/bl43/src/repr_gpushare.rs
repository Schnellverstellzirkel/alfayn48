//! One copy of the network on the card for several processes (data agent, 2026-11-22), through CUDA IPC.
//!
//! A server process (`repr_gpushare servenet NET HANDLE STOP`) puts the weights of NET on the card in file order and
//! writes an IPC handle to the file HANDLE. A player with G2048_GPUW=HANDLE opens that memory instead of allocating
//! and uploading its own 5.9 GB. It compares the shared weights with its own, bit for bit, before it uses them. The
//! weights are only read on the card (__ldg), so sharing them changes no value.
//! Handle file: the 64-byte CUipcMemHandle, then u64 LE bytes, u32 LE pid of the server (76 bytes; older players read
//! only this). Since 2026-11-24 the server also writes HANDLE.verified, holding its pid as text, after it read its card
//! copy back and found it bit for bit equal to the file, before the handle itself appears.
//! With that file (and the same pid) a client compares a sample, 1 in 64 chunks of 64 KiB (scheduling agent's idea: the full compare read
//! 5.9 GB of page cache and about 10 s at every segment start). A wrong network differs in every chunk, so a sample
//! finds it; a few corrupted weights on the card are what the server's full read-back rules out. G2048_GPUWFULL=1 keeps
//! the full compare.
use crate::cuda::{Cuda, DevPtr};
use std::ffi::{c_int, c_uint};

#[repr(C)] #[derive(Clone, Copy)] pub struct IpcHandle { pub r: [u8; 64] }
type GetH = unsafe extern "C" fn(*mut IpcHandle, u64) -> c_int;
type OpenH = unsafe extern "C" fn(*mut u64, IpcHandle, c_uint) -> c_int;
type CloseH = unsafe extern "C" fn(u64) -> c_int;

fn lib() -> anyhow::Result<libloading::Library> { Ok(unsafe { libloading::Library::new("libcuda.so.1")? }) }
pub fn get_handle(p: DevPtr) -> anyhow::Result<IpcHandle> {
    let l = lib()?; let f: libloading::Symbol<GetH> = unsafe { l.get(b"cuIpcGetMemHandle\0")? };
    let mut h = IpcHandle { r: [0; 64] }; let r = unsafe { f(&mut h, p) }; anyhow::ensure!(r == 0, "cuIpcGetMemHandle: {r}"); Ok(h)
}
pub fn open_handle(h: IpcHandle) -> anyhow::Result<DevPtr> {
    let l = lib()?;
    let f: libloading::Symbol<OpenH> = unsafe { l.get(b"cuIpcOpenMemHandle_v2\0").or_else(|_| l.get(b"cuIpcOpenMemHandle\0"))? };
    let mut p = 0u64; let r = unsafe { f(&mut p, h, 1) }; anyhow::ensure!(r == 0, "cuIpcOpenMemHandle: {r}"); Ok(p)
}
pub fn close_handle(p: DevPtr) { if let Ok(l) = lib() { if let Ok(f) = unsafe { l.get::<CloseH>(b"cuIpcCloseMemHandle\0") } { unsafe { f(p); } } } }
pub fn write_handle(path: &str, h: &IpcHandle, bytes: usize) -> std::io::Result<()> { write_handle_v(path, h, bytes, false) }
/// `verified`: the server read the card copy back and it equals the file (HANDLE.verified, written first)
pub fn write_handle_v(path: &str, h: &IpcHandle, bytes: usize, verified: bool) -> std::io::Result<()> {
    let vf = format!("{path}.verified"); let _ = std::fs::remove_file(&vf);
    if verified { std::fs::write(&vf, std::process::id().to_string())?; }
    let mut v = h.r.to_vec(); v.extend_from_slice(&(bytes as u64).to_le_bytes()); v.extend_from_slice(&std::process::id().to_le_bytes());
    let tmp = format!("{path}.tmp{}", std::process::id()); std::fs::write(&tmp, v)?; std::fs::rename(&tmp, path)
}
pub fn read_handle(path: &str) -> std::io::Result<(IpcHandle, usize, u32)> { read_handle_v(path).map(|(h, b, p, _)| (h, b, p)) }
/// the handle, its byte count, the server pid, and the server's verified flag
pub fn read_handle_v(path: &str) -> std::io::Result<(IpcHandle, usize, u32, bool)> {
    let v = std::fs::read(path)?; if v.len() != 76 { return Err(std::io::Error::other(format!("{path}: not a handle file"))); }
    let mut h = IpcHandle { r: [0; 64] }; h.r.copy_from_slice(&v[..64]);
    let pid = u32::from_le_bytes(v[72..76].try_into().unwrap());
    let ver = std::fs::read_to_string(format!("{path}.verified")).map_or(false, |t| t.trim() == pid.to_string());
    Ok((h, u64::from_le_bytes(v[64..72].try_into().unwrap()) as usize, pid, ver))
}

/// G2048_GPUW=HANDLE: the shared weights on the card, checked against `host` (relabelling shift `sh`, 63 = file order;
/// the card holds file order). None when G2048_GPUW is unset. An error when the shared weights are not these.
/// the shared pointer of this process, once opened and checked: a retry of GpuNodes::start (the flight waits for card room)
/// for the same network gets it again instead of a second cuIpcOpenMemHandle of the same handle in the same context.
/// Fields: path, host pointer, host length, relabel shift, card pointer, server pid. The share holds one network: a call for
/// any other network (another host buffer, length or shift) panics instead of getting the first network's weights.
static OPENED: std::sync::Mutex<Option<(String, usize, usize, u32, DevPtr, u32)>> = std::sync::Mutex::new(None);
pub fn shared_weights(cu: &Cuda, host: &[f32], sh: u32) -> anyhow::Result<Option<DevPtr>> {
    let Some(path) = std::env::var("G2048_GPUW").ok().filter(|s| !s.is_empty() && s != "0") else { return Ok(None) };
    if let Some((q, hp, hl, hs, p, _)) = OPENED.lock().unwrap().as_ref() {
        assert!(*q == path && *hp == host.as_ptr() as usize && *hl == host.len() && *hs == sh,
            "G2048_GPUW holds one network; a second network asked for it ({} weights, shift {sh})", host.len());
        return Ok(Some(*p)); }
    let t0 = std::time::Instant::now();
    // the server may still be uploading (runs/gpuw_server.sh start returns at once): wait for its handle file, which it
    // writes by rename only after the whole upload, for up to G2048_GPUWAIT seconds (default 3600, as the flight's wait)
    let wait: u64 = std::env::var("G2048_GPUWAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(3600);
    while !std::path::Path::new(&path).exists() && t0.elapsed().as_secs() < wait { std::thread::sleep(std::time::Duration::from_millis(500)); }
    // a wrong or dead share is a setup error, not "no card room yet": panic at once instead of the flight's retry loop
    let (h, bytes, pid, verified) = read_handle_v(&path).unwrap_or_else(|e| panic!("G2048_GPUW: cannot read the handle {path}: {e}"));
    assert!(bytes == 4 * host.len(), "G2048_GPUW: the shared weights hold {bytes} bytes, the network {}", 4 * host.len());
    assert!(std::path::Path::new(&format!("/proc/{pid}")).exists(), "G2048_GPUW: the server (pid {pid}) is gone");
    let n = 1usize << 24;
    // the upload of fastgpu relabels every block, a partial last one included, so the check needs whole blocks
    assert!(sh >= 63 || host.len() % n == 0, "G2048_GPUW: relabelled weights that are not whole blocks of 2^24");
    let p = open_handle(h).unwrap_or_else(|e| panic!("G2048_GPUW: cuIpcOpenMemHandle failed: {e}")); let mut buf = vec![0f32; n]; let mut bad = 0usize;
    let full = !verified || std::env::var("G2048_GPUWFULL").map_or(false, |v| v == "1");
    // sampled check: chunks of 2^14 weights (64 KiB), 1 in 64, starting at an offset that differs between processes
    let (cl, every) = (1usize << 14, 64usize); let rot = std::process::id() as usize % every; let mut checked = 0usize;
    for (k, blk) in host.chunks(n).enumerate() {
        if full {
            cu.download(p + (4 * k * n) as u64, &mut buf[..blk.len()]).unwrap_or_else(|e| panic!("G2048_GPUW: reading the shared weights failed: {e}"));
            bad += if sh >= 63 { (0..blk.len()).filter(|&i| buf[i].to_bits() != blk[i].to_bits()).count() }
                   else { (0..n).filter(|&i| buf[i].to_bits() != blk[i ^ (i >> sh)].to_bits()).count() };
            checked += blk.len(); continue;
        }
        let mut c = (rot + k) % every * cl;
        while c < blk.len() { let l = cl.min(blk.len() - c);
            cu.download(p + (4 * (k * n + c)) as u64, &mut buf[..l]).unwrap_or_else(|e| panic!("G2048_GPUW: reading the shared weights failed: {e}"));
            bad += if sh >= 63 { (0..l).filter(|&i| buf[i].to_bits() != blk[c + i].to_bits()).count() }
                   else { (0..l).filter(|&i| { let j = c + i; buf[i].to_bits() != blk[j ^ (j >> sh)].to_bits() }).count() };
            checked += l; c += every * cl; }
    }
    if bad > 0 { close_handle(p); panic!("G2048_GPUW: {bad} shared weights differ from the network"); }
    eprintln!("G2048_GPUW: the network's weights are the shared copy of {path} (server pid {pid}), {} of {} MiB checked ({}) in {:.1} s",
        (4 * checked) >> 20, bytes >> 20, if full { "full compare" } else { "sample; the server verified its copy" }, t0.elapsed().as_secs_f64());
    *OPENED.lock().unwrap() = Some((path, host.as_ptr() as usize, host.len(), sh, p, pid));
    Ok(Some(p))
}
/// at the end of a flight (Flight::report): the server must still be alive, else the weights may have been freed under the
/// search and its values are not trusted. Panics then; does nothing without G2048_GPUW.
pub fn server_alive() { if let Some((path, _, _, _, _, pid)) = OPENED.lock().unwrap().as_ref() {
    assert!(std::path::Path::new(&format!("/proc/{pid}")).exists(), "G2048_GPUW: the server (pid {pid}) of {path} ended during the run; its values are not trusted"); } }
