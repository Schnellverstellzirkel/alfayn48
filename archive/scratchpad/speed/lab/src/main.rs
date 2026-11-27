//! lab: the 3-ply search with the lines of every table relabelled (weight i at i ^ (i >> 7), so line L at L ^ (L >> 7)), against the file order.
//!   lab WEIGHTS NET POOL GAMES MOVES      built twice: with LAB_FOLD set (relabelled) and without (file order).
//! G2048_HUGE=0: 4 KiB pages. Same games and same checksum as g2048's hugebench when the values are the same.
#![allow(dead_code)]
mod netf; mod searchf;
use g2048::board::*; use netf::Net; use rayon::prelude::*; use searchf::Search;
fn anon_huge_mb() -> u64 { std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|s| s.lines().find(|l| l.starts_with("AnonHugePages")).and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()))).unwrap_or(0) / 1024 }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (games, cap): (usize, u64) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let ms = pool[..games].iter().map(|&b| netf::tile_sum(b)).min().unwrap();
    let (mut net, tables) = Net::load_from_sum(&a[1], &a[2], ms); let tl = net.w.len() / net.stages;
    let t1 = std::time::Instant::now();
    if netf::FOLD { for &t in &tables { net.w[t * tl..(t + 1) * tl].par_chunks_mut(1 << 24).for_each(|blk| { let tmp = blk.to_vec();
        for i in 0..(1usize << 24) { blk[i ^ (i >> 7)] = tmp[i]; } }); } }
    // LAB_COLLAPSE=R: after the load and the relabelling, ask the kernel R times to build 2 MiB pages under the loaded tables
    // (madvise MADV_COLLAPSE, one block at a time; a block that cannot be built now is asked again in the next round)
    let rounds: usize = std::env::var("LAB_COLLAPSE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
    let mut todo: Vec<usize> = Vec::new();
    if rounds > 0 { for &t in &tables { let p = net.w.as_ptr() as usize + 4 * t * tl; let (s0, e) = ((p + (1 << 21) - 1) & !((1 << 21) - 1), (p + 4 * tl) & !((1 << 21) - 1)); let mut q = s0; while q < e { todo.push(q); q += 1 << 21; } } }
    for r in 0..rounds { let before = todo.len(); todo.retain(|&q| unsafe { madvise(q as *mut _, 1 << 21, 25) } != 0);
        eprintln!("collapse round {}: {} blocks built, {} left, {:.1} s", r + 1, before - todo.len(), todo.len(), t1.elapsed().as_secs_f64()); if todo.is_empty() { break; } std::thread::sleep(std::time::Duration::from_millis(200)); }
    let tperm = t1.elapsed().as_secs_f64();
    let tb = Tables::new(); let t2 = std::time::Instant::now();
    let r: Vec<(u64, u64)> = (0..games).into_par_iter().map(|g| { let s = Search::new(&net, &tb); let mut rng = Rng(0x9E3779B97F4A7C15u64.wrapping_mul(g as u64 + 1));
        let (mut b, mut n, mut h) = (pool[g], 0u64, 0u64);
        while n < cap { let Some((x, _, _)) = s.choose(b, 3) else { break }; if max_exp(x) >= 15 { break; } b = spawn(x, &mut rng); n += 1; h = (h ^ b).wrapping_mul(0x100000001B3); }
        (n, h) }).collect();
    let dt = t2.elapsed().as_secs_f64(); let moves: u64 = r.iter().map(|x| x.0).sum(); let sum = r.iter().fold(0u64, |s, x| s.wrapping_mul(31).wrapping_add(x.1));
    println!("lab {}: {} MiB of {} on 2 MiB pages, relabelling {tperm:.1} s | {moves} moves in {dt:.2} s = {:.0} moves per second on {} threads | checksum {sum:016x}",
        if netf::FOLD { "lines relabelled" } else { "file order      " }, anon_huge_mb(), tables.len() * tl * 4 >> 20, moves as f64 / dt, rayon::current_num_threads());
}
