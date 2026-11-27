//! gapfam MAXB OUTDIR TRACE... (techniques agent A, 2026-11-24, coordinator: the gap shift in the build from 16384 to 28671): the boards
//! to move with tile sum in [16384, 28672) that no live table covers (as gapcov), their gap images (STRATEGY 12:20 map), the histogram of
//! the gap level h, and the arrangement families (tiles of 2^G and more, canonical over the 8 turns, G = 9, 10, 11) of images and of
//! the original boards, with the mass the top families hold. Writes OUTDIR/orig.bin, OUTDIR/img.bin and OUTDIR/played.bin (the played afterstate of the original; u64, one board each).
use g2048::{board::*, blku::{UMask, canon_arr}}; use std::{collections::HashMap, io::Write};
fn image(b: u64) -> Option<(u64, u64)> { let mut lv = 0u32; let mut top = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v > 0 { lv |= 1 << v; top = top.max(v); } }
    let h = (1..top).rev().find(|&g| lv >> g & 1 == 0)?; let mut y = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; y |= (if v > h { v - 1 } else { v }) << (4 * c); } Some((y, h)) }
fn arr(b: u64, g: u64) -> u64 { let mut a = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v >= g { a |= v << (4 * c); } } canon_arr(a) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let maxb: u64 = a[1].parse().unwrap(); let od = &a[2]; let m = "/mnt/steamlibrary/g2048math/blk"; let t = Tables::new();
    let live: Vec<UMask> = ["sq8y", "uni8q", "st11k", "uni6x", "st13c", "st12i"].iter().map(|n| UMask::open(&format!("{m}/{n}"))).collect(); let st11j = UMask::open(&format!("{m}/st11j"));
    let mut fo = std::io::BufWriter::new(std::fs::File::create(format!("{od}/orig.bin")).unwrap()); let mut fi = std::io::BufWriter::new(std::fs::File::create(format!("{od}/img.bin")).unwrap()); let mut fx = std::io::BufWriter::new(std::fs::File::create(format!("{od}/played.bin")).unwrap());
    let (mut n, mut nb, mut nu) = (0u64, 0u64, 0u64); let mut hh = [0u64; 16]; let mut fam: Vec<[HashMap<u64, u64>; 2]> = (0..3).map(|_| [HashMap::new(), HashMap::new()]).collect();
    let mut top14 = 0u64; let mut dsum: HashMap<u64, u64> = HashMap::new();
    'o: for f in &a[3..] { let d: Vec<u64> = std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut s0 = 0; for e in 0..d.len() { if d[e] != 0 { continue; } let mut i = s0;
            while i + 1 < e { let b = d[i]; let s = g2048::blku::tile_sum(b); n += 1;
                if s >= 16384 && s < 28672 { nb += 1;
                    let cov = live.iter().any(|u| u.advise(b, |dd| t.mv(b, dd).0).is_some()) || (max_exp(b) >= 14 && g2048::blku::rel3(b).map_or(false, |b3| st11j.advise(b3, |dd| t.mv(b3, dd).0).is_some()));
                    if !cov { nu += 1; if max_exp(b) >= 14 { top14 += 1; }
                        if let Some((y, h)) = image(b) { hh[h as usize] += 1; fo.write_all(&b.to_le_bytes()).unwrap(); fi.write_all(&y.to_le_bytes()).unwrap(); fx.write_all(&d[i + 1].to_le_bytes()).unwrap();
                            *dsum.entry((s - g2048::blku::tile_sum(y)) / 1024).or_default() += 1;
                            for (k, g) in [9u64, 10, 11].iter().enumerate() { *fam[k][0].entry(arr(y, *g)).or_default() += 1; *fam[k][1].entry(arr(b, *g)).or_default() += 1; } } } }
                if n >= maxb { break 'o; } i += 2; }
            s0 = e + 1; } }
    println!("gapfam: {n} boards, {nb} in 16384 to 28671, {nu} uncovered ({top14} with a 16384)");
    println!("  gap level h of the uncovered: {}", (1..15).filter(|&h| hh[h] > 0).map(|h| format!("{h}:{:.1}%", 100.0 * hh[h] as f64 / nu as f64)).collect::<Vec<_>>().join(" "));
    let mut ds: Vec<_> = dsum.into_iter().collect(); ds.sort(); println!("  tile sum drop (units of 1024): {}", ds.iter().map(|(k, v)| format!("{k}:{:.1}%", 100.0 * *v as f64 / nu as f64)).collect::<Vec<_>>().join(" "));
    for (k, g) in [9, 10, 11].iter().enumerate() { for (w, nm) in [(0, "images"), (1, "originals")] {
        let mut v: Vec<(u64, u64)> = fam[k][w].iter().map(|(a, c)| (*c, *a)).collect(); v.sort_by(|x, y| y.cmp(x)); let tot: u64 = v.iter().map(|x| x.0).sum();
        let cum = |q: usize| 100.0 * v.iter().take(q).map(|x| x.0).sum::<u64>() as f64 / tot.max(1) as f64;
        println!("  G {g} {nm}: {} families; top 1 {:.1}%, 5 {:.1}%, 10 {:.1}%, 20 {:.1}%, 50 {:.1}%, 200 {:.1}%", v.len(), cum(1), cum(5), cum(10), cum(20), cum(50), cum(200));
        if *g == 10 { for (c, ar) in v.iter().take(8) { println!("     {:016x} {:.2}%", ar, 100.0 * *c as f64 / tot as f64); } } } }
}
