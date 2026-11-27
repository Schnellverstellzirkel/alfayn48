//! basegap TRACE ARRLIST OUTDIR (techniques agent A, 2026-11-24, coordinator 22:52: exact value lost per game in the st14 band, on the
//! live base). Streams a traced luck run (b x b x ... 0 per game) and keeps the boards to move with a 16384 whose gap image (STRATEGY
//! 12:20 map) falls in the two bands the st14 list serves: h 13 at tile sum 22528 to 24575 and h 12 at 26624 to 28671, and whose image
//! arrangement (tiles of 64 and more, canonical) is one of the list's (ARRLIST, u64 each, as blku writes arr.bin). Writes
//! OUTDIR/orig.bin, img.bin, played.bin (as gapfam) and gid.bin (u32 game index), so gapread and gameloss read them.
use g2048::{board::*, blku::canon_arr}; use std::io::{Read, Write};
fn image(b: u64) -> Option<(u64, u64)> { let mut lv = 0u32; let mut top = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v > 0 { lv |= 1 << v; top = top.max(v); } }
    let h = (1..top).rev().find(|&g| lv >> g & 1 == 0)?; let mut y = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; y |= (if v > h { v - 1 } else { v }) << (4 * c); } Some((y, h)) }
fn arr(b: u64, g: u64) -> u64 { let mut a = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v >= g { a |= v << (4 * c); } } canon_arr(a) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let od = &a[3];
    let list: std::collections::HashSet<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| canon_arr(u64::from_le_bytes(c.try_into().unwrap()))).collect();   // canonical over the 8 turns, as arr()
    let mk = |n: &str| std::io::BufWriter::new(std::fs::File::create(format!("{od}/{n}")).unwrap());
    let (mut fo, mut fi, mut fx, mut fg) = (mk("orig.bin"), mk("img.bin"), mk("played.bin"), mk("gid.bin"));
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap()); let mut buf = [0u8; 8]; let mut g: Vec<u64> = Vec::new();
    let (mut gi, mut nband, mut nkeep) = (0u32, 0u64, 0u64);
    loop { let eof = f.read_exact(&mut buf).is_err(); let w = if eof { 0 } else { u64::from_le_bytes(buf) }; if w != 0 { g.push(w); continue; }
        if !g.is_empty() { for i in (0..g.len().saturating_sub(1)).step_by(2) { let (b, x) = (g[i], g[i + 1]); if max_exp(b) < 14 { continue; }
                let s = g2048::blku::tile_sum(b); let want = if (22528..24576).contains(&s) { 13 } else if (26624..28672).contains(&s) { 12 } else { continue };
                let Some((im, h)) = image(b) else { continue }; if h != want { continue; } nband += 1; if !list.contains(&arr(im, 6)) { continue; } nkeep += 1;
                for (fh, v) in [(&mut fo, b), (&mut fi, im), (&mut fx, x)] { fh.write_all(&v.to_le_bytes()).unwrap(); } fg.write_all(&gi.to_le_bytes()).unwrap(); }
            gi += 1; g.clear(); }
        if eof { break; } }
    println!("basegap: {gi} games, {nband} boards to move in the two bands with the matching gap level, {nkeep} with the image arrangement in the list");
}
