//! hugebench: what 2 MiB pages are worth for the 3-ply network search (speed agent, 2026-11-17).
//!   hugebench WEIGHTS NET POOL GAMES MOVES MODE     (the G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP of the network must be set)
//! Loads only the tables the pool can read (as `luck --lazy`), then plays GAMES games from the pool boards with the 3-ply
//! search, at most MOVES moves each, and prints the moves per second and a checksum of the boards played.
//! MODE: default  = as the tools load today (madvise for huge pages before the read; the kernel gives them only if it
//!                  has free 2 MiB blocks at that moment)
//!       small    = 4 KiB pages (set G2048_HUGE=0 in the environment as well)
//!       collapse = after the read, madvise(MADV_COLLAPSE) on the weights: the kernel builds the 2 MiB pages now
//!                  (it compacts memory for them), whatever the state of the free lists was during the read
//!       split    = loaded on 2 MiB pages as `default`, then one 4 KiB page inside every 2 MiB block is made read-only
//!                  (mprotect). The kernel then maps each block with 4 KiB entries, but the memory stays where it is:
//!                  the physical addresses are those of the 2 MiB pages, the page tables and the TLB are those of 4 KiB
//!                  pages. This separates the two possible causes of a speed difference between the page sizes.
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; fn mprotect(addr: *mut core::ffi::c_void, len: usize, prot: i32) -> i32; }
fn anon_huge_kb() -> u64 { std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|s| s.lines().find(|l| l.starts_with("AnonHugePages")).and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse().ok()))).unwrap_or(0) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (games, cap): (usize, u64) = (a[4].parse().unwrap(), a[5].parse().unwrap()); let mode = a[6].as_str();
    let ms = pool[..games].iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap();
    let t0 = std::time::Instant::now();
    // G2048_FULL=1: the whole file is loaded (as the tools do without --lazy)
    let (net, tables) = if std::env::var("G2048_FULL").is_ok() { let n = Net::load(&a[1], &a[2]); let t: Vec<usize> = (0..n.stages).collect(); (n, t) } else { Net::load_from_sum(&a[1], &a[2], ms) };
    let tl = net.w.len() / net.stages; let tload = t0.elapsed().as_secs_f64();
    let t1 = std::time::Instant::now(); let (mut ok, mut bad) = (0u64, 0u64);
    if mode == "collapse" {
        // one call per 2 MiB block of the loaded tables: a block that cannot be built stays on small pages
        for &t in &tables { let p = net.w.as_ptr() as usize + 4 * t * tl; let (s, e) = ((p + (1 << 21) - 1) & !((1 << 21) - 1), (p + 4 * tl) & !((1 << 21) - 1));
            let mut q = s; while q < e { if unsafe { madvise(q as *mut _, 1 << 21, 25) } == 0 { ok += 1; } else { bad += 1; } q += 1 << 21; } }
    }
    let before = anon_huge_kb() / 1024;
    if mode == "split" {
        for &t in &tables { let p = net.w.as_ptr() as usize + 4 * t * tl; let (s, e) = ((p + (1 << 21) - 1) & !((1 << 21) - 1), (p + 4 * tl) & !((1 << 21) - 1));
            let mut q = s; while q < e { if unsafe { mprotect((q + 4096) as *mut _, 4096, 1) } == 0 { ok += 1; } else { bad += 1; } q += 1 << 21; } }
        println!("split: {before} MiB were on 2 MiB pages after the load, {} MiB are still mapped as 2 MiB pages after the split of {ok} blocks", anon_huge_kb() / 1024);
    }
    let tcol = t1.elapsed().as_secs_f64();
    let tb = Tables::new(); let t2 = std::time::Instant::now();
    let r: Vec<(u64, u64)> = (0..games).into_par_iter().map(|g| { let s = Search::new(&net, &tb); let mut rng = Rng(0x9E3779B97F4A7C15u64.wrapping_mul(g as u64 + 1));
        let (mut b, mut n, mut h) = (pool[g], 0u64, 0u64);
        while n < cap { let Some((x, _, _)) = s.choose(b, 3) else { break }; if max_exp(x) >= 15 { break; } b = spawn(x, &mut rng); n += 1; h = (h ^ b).wrapping_mul(0x100000001B3); }
        (n, h) }).collect();
    let dt = t2.elapsed().as_secs_f64(); let moves: u64 = r.iter().map(|x| x.0).sum(); let sum = r.iter().fold(0u64, |s, x| s.wrapping_mul(31).wrapping_add(x.1));
    println!("hugebench {mode}: tables {tables:?}, load {tload:.1} s, collapse {tcol:.1} s ({ok} blocks built, {bad} refused), huge pages now {} MiB of {} MiB loaded | {moves} moves in {dt:.2} s = {:.0} moves per second on {} threads | checksum {sum:016x}",
        anon_huge_kb() / 1024, tables.len() * tl * 4 >> 20, moves as f64 / dt, rayon::current_num_threads());
}
