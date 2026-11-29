//! xfer_shift: Zero-Cold-Start Top-Chain-Shift Stage-1 Transfer for 8x6 N-tuple networks!
//! Reads a trained 1-stage 8x6 FP32 weight file (536.87 MB) and emits a 2-stage 8x6 FP32 file (1073.74 MB)
//! where Stage 0 is identical to input and Stage 1 initializes every tuple containing 16k (e=14)
//! from its Contiguous Top-Chain Shifted equivalent in Stage 0 (scaled by `scale`, default 1.15).
//! Usage: xfer_shift IN_1STAGE.bin OUT_2STAGE.bin [SCALE=1.15]
use rayon::prelude::*;
use std::io::Write;
use std::time::Instant;

#[inline(always)]
fn shift_tuple_idx(idx: usize) -> (usize, bool) {
    let mut mx = 0u32;
    let mut present = 0u32;
    for j in 0..6 {
        let e = ((idx >> (4 * j)) & 15) as u32;
        if e > mx { mx = e; }
        present |= 1u32 << e;
    }
    if mx != 14 {
        return (idx, false);
    }
    let mut k = 13u32;
    while k > 1 && ((present >> k) & 1) != 0 {
        k -= 1;
    }
    let mut out = 0usize;
    for j in 0..6 {
        let mut e = ((idx >> (4 * j)) & 15) as u32;
        if e > k { e -= 1; }
        out |= (e as usize) << (4 * j);
    }
    (out, true)
}

#[inline(always)]
fn is_unvisited_oi(v: f32) -> bool {
    v == 4600.0 || v == 5300.0 || v == 2000.0 || v == 1200.0 || v == 800.0 || v == 5000.0
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        eprintln!("Usage: xfer_shift IN_1STAGE.bin OUT_2STAGE.bin [SCALE=1.0]");
        std::process::exit(1);
    }
    let in_path = &a[1];
    let out_path = &a[2];
    let scale: f32 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(1.0);

    let t0 = Instant::now();
    let raw = std::fs::read(in_path)?;
    let t6 = 1usize << 24;
    let expected = 8 * t6;
    assert_eq!(raw.len(), expected * 4, "Input must be 1-stage 8x6 FP32 ({} bytes)", expected * 4);
    let w0: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, expected) };

    let mut w1: Vec<f32> = vec![0.0f32; expected];
    let zeroed: usize = w1.par_chunks_mut(t6).enumerate().map(|(p, dst)| {
        let src = &w0[p * t6..(p + 1) * t6];
        let mut z = 0usize;
        for idx in 0..t6 {
            let (sidx, _) = shift_tuple_idx(idx);
            let v = src[sidx];
            if is_unvisited_oi(v) {
                dst[idx] = 0.0;
                z += 1;
            } else {
                dst[idx] = v * scale;
            }
        }
        z
    }).sum();

    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    fh.write_all(&raw)?;
    let w1_bytes = unsafe { std::slice::from_raw_parts(w1.as_ptr() as *const u8, expected * 4) };
    fh.write_all(w1_bytes)?;
    fh.flush()?;
    println!(
        "Wrote 2-stage DE-BOMBED network {out_path} ({:.2} MB FP16, scale={scale}, zeroed {:.1}% unvisited OI) in {:.2}s",
        (expected * 4) as f64 / 1e6,
        100.0 * zeroed as f64 / expected as f64,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
