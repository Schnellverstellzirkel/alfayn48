//! repr_lowent (data agent 2026-11-27 13:20, coordinator 13:00): arrivals at a tile sum in real traces, who played the moves into
//! them, and the sibling moves at the last decisions, valued exactly from probe values at the border.
//!   repr_lowent arr SMIN K OUT.txt UM0..UM5 -- TRACE.tr...
//!     per game that reaches SMIN (global game index over the traces in the order given, the .out file next to each .tr): one line
//!     "g won e entry_hex" then, for j = 1..K back from the entry (the board e - j), "board_hex played_dir src adv legal" where src is the
//!     first table of UM0..UM5 (live order) that advises the board, 6 = none (frames, envelope or search), adv the advised move bits of
//!     that table (16 = none), legal the legal move bits; a missing board (game shorter than K) is "0 9 9 16 0".
//!   repr_lowent leaves SMIN DEPTH BOARDS.txt OUT.u64
//!     for every board (hex, one per line): every legal move, every spawn (2 at 0.9, 4 at 0.1 on each empty cell); a child of tile sum
//!     SMIN or more is a leaf (written once), a child under SMIN is expanded again while DEPTH lasts. Prints the leaf count and how
//!     many children under SMIN were left at the depth limit.
//!   repr_lowent eval SMIN DEPTH BOARDS.txt VALS.txt OUT.txt
//!     VALS: blku --probe lines (hex board, value, ...). Per board: the expectimax value of each legal move with the leaves valued by
//!     VALS (a leaf missing from VALS counts 0 and is counted; a child without a legal move is worth 0; a child under SMIN at the depth
//!     limit counts 0 and is counted). OUT: "board_hex v_left v_right v_up v_down missing_mass" (-1 = illegal move).
use g2048::blku::{tile_sum, UMask};
use g2048::board::Tables;
use rayon::prelude::*;
use std::collections::HashMap;

fn legal(t: &Tables, b: u64) -> u8 { (0..4).filter(|&d| t.mv(b, d).0 != b).fold(0u8, |m, d| m | 1 << d) }
fn kids(x: u64) -> Vec<(u64, f64)> { let e: Vec<usize> = (0..16).filter(|&c| (x >> (4 * c)) & 15 == 0).collect(); let n = e.len() as f64;
    e.iter().flat_map(|&c| [(x | 1u64 << (4 * c), 0.9 / n), (x | 2u64 << (4 * c), 0.1 / n)]).collect() }
fn leaves(t: &Tables, b: u64, smin: u64, depth: u32, out: &mut Vec<u64>, cut: &mut u64) {
    for d in 0..4 { let x = t.mv(b, d).0; if x == b { continue; }
        for (y, _) in kids(x) { if tile_sum(y) >= smin { out.push(y); } else if depth > 1 { leaves(t, y, smin, depth - 1, out, cut); } else { *cut += 1; } } } }
/// expectimax value of move d of b, and the probability mass valued 0 for want of a value
fn qval(t: &Tables, b: u64, d: usize, smin: u64, depth: u32, v: &HashMap<u64, f64>) -> (f64, f64) {
    let x = t.mv(b, d).0; if x == b { return (-1.0, 0.0); } let (mut q, mut miss) = (0.0, 0.0);
    for (y, p) in kids(x) {
        if tile_sum(y) >= smin { match v.get(&y) { Some(&u) => q += p * u, None => { if legal(t, y) != 0 { miss += p; } } } }
        else if depth > 1 { let (mut best, mut bm) = (0.0f64, 0.0f64); let mut any = false;
            for e in 0..4 { let (u, m) = qval(t, y, e, smin, depth - 1, v); if u < 0.0 { continue; } if !any || u > best { best = u; bm = m; any = true; } }
            q += p * best; miss += p * bm; }
        else { miss += p; } }
    (q, miss) }
fn read_hex(f: &str) -> Vec<u64> { std::fs::read_to_string(f).unwrap().lines().filter_map(|l| u64::from_str_radix(l.split_whitespace().next()?, 16).ok()).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    match a[1].as_str() {
        "arr" => { use std::io::{Read, Write};
            let smin: u64 = a[2].parse().unwrap(); let k: usize = a[3].parse().unwrap(); let um: Vec<UMask> = (5..11).map(|i| UMask::open(&a[i])).collect();
            let src = |b: u64| -> (usize, u8) { for i in 0..6 { if let Some(m) = um[i].advise(b, |d| t.mv(b, d).0) { return (i, (0..4).filter(|&d| m[d]).fold(0u8, |x, d| x | 1 << d)); } } (6, 16) };
            let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let mut g0 = 0usize; let mut nreach = 0usize;
            for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
                let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
                let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23];
                let (mut cur, mut gs): (Vec<u64>, Vec<Vec<u64>>) = (Vec::new(), Vec::new()); let mut gn = 0usize;
                let flush = |gs: &mut Vec<Vec<u64>>, first: usize, o: &mut std::io::BufWriter<std::fs::File>, nreach: &mut usize| {
                    let lines: Vec<String> = gs.par_iter().enumerate().filter_map(|(gi, g)| { let n = g.len() / 2;
                        let e = (0..n).find(|&j| tile_sum(g[2 * j]) >= smin)?; let mut s = format!("{} {} {} {:016x}", first + gi, won[first - g0 + gi] as u8, e, g[2 * e]);
                        for j in 1..=k { if e < j { s += " 0 9 9 16 0"; continue; } let b = g[2 * (e - j)]; let x = g[2 * (e - j) + 1];
                            let pd = (0..4).find(|&d| t.mv(b, d).0 == x).unwrap_or(9); let (sr, ad) = src(b); s += &format!(" {:016x} {} {} {} {}", b, pd, sr, ad, legal(&t, b)); }
                        Some(s + "\n") }).collect();
                    *nreach += lines.len(); for l in lines { o.write_all(l.as_bytes()).unwrap(); } gs.clear(); };
                let mut first = g0;
                loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
                    for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x != 0 { cur.push(x); continue; }
                        gs.push(std::mem::take(&mut cur)); gn += 1; if gs.len() == 2048 { let m = gs.len(); flush(&mut gs, first, &mut o, &mut nreach); first += m; } } }
                if !gs.is_empty() { flush(&mut gs, first, &mut o, &mut nreach); }
                assert!(gn == won.len(), "{tr}: {gn} games in the trace, {} in the out file", won.len()); g0 += gn; eprintln!("arr: {tr} {gn} games"); }
            eprintln!("arr: {g0} games, {nreach} reach {smin}"); }
        "leaves" => { let smin: u64 = a[2].parse().unwrap(); let depth: u32 = a[3].parse().unwrap(); let bs = read_hex(&a[4]);
            let r: Vec<(Vec<u64>, u64)> = bs.par_iter().map(|&b| { let (mut o, mut c) = (Vec::new(), 0u64); leaves(&t, b, smin, depth, &mut o, &mut c); o.sort_unstable(); o.dedup(); (o, c) }).collect();
            let cut: u64 = r.iter().map(|x| x.1).sum(); let mut all: Vec<u64> = r.into_iter().flat_map(|x| x.0).collect(); all.par_sort_unstable(); all.dedup();
            std::fs::write(&a[5], all.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            println!("{} boards: {} distinct leaves at {smin} and more, {cut} children under {smin} at the depth limit {depth}", bs.len(), all.len()); }
        "eval" => { let smin: u64 = a[2].parse().unwrap(); let depth: u32 = a[3].parse().unwrap(); let bs = read_hex(&a[4]);
            let v: HashMap<u64, f64> = std::fs::read_to_string(&a[5]).unwrap().lines().filter_map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() < 2 { return None; } Some((u64::from_str_radix(p[0], 16).ok()?, p[1].parse().ok()?)) }).collect();
            let r: Vec<String> = bs.par_iter().map(|&b| { let mut s = format!("{b:016x}"); let mut mm = 0f64;
                for d in 0..4 { let (q, m) = qval(&t, b, d, smin, depth, &v); s += &format!(" {q:.6}"); if q >= 0.0 { mm = mm.max(m); } } s + &format!(" {mm:.4}\n") }).collect();
            std::fs::write(&a[6], r.concat()).unwrap(); println!("{} boards valued with {} leaf values", bs.len(), v.len()); }
        // path GAMES.txt LO HI STEP OUT.txt UM0..UM5 -- TRACE.tr... (data agent 2026-11-27 14:10, coordinator: class C traced back): for each
        // listed game (global index, first field of each line) and each checkpoint s = LO, LO+STEP, ..., HI: the first board of tile sum s or
        // more, "g s board_hex src moves n4 nsp c0..c6" with src the first advising live table of that board, then over the window from the
        // previous checkpoint's board (LO: the window is empty): moves, 4 spawns, spawns, and who played each move (c0..c6 counts, 6 = none)
        "path" => { use std::io::{Read, Write};
            let want: std::collections::HashSet<usize> = std::fs::read_to_string(&a[2]).unwrap().lines().filter_map(|l| l.split_whitespace().next()?.parse().ok()).collect();
            let (lo, hi, st): (u64, u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap()); let um: Vec<UMask> = (7..13).map(|i| UMask::open(&a[i])).collect();
            let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
            let mut o = std::io::BufWriter::new(std::fs::File::create(&a[6]).unwrap()); let mut g = 0usize;
            for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
                let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23]; let mut cur: Vec<u64> = Vec::new(); let mut sel: Vec<(usize, Vec<u64>)> = Vec::new();
                loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
                    for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x != 0 { cur.push(x); continue; }
                        if want.contains(&g) { sel.push((g, std::mem::take(&mut cur))); } else { cur.clear(); } g += 1; } }
                let lines: Vec<String> = sel.par_iter().map(|(gi, gm)| { let n = gm.len() / 2; let mut s = String::new(); let mut prev: Option<usize> = None; let mut cp = lo;
                    while cp <= hi { let Some(e) = (0..n).find(|&j| tile_sum(gm[2 * j]) >= cp) else { break };
                        let (mut nm, mut n4, mut nsp, mut cs) = (0u32, 0u32, 0u32, [0u32; 7]);
                        if let Some(p) = prev { for k in p..e { nm += 1; cs[src(gm[2 * k])] += 1; let y = gm[2 * (k + 1)] ^ gm[2 * k + 1];
                            if y != 0 { nsp += 1; if (0..16).any(|c| (y >> (4 * c)) & 15 == 2) { n4 += 1; } } } }
                        s += &format!("{gi} {cp} {:016x} {} {nm} {n4} {nsp} {}\n", gm[2 * e], src(gm[2 * e]), cs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")); prev = Some(e); cp += st; }
                    s }).collect();
                for l in lines { o.write_all(l.as_bytes()).unwrap(); } eprintln!("path: {tr} done ({g} games so far)"); } }
        // spawnmap OUT.txt [--d8] -- TRACE... (data agent 2026-11-27 13:35, coordinator: the 4-spawn sensitivity map): per game "g won last_sum"
        // then for each window w = 0..31 of tile sum [16384 + 512 w, 16384 + 512 (w + 1)): reached n2b n4b n2s n4s n2o n4o, counting the spawns
        // on the afterstates of boards in the window. The chain is the greedy path from the largest tile of the afterstate to its largest
        // neighbour strictly lower, and on while one exists. Feed cells are the empty cells next to the end of the chain. b = the spawn lands
        // on a feed cell and the chain ends on a 64 or more, s = on a feed cell and the chain ends under 64, o = elsewhere.
        // --d8: won = the last board holds the 32768 (macroxue traces have no .out file). --base B --width W (before --): windows [B + W w, B + W (w + 1)).
        "spawnmap" => { use std::io::{Read, Write};
            let d8 = a.iter().any(|x| x == "--d8"); let ow = |k: &str, d: u64| a.iter().position(|x| x == k).map_or(d, |i| a[i + 1].parse().unwrap()); let (base, width) = (ow("--base", 16384), ow("--width", 512)); let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); let mut g = 0usize;
            let nb = |i: usize| -> Vec<usize> { let (r, k) = (i / 4, i % 4); let mut v = Vec::new(); if r > 0 { v.push(i - 4); } if r < 3 { v.push(i + 4); } if k > 0 { v.push(i - 1); } if k < 3 { v.push(i + 1); } v };
            let feed = |x: u64| -> (u16, bool) { let c: Vec<u64> = (0..16).map(|i| (x >> (4 * i)) & 15).collect(); let mut i = (0..16).max_by_key(|&j| c[j]).unwrap();
                loop { let nx = nb(i).into_iter().filter(|&j| c[j] > 0 && c[j] < c[i]).max_by_key(|&j| c[j]); match nx { Some(j) => i = j, None => break } }
                (nb(i).into_iter().filter(|&j| c[j] == 0).fold(0u16, |m, j| m | 1 << j), c[i] >= 6) };
            for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
                let won: Vec<bool> = if d8 { Vec::new() } else { std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect() };
                let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23]; let mut cur: Vec<u64> = Vec::new(); let mut gs: Vec<Vec<u64>> = Vec::new();
                loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
                    for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x != 0 { cur.push(x); continue; } gs.push(std::mem::take(&mut cur)); } }
                if !d8 { assert!(gs.len() == won.len(), "{tr}: {} games, {} outcomes", gs.len(), won.len()); }
                let lines: Vec<String> = gs.par_iter().enumerate().map(|(gi, gm)| { let n = gm.len() / 2; if n == 0 { return String::new(); }
                    let last = gm[2 * (n - 1)]; let last = if gm.len() % 2 == 1 { gm[gm.len() - 1] } else { last }; let w = if d8 { (0..16).any(|c| (last >> (4 * c)) & 15 == 15) } else { won[gi] };
                    let mut win = [[0u32; 7]; 32];
                    for k in 0..n { let s = tile_sum(gm[2 * k]); if s < base { continue; } let wi = ((s - base) / width) as usize; if wi >= 32 { break; } win[wi][0] = 1;
                        if 2 * (k + 1) >= gm.len() { continue; } let x = gm[2 * k + 1]; let y = gm[2 * (k + 1)] ^ x; if y == 0 { continue; }
                        let Some(c) = (0..16).find(|&c| (y >> (4 * c)) & 15 != 0) else { continue }; let four = (y >> (4 * c)) & 15 == 2; let (fm, big) = feed(x); let fd = fm >> c & 1 == 1;
                        win[wi][if !fd { 5 } else if big { 1 } else { 3 } + four as usize] += 1; }
                    let mut s = format!("{} {} {}", g + gi, w as u8, tile_sum(last)); for r in &win { for v in r { s += &format!(" {v}"); } } s + "\n" }).collect();
                g += gs.len(); for l in lines { o.write_all(l.as_bytes()).unwrap(); } eprintln!("spawnmap: {tr} ({g} games so far)"); } }
        _ => panic!("mode: arr, leaves, eval, path or spawnmap") }
}
