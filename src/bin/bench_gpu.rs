//! Random-play throughput on the GPU, one game per thread. Variants: ALU slide vs table lookup, block size.
use g2048::{args, board::*, cuda::Cuda};
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let cu = Cuda::open()?;
    let inc = include_str!("../../kernels/board.cuh");
    let src = include_str!("../../kernels/play.cu").replace("#include \"board.cuh\"", inc);
    let t = Tables::new();
    // plain left/right result rows (not xor deltas) for the table variant
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let dtl = cu.alloc(131072)?; cu.upload(dtl, &tl)?;
    let dtr = cu.alloc(131072)?; cu.upload(dtr, &tr)?;
    println!("arch {}", cu.arch);
    for (label, opts) in [("alu", vec![]), ("table", vec!["-DUSE_TABLE"])] {
        let k = &cu.compile(&src, &["random_play"], &opts)?[0];
        let (regs, spill) = cu.regs(k);
        for &n in &[65536usize, 262144, 1048576] {
            for &block in &[128u32, 256] {
                let mut rng = Rng(42);
                let boards: Vec<u64> = (0..n).map(|_| new_game(&mut rng)).collect();
                let rngs: Vec<u64> = (0..n).map(|i| i as u64 * 0x9E37_79B9 + 1).collect();
                let db = cu.alloc(n * 8)?; cu.upload(db, &boards)?;
                let dr = cu.alloc(n * 8)?; cu.upload(dr, &rngs)?;
                let dm = cu.alloc(8)?;
                let steps = 200i32; let ni = n as i32;
                let grid = ((n as u32) + block - 1) / block;
                // warm up
                cu.zero(dm, 8)?;
                cu.launch(k, grid, block, 0, &mut args!(db, dr, dm, steps, dtl, dtr, ni))?; cu.sync()?;
                cu.zero(dm, 8)?;
                let t0 = Instant::now();
                for _ in 0..5 { cu.launch(k, grid, block, 0, &mut args!(db, dr, dm, steps, dtl, dtr, ni))?; }
                cu.sync()?;
                let dt = t0.elapsed().as_secs_f64();
                let mut m = [0u64]; cu.download(dm, &mut m)?;
                println!("{label:5} regs {regs} spill {spill}  games {n:>8} block {block}: {:.0} M moves/s", m[0] as f64 / dt / 1e6);
                cu.free(db); cu.free(dr); cu.free(dm);
            }
        }
    }
    Ok(())
}
