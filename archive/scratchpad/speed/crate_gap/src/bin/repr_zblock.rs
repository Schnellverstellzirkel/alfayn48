//! repr_zblock (data agent, 2026-11-21): what a masked-table layer costs in another layout, measured on real layers.
//!   repr_zblock DIR/F{f} H [H ...]
//! Today (blkl::write_sparse_z) a lookup decodes a 16 KB chunk of the bitmap and a 16 KB chunk of the nibbles: about
//! 41 us per lookup (src/bin/repr_zprobe.rs). The layout tried here: the dense 4-bit masks of every state, cut in
//! blocks of B states, each block one zstd frame, plus a u64 offset per block. A lookup then decodes B/2 bytes.
//! For each layer: the bytes of today's files, the bytes of the block layout for B = 2048, 4096, 8192 at zstd 3 and
//! 19, the time to decode one block, and a check that every mask of the layer is the same in both layouts.
use g2048::blkl::ZCH;
use g2048::repr_zdict;
fn rd(p: &str) -> Vec<u8> { std::fs::read(p).unwrap() }
fn frames(z: &[u8], off: &[u64]) -> Vec<u8> { let mut o = Vec::new(); let mut raw = vec![0u8; ZCH];
    for c in 0..off.len() - 1 { let n = g2048::zs::decompress(&z[off[c] as usize..off[c + 1] as usize], &mut raw); o.extend_from_slice(&raw[..n]); } o }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let dir = &a[1];
    for h in a[2..].iter().map(|x| x.parse::<usize>().unwrap()) {
        let p = |e: &str| format!("{dir}/L{h}.{e}");
        let zi: Vec<u64> = rd(&p("zi")).chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (nb, nn) = (zi[0] as usize, zi[1] as usize); let (ob, on) = (&zi[2..3 + nb], &zi[3 + nb..]);
        let (zb, zn, cnt) = (rd(&p("zb")), rd(&p("zn")), rd(&p("cnt")));
        let today = zb.len() + zn.len() + cnt.len() + 8 * zi.len();
        let bits = frames(&zb, ob); let nib = frames(&zn, on); let ns = 8 * bits.len();
        // dense masks
        let mut dense = vec![0u8; (ns + 1) / 2]; let mut k = 0usize; let mut nz = 0usize;
        for i in 0..ns { if bits[i / 8] >> (i % 8) & 1 != 0 { let m = (nib[k / 2] >> (4 * (k & 1))) & 15; k += 1; nz += 1; dense[i / 2] |= m << (4 * (i & 1)); } }
        println!("layer {h}: {ns} states (bitmap length), {nz} with a mask ({:.1}%), today {today} bytes ({:.3} bits per state; zb {} zn {} cnt {})",
            100.0 * nz as f64 / ns as f64, 8.0 * today as f64 / ns as f64, zb.len(), zn.len(), cnt.len());
        // the sparse block: the 512 bytes of bitmap of a block of 4,096 states and then the masks of its states with
        // advice (two per byte), one zstd frame per block
        let mut sb: Vec<Vec<u8>> = Vec::new(); let mut k2 = 0usize;
        for blk in bits.chunks(512) { let c = blk.iter().map(|x| x.count_ones() as usize).sum::<usize>(); let mut v = blk.to_vec();
            let mut nb = vec![0u8; (c + 1) / 2]; for q in 0..c { let m = (nib[(k2 + q) / 2] >> (4 * ((k2 + q) & 1))) & 15; nb[q / 2] |= m << (4 * (q & 1)); } k2 += c; v.extend_from_slice(&nb); sb.push(v); }
        for &lv in &[3i32] { let t0 = std::time::Instant::now(); let blocks: Vec<Vec<u8>> = sb.iter().map(|c| g2048::zs::compress(c, lv)).collect(); let tc = t0.elapsed().as_secs_f64();
            let bytes: usize = blocks.iter().map(|b| b.len()).sum::<usize>() + 8 * (blocks.len() + 1);
            let mut raw = vec![0u8; 4096]; let step = (blocks.len() / 20000).max(1); let t1 = std::time::Instant::now(); let mut nd = 0usize;
            for (q, b) in blocks.iter().enumerate().step_by(step) { let n = g2048::zs::decompress(b, &mut raw); assert!(raw[..n] == sb[q][..]); nd += 1; }
            println!("  sparse blocks of 4096 states, zstd {lv}: {bytes} bytes ({:.2} times today), {:.2} us to decode and compare one block, written at {:.0} MB/s of input",
                bytes as f64 / today as f64, 1e6 * t1.elapsed().as_secs_f64() / nd as f64, sb.iter().map(|x| x.len()).sum::<usize>() as f64 / 1e6 / tc); }
        // the same blocks (sparse and dense) with a dictionary trained on 1 in 50 of them
        let dense_blocks: Vec<&[u8]> = dense.chunks(2048).collect();
        for (name, bl) in [("sparse", sb.iter().map(|v| &v[..]).collect::<Vec<&[u8]>>()), ("dense", dense_blocks)] { for &dcap in &[16384usize, 65536] { for &lv in &[3i32, 9] {
            let samp: Vec<&[u8]> = bl.iter().step_by(50).copied().collect(); let t0 = std::time::Instant::now(); let dict = repr_zdict::train(&samp, dcap); let tt = t0.elapsed().as_secs_f64();
            let mut cc = repr_zdict::Comp::new(&dict, lv); let t1 = std::time::Instant::now(); let blocks: Vec<Vec<u8>> = bl.iter().map(|c| cc.compress(c)).collect(); let tc = t1.elapsed().as_secs_f64();
            let bytes: usize = blocks.iter().map(|b| b.len()).sum::<usize>() + 8 * (blocks.len() + 1) + dict.len();
            let mut dd = repr_zdict::Dec::new(&dict); let mut raw = vec![0u8; 4096]; let step = (blocks.len() / 20000).max(1); let t2 = std::time::Instant::now(); let mut nd = 0usize;
            for (q, b) in blocks.iter().enumerate().step_by(step) { let n = dd.decompress(b, &mut raw); assert!(raw[..n] == bl[q][..]); nd += 1; }
            println!("  {name} blocks of 4096 states, dictionary {} bytes (trained in {:.1} s), zstd {lv}: {bytes} bytes ({:.2} times today), {:.2} us per block, written at {:.0} MB/s",
                dict.len(), tt, bytes as f64 / today as f64, 1e6 * t2.elapsed().as_secs_f64() / nd as f64, bl.iter().map(|x| x.len()).sum::<usize>() as f64 / 1e6 / tc); } } }
        if std::env::var("ZB_DENSE").is_err() { continue; }
        for &bs in &[2048usize, 4096, 8192] { for &lv in &[3i32, 19] {
            let blocks: Vec<Vec<u8>> = dense.chunks(bs / 2).map(|c| g2048::zs::compress(c, lv)).collect();
            let bytes: usize = blocks.iter().map(|b| b.len()).sum::<usize>() + 8 * (blocks.len() + 1);
            // check and time: decode every block (or a sample of 20,000), compare with the dense masks
            let mut raw = vec![0u8; bs / 2]; let step = (blocks.len() / 20000).max(1); let t0 = std::time::Instant::now(); let mut nd = 0usize;
            for (q, b) in blocks.iter().enumerate().step_by(step) { let n = g2048::zs::decompress(b, &mut raw); assert!(raw[..n] == dense[q * bs / 2..q * bs / 2 + n]); nd += 1; }
            let us = 1e6 * t0.elapsed().as_secs_f64() / nd as f64;
            println!("  blocks of {bs} states, zstd {lv}: {bytes} bytes ({:.2} times today), {:.2} us to decode and compare one block", bytes as f64 / today as f64, us); } }
    }
}
