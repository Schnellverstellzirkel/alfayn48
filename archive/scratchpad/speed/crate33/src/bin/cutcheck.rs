//! cutcheck VECTORS [WEIGHTS TRACE] (architecture agent, 2026-11-23, THEORY 9.86): checks src/repr_cut.rs against the Lean agent's
//! vectors (pred/cut_vectors.txt: board hex, off, cut, cut_occupied) on the CPU, then the card's cut_flags (CUT_CU) on the same boards
//! (skipped with CUTCHECK_CPU=1). With WEIGHTS and TRACE (luck --trace --tracex): per tile-sum band, over the afterstates with a 16384
//! and no 32768, the share flagged CUT and OFF and the mean f94 value (the points scale of a stage: an afterstate's value is the
//! expected score left, which a death forfeits; it converts a penalty in win probability into points).
use g2048::{cuda::Cuda, net::{Net, W}, repr_cut::cut_off};
fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let txt = std::fs::read_to_string(&a[1])?; let mut bs = Vec::new(); let mut want = Vec::new();
    for l in txt.lines() { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() < 4 { continue; }
        bs.push(u64::from_str_radix(p[0], 16)?); want.push((p[1] == "1") as u32 | ((p[2] == "1") as u32) << 1 | ((p[3] == "1") as u32) << 2); }
    let enc = |f: (bool, bool, bool)| f.0 as u32 | (f.1 as u32) << 1 | (f.2 as u32) << 2;
    let bad = bs.iter().zip(&want).filter(|(&b, &w)| enc(cut_off(b)) != w).count();
    println!("CPU port: {} boards, {} mismatches (off {}, cut {}, occupied {} in the vectors)", bs.len(), bad,
        want.iter().filter(|&&w| w & 1 != 0).count(), want.iter().filter(|&&w| w & 2 != 0).count(), want.iter().filter(|&&w| w & 4 != 0).count());
    if std::env::var("CUTCHECK_CPU").is_err() {
        let cu = Cuda::open()?; let td = include_str!("../../kernels/td.cu"); let cut_at = td.find("#ifndef STAGES").unwrap();
        let src = td[..cut_at].replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh")) + g2048::repr_cut::CUT_CU;
        let k = &cu.compile(&src, &["cut_test"], &["-fmad=false"])?[0]; let n = bs.len();
        let (db, dout) = (cu.alloc(n * 8)?, cu.alloc(n * 4)?); cu.upload(db, &bs)?; let ni = n as i32;
        let mut args: [*mut std::ffi::c_void; 3] = [&db as *const _ as *mut _, &dout as *const _ as *mut _, &ni as *const _ as *mut _];
        cu.launch(k, ((n + 127) / 128) as u32, 128, 0, &mut args)?; cu.sync()?; let mut out = vec![0u32; n]; cu.download(dout, &mut out)?;
        let badg = out.iter().zip(&want).filter(|(o, w)| o != w).count();
        println!("card cut_flags: {} boards, {} mismatches", n, badg); }
    if a.len() >= 4 {
        let net = Net::from_weights(W::load(&a[2]), "8x6");
        let w: Vec<u64> = std::fs::read(&a[3])?.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let bands = [24576u64, 28672, 30720, 31744, 32768]; let mut acc = vec![[0f64; 4]; 4];
        let mut k = 0; let mut games = 0; while k < w.len() { if w[k] == 0 { games += 1; k += 1; continue; }
            if k + 1 < w.len() && w[k + 1] != 0 { let x = w[k + 1]; let has = |e: u64| (0..16).any(|i| (x >> (4 * i)) & 15 == e);
                if has(14) && !has(15) { let s = g2048::net::tile_sum(x);
                    if let Some(bi) = (0..4).find(|&i| s >= bands[i] && s < bands[i + 1]) { let (off, cut, _) = cut_off(x);
                        let e = &mut acc[bi]; e[0] += 1.0; e[1] += cut as u32 as f64; e[2] += off as u32 as f64; e[3] += net.v(x) as f64; } } }
            k += 2; }
        println!("trace {} ({} games): afterstates with a 16384 and no 32768, every move", a[3], games);
        for i in 0..4 { let e = acc[i]; println!("  {}..{}: {:.0} afterstates, CUT {:.2}%, OFF {:.2}%, mean f94 {:.0}", bands[i], bands[i + 1] - 1, e[0], 100.0 * e[1] / e[0].max(1.0), 100.0 * e[2] / e[0].max(1.0), e[3] / e[0].max(1.0)); } }
    Ok(()) }
