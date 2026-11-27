//! repr_zconv (data agent, 2026-11-21): copy of a masked table (blku --maskout DIR) in the block form of
//! src/repr_zread.rs (L{h}.zk, L{h}.zo in place of L{h}.zb, .zn, .cnt, .zi). The source is only read.
//!   repr_zconv SRC DST [LEVEL] [MAXBYTES]   (zstd level, default 3; dictionary of 16 KB trained on 1 block in 50)
//! With MAXBYTES (a disk budget): the layers are taken from the smallest up while 1.35 times their old bytes fit in it;
//! every other layer is linked to its old files (L{h}.zb .zn .cnt .zi), which ZLayer::open reads in the old form. Real
//! games reach each layer about once (repr_zhot), so the small layers give the most lookups per byte.
//! Checks: every frame decodes to the block it was made of, and on 20,000 states per layer (half of them states
//! with a mask) BlockZ::read equals blkl::ZLayer::read. Prints the bytes of both forms.
use g2048::{repr_zdict, repr_zread};
use g2048::blkl::{ZLayer, ZCH};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
fn frames(z: &[u8], off: &[u64]) -> Vec<u8> { let mut o = Vec::new(); let mut raw = vec![0u8; ZCH];
    for c in 0..off.len() - 1 { let n = g2048::zs::decompress(&z[off[c] as usize..off[c + 1] as usize], &mut raw); o.extend_from_slice(&raw[..n]); } o }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (src, dst) = (&a[1], &a[2]); let lv: i32 = a.get(3).map_or(3, |x| x.parse().unwrap());
    std::fs::create_dir_all(dst).unwrap();
    for f in ["meta.txt", "arr.bin", "reg.bin"] { if std::path::Path::new(&format!("{src}/{f}")).exists() { std::fs::copy(format!("{src}/{f}"), format!("{dst}/{f}")).unwrap(); } }
    let mut layers: Vec<(String, usize)> = Vec::new();
    for e in std::fs::read_dir(src).unwrap() { let e = e.unwrap(); let n = e.file_name().into_string().unwrap(); if !n.starts_with('F') || !e.path().is_dir() { continue; }
        for l in std::fs::read_dir(e.path()).unwrap() { let l = l.unwrap().file_name().into_string().unwrap(); if let Some(h) = l.strip_prefix('L').and_then(|x| x.strip_suffix(".zb")) { layers.push((n.clone(), h.parse().unwrap())); } } }
    layers.sort(); let t0 = std::time::Instant::now();
    let oldsz = |fd: &str, h: usize| -> u64 { ["zb", "zn", "cnt", "zi"].iter().map(|e| std::fs::metadata(format!("{src}/{fd}/L{h}.{e}")).map_or(0, |m| m.len())).sum() };
    if let Some(mb) = a.get(4).map(|x| x.parse::<u64>().unwrap()) {
        let mut by: Vec<(u64, String, usize)> = layers.iter().map(|(f, h)| (oldsz(f, *h), f.clone(), *h)).collect(); by.sort();
        let (mut used, mut keep, mut link) = (0u64, Vec::new(), 0usize);
        for (sz, f, h) in by { if used + sz * 135 / 100 <= mb { used += sz * 135 / 100; keep.push((f, h)); }
            else { let dd = format!("{dst}/{f}"); std::fs::create_dir_all(&dd).unwrap();
                for e in ["zb", "zn", "cnt", "zi"] { let (s0, d0) = (format!("{src}/{f}/L{h}.{e}"), format!("{dd}/L{h}.{e}")); if std::path::Path::new(&s0).exists() && !std::path::Path::new(&d0).exists() { std::os::unix::fs::symlink(std::fs::canonicalize(&s0).unwrap(), &d0).unwrap(); } }
                link += 1; } }
        println!("repr_zconv: budget {mb} bytes: {} layers converted (about {used} bytes), {link} linked to the old form", keep.len());
        keep.sort(); layers = keep;
    }
    let (old_b, new_b, nstates, nset, checked, nodict) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    layers.par_iter().for_each(|(fd, h)| {
        let (sd, dd) = (format!("{src}/{fd}"), format!("{dst}/{fd}")); std::fs::create_dir_all(&dd).unwrap();
        let Some(zr) = ZLayer::open(&sd, *h) else { return };   // a layer without all four files reads as none in both forms
        let p = |e: &str| format!("{sd}/L{h}.{e}"); let rd = |e: &str| std::fs::read(p(e)).unwrap();
        let zi: Vec<u64> = rd("zi").chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (nb, _nn) = (zi[0] as usize, zi[1] as usize); let (ob, on) = (&zi[2..3 + nb], &zi[3 + nb..]);
        let (zb, zn) = (rd("zb"), rd("zn")); let cntl = std::fs::metadata(p("cnt")).unwrap().len();
        old_b.fetch_add((zb.len() + zn.len()) as u64 + cntl + 8 * zi.len() as u64, Relaxed);
        let bits = frames(&zb, ob); let nib = frames(&zn, on);
        // the blocks: bitmap of 4,096 states and the masks of its set states
        let bpb = repr_zread::ZK_BLOCK / 8; let mut blocks: Vec<Vec<u8>> = Vec::with_capacity(bits.len().div_ceil(bpb)); let mut k = 0usize;
        for blk in bits.chunks(bpb) { let c: usize = blk.iter().map(|x| x.count_ones() as usize).sum(); if c == 0 { blocks.push(Vec::new()); continue; }
            let mut v = blk.to_vec(); let mut nbv = vec![0u8; c.div_ceil(2)];
            for q in 0..c { let m = (nib[(k + q) / 2] >> (4 * ((k + q) & 1))) & 15; nbv[q / 2] |= m << (4 * (q & 1)); } k += c; v.extend_from_slice(&nbv); blocks.push(v); }
        let samp: Vec<&[u8]> = blocks.iter().filter(|b| !b.is_empty()).step_by(50).map(|b| &b[..]).collect();
        let dict = if samp.len() >= 20 { repr_zdict::try_train(&samp, 16384).unwrap_or_default() } else { Vec::new() }; if dict.is_empty() { nodict.fetch_add(1, Relaxed); }
        let mut cc = repr_zdict::Comp::new(&dict, lv); let dctx = if dict.is_empty() { None } else { Some(repr_zdict::DDict::new(&dict)) };
        let mut zk: Vec<u8> = Vec::new(); zk.extend_from_slice(&repr_zread::ZK_MAGIC); zk.extend_from_slice(&(bits.len() as u64).to_le_bytes()); zk.extend_from_slice(&(dict.len() as u32).to_le_bytes()); zk.extend_from_slice(&dict);
        let mut zo: Vec<u8> = Vec::with_capacity(8 * (blocks.len() + 1)); let mut raw = vec![0u8; ZCH];
        for b in &blocks { zo.extend_from_slice(&(zk.len() as u64).to_le_bytes()); if b.is_empty() { continue; }
            let f = if dict.is_empty() { g2048::zs::compress(b, lv) } else { cc.compress(b) };
            let n = match &dctx { None => g2048::zs::decompress(&f, &mut raw), Some(d) => d.decompress(&f, &mut raw) }; assert!(raw[..n] == b[..], "{fd} L{h}: a frame does not decode to its block");
            zk.extend_from_slice(&f); }
        zo.extend_from_slice(&(zk.len() as u64).to_le_bytes());
        std::fs::write(format!("{dd}/L{h}.zk.tmp"), &zk).unwrap(); std::fs::write(format!("{dd}/L{h}.zo"), &zo).unwrap(); std::fs::rename(format!("{dd}/L{h}.zk.tmp"), format!("{dd}/L{h}.zk")).unwrap();
        new_b.fetch_add((zk.len() + zo.len()) as u64, Relaxed); nstates.fetch_add(8 * bits.len() as u64, Relaxed); nset.fetch_add(k as u64, Relaxed);
        // the two readers on 20,000 states: 10,000 uniform, 10,000 among the states with a mask
        let bz = repr_zread::BlockZ::open(&dd, *h).unwrap(); let mut s = 0x9E3779B97F4A7C15u64 ^ (*h as u64) ^ ((fd.len() as u64) << 40); let mut rnd = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        let ns = 8 * bits.len(); let set: Vec<usize> = if k > 0 { (0..10000).filter_map(|_| { let i = (rnd() % ns as u64) as usize; (i..ns.min(i + 65536)).find(|&j| bits[j / 8] >> (j % 8) & 1 != 0) }).collect() } else { Vec::new() };
        for i in (0..10000).map(|_| (rnd() % (ns as u64 + 4096)) as usize).chain(set) { assert_eq!(zr.read(i), bz.read(i), "{fd} L{h} state {i}: the readers differ"); checked.fetch_add(1, Relaxed); }
    });
    let (o, n) = (old_b.load(Relaxed), new_b.load(Relaxed));
    println!("repr_zconv {src} -> {dst}: {} layers, {} states, {} with a mask; old form {o} bytes, block form {n} bytes ({:.3} times), {} layers without a dictionary, {} states checked equal, {:.1} s",
        layers.len(), nstates.load(Relaxed), nset.load(Relaxed), n as f64 / o as f64, nodict.load(Relaxed), checked.load(Relaxed), t0.elapsed().as_secs_f64());
}
