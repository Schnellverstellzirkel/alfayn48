//! repr_winluck (data agent 2026-11-27, the exact luck line at the carries; mathematics' carry windows, THEORY 11.42).
//! A carry window is every board to move whose tiles of 64 and more are 8 tiles, all different: the 8 blocks of the anonymous game
//! "8 blocks, 8 free cells, make a 64" (blk 4 6 8). Inside a window a spawn never changes the blocks, so every board a spawn can give
//! is a board of the same game and has an exact value there. The luck of a spawn is V(the board that came) less the mean of V over
//! all spawns, with the game's own P(4) = 6554 / 65536. Its sum over a game has mean zero for any V.
//!
//! repr_winluck pool OUT.bin LAYOUTS.txt TRACE...
//!   TRACE = raw --tracex traces (u64 words b0 x0 b1 x1 ... b_last, a zero word after each game). Writes the distinct boards (least of
//!   the 8 turns) that a spawn can give after a window move, and the window boards themselves, as a probe pool for `blk 4 6 8 --probe`;
//!   and the layouts of the blocks of the window boards with their counts (least 16-bit mask of the 8 turns, written like XXXX/XXXX/..../....).
//! repr_winluck luck VALUES.txt OUTDIR TRACE...
//!   VALUES.txt = blk's --probe output (board value ...). For each trace writes OUTDIR/<trace name>.wl, one line a game: for each of the
//!   9 window classes (the carries at 16384, 24576, 28672, 30720, 31744, 32256, 32512, 32640, and any other window) the summed luck,
//!   then the 9 counts of steps used and the 9 counts of steps skipped (a board without a value in VALUES).
use g2048::{blkt::fsym, board::Tables};
use std::collections::{HashMap, HashSet};
use std::io::Write;

fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
/// (is a window board, class 0..8, block mask)
fn window(b: u64) -> Option<(usize, u16)> {
    let (mut seen, mut n, mut sum, mut mask) = (0u32, 0u32, 0u64, 0u16);
    for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 6 { if seen >> e & 1 == 1 { return None; } seen |= 1 << e; n += 1; sum += 1u64 << e; mask |= 1 << i; } }
    if n != 8 { return None; }
    let c = sum + 64; let k = [16384u64, 24576, 28672, 30720, 31744, 32256, 32512, 32640].iter().position(|&x| x == c).unwrap_or(8);
    Some((k, mask))
}
fn layout_str(m: u16) -> String { (0..4).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }
fn canon_mask(b: u64) -> u16 { (0..8).map(|s| { let t = fsym(b, s); let mut m = 0u16; for i in 0..16 { if (t >> (4 * i)) & 15 >= 6 { m |= 1 << i; } } m }).min().unwrap() }
/// the words of a trace, read in place (a 936 MB trace is held once)
fn games(path: &str) -> Vec<u64> { use std::io::Read; let mut f = std::fs::File::open(path).unwrap(); let n = f.metadata().unwrap().len() as usize / 8; let mut v = vec![0u64; n];
    f.read_exact(unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, 8 * n) }).unwrap(); v }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let _t = Tables::new();
    match a[1].as_str() {
        "pool" => { let mut set: HashSet<u64> = HashSet::new(); let mut lay: HashMap<u16, u64> = HashMap::new(); let (mut steps, mut wins) = (0u64, 0u64);
            for tr in &a[4..] { let w = games(tr); let mut i = 0usize;
                while i < w.len() { let mut e = i; while e < w.len() && w[e] != 0 { e += 1; } let g = &w[i..e]; i = e + 1;
                    let mut j = 0usize;
                    while j + 2 < g.len() { let (b, x) = (g[j], g[j + 1]); j += 2;
                        if window(b).is_none() { continue; } steps += 1; *lay.entry(canon_mask(b)).or_insert(0) += 1; set.insert(canon(b));
                        if window(x).is_none() { wins += 1; continue; }   // the move itself changed the blocks (a 64 was made): no spawn luck
                        for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for tile in [1u64, 2] { set.insert(canon(x | tile << (4 * c))); } } } } }
            let mut v: Vec<u64> = set.into_iter().collect(); v.sort_unstable();
            let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); for b in &v { o.write_all(&b.to_le_bytes()).unwrap(); } o.flush().unwrap();
            let mut l: Vec<(u16, u64)> = lay.into_iter().collect(); l.sort_by(|p, q| q.1.cmp(&p.1));
            let mut o = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap()); for (m, n) in &l { writeln!(o, "{} {}", layout_str(*m), n).unwrap(); }
            println!("pool: {steps} window moves ({wins} change the blocks), {} distinct boards written, {} layouts; the 5 most common: {}", v.len(), l.len(),
                l.iter().take(5).map(|(m, n)| format!("{} {:.4}", layout_str(*m), *n as f64 / steps as f64)).collect::<Vec<_>>().join(", ")); }
        "luck" => { let mut val: HashMap<u64, f32> = HashMap::new();
            for l in std::fs::read_to_string(&a[2]).unwrap().lines() { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() < 2 { continue; }
                if let (Ok(b), Ok(v)) = (u64::from_str_radix(p[0], 16), p[1].parse::<f32>()) { val.insert(canon(b), v); } }
            let p4 = 6554.0f64 / 65536.0; let p2 = 1.0 - p4; let (mut tu, mut ts) = (0u64, 0u64);
            for tr in &a[4..] { let w = games(tr); let name = std::path::Path::new(tr).file_name().unwrap().to_str().unwrap();
                let mut o = std::io::BufWriter::new(std::fs::File::create(format!("{}/{}.wl", a[3], name)).unwrap()); let mut i = 0usize;
                while i < w.len() { let mut e = i; while e < w.len() && w[e] != 0 { e += 1; } let g = &w[i..e]; i = e + 1;
                    let (mut luck, mut used, mut skip) = ([0f64; 9], [0u32; 9], [0u32; 9]); let mut j = 0usize;
                    while j + 2 < g.len() { let (b, x, nx) = (g[j], g[j + 1], g[j + 2]); j += 2;
                        let Some((k, _)) = window(b) else { continue; }; if window(x).is_none() { continue; }
                        let ne = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).count() as f64; let (mut mean, mut ok) = (0f64, true);
                        for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, p2), (2u64, p4)] {
                            match val.get(&canon(x | tile << (4 * c))) { Some(&v) => mean += pp / ne * v as f64, None => ok = false } } }
                        let got = val.get(&canon(nx)); if !ok || got.is_none() { skip[k] += 1; continue; }
                        luck[k] += *got.unwrap() as f64 - mean; used[k] += 1; }
                    let s: Vec<String> = luck.iter().map(|v| format!("{v:.6}")).chain(used.iter().map(|v| v.to_string())).chain(skip.iter().map(|v| v.to_string())).collect();
                    writeln!(o, "{}", s.join(" ")).unwrap(); tu += used.iter().sum::<u32>() as u64; ts += skip.iter().sum::<u32>() as u64; }
                o.flush().unwrap(); }
            println!("luck: {} boards with a value; steps used {tu}, skipped {ts} ({:.2}% used)", val.len(), 100.0 * tu as f64 / (tu + ts).max(1) as f64); }
        _ => panic!("mode: pool or luck") }
}
