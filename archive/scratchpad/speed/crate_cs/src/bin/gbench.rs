//! Random-lookup throughput of the GPU (kernels/gather.cu): the ceiling for the trainer's table accesses.
//! gbench LOG2_FLOATS THREADS ITERS K MODE [BLOCK=128] [HOT=0] [HOTSH=2] [MAXREG=0] [GROUP=1] [GSTRIDE=1]
use g2048::{args, cuda::Cuda};
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize, d: u64| a.get(i).map(|s| s.parse().unwrap()).unwrap_or(d);
    let (log, threads, iters, k, mode, block, hot, hotsh, maxreg) = (g(1, 27), g(2, 6144), g(3, 4096) as i32, g(4, 16), g(5, 0), g(6, 128) as u32, g(7, 0), g(8, 2), g(9, 0));
    let (group, gstride) = (g(10, 1), g(11, 1));
    let cu = Cuda::open()?;
    let mut opts = vec![format!("-DK={k}"), format!("-DMODE={mode}"), format!("-DHOT={hot}"), format!("-DHOTSH={hotsh}"), format!("-DGROUP={group}"), format!("-DGSTRIDE={gstride}")];
    if maxreg > 0 { opts.push(format!("-maxrregcount={maxreg}")); }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let ks = cu.compile(include_str!("../../kernels/gather.cu"), &["gather"], &o)?;
    let n = 1usize << log;
    let dw = cu.alloc(n * 4)?; cu.zero(dw, n * 4)?;
    let out = cu.alloc(threads as usize * 4)?;
    let mask = (n - 1) as u64;
    let grid = (threads as u32 + block - 1) / block;
    let mut best = 0f64;
    for rep in 0..4 {
        let t = Instant::now();
        cu.launch(&ks[0], grid, block, 0, &mut args!(dw, mask, out, iters))?; cu.sync()?;
        let s = t.elapsed().as_secs_f64();
        if rep > 0 { best = best.max(grid as f64 * block as f64 * iters as f64 * k as f64 / s); }
    }
    println!("table {:5} MiB | threads {:6} x {:3} | K {:3} | mode {} | hot {:2}/{} | group {} stride {:4} | regs {:3} | {:7.2} G lookups per second | L2 cache {} MiB",
             n * 4 >> 20, grid * block, block, k, mode, hot, hotsh, group, gstride, cu.regs(&ks[0]).0, best / 1e9, cu.l2_bytes() >> 20);
    Ok(())
}
