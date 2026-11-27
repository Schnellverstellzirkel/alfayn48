// uploadbench (speed agent, 2026-11-20): time of one synchronous host-to-card and card-to-host copy by size, in the driver's
// wait modes (G2048_CUSCHED as in src/fastgpu.rs), ordinary memory; best and median of 200
use g2048::cuda::Cuda;
use std::time::Instant;
fn main() -> anyhow::Result<()> {
    let cu = Cuda::open()?;
    let m = std::env::var("G2048_CUSCHED").unwrap_or_else(|_| "block".into());
    let f: u32 = match m.as_str() { "spin" => 1, "yield" => 2, "block" => 4, _ => 0 };
    unsafe { let lib = libloading::Library::new("libcuda.so.1")?; let set: libloading::Symbol<unsafe extern "C" fn(u32) -> i32> = lib.get(b"cuCtxSetFlags")?; set(f); std::mem::forget(lib); }
    let d = cu.alloc(1 << 24)?; let mut h = vec![1u64; 1 << 21];
    // then the idle time before each copy: does a card that waited a while take longer for its first copy?
    for &idle in &[0u64, 200, 1000, 3000] { println!("idle {idle} us before each upload");
    for &n in &[1usize << 10, 1 << 14, 1 << 15, 1 << 18, 1 << 21] {
        let (mut up, mut dn) = (vec![], vec![]);
        for _ in 0..200 { cu.sync()?; if idle > 0 { std::thread::sleep(std::time::Duration::from_micros(idle)); } let t = Instant::now(); cu.upload(d, &h[..n])?; up.push(t.elapsed().as_secs_f64());
            let t = Instant::now(); cu.download(d, &mut h[..n])?; dn.push(t.elapsed().as_secs_f64()); }
        up.sort_by(|a, b| a.partial_cmp(b).unwrap()); dn.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("{m}: {:7} bytes: upload best {:.1} median {:.1} us, download best {:.1} median {:.1} us", n * 8, up[0] * 1e6, up[100] * 1e6, dn[0] * 1e6, dn[100] * 1e6); } }
    Ok(())
}
