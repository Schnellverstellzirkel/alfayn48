//! leafseq: the weight reads of the 3-ply search, replayed without the search, on the two page sizes and with the lines of
//! each table in their file order or relabelled by a mixing function (speed agent, 2026-11-17).
//!   leafseq WEIGHTS POOL BOARDS REPEAT MODE     MODE: plain | mixed | pagemix     LEAFSEQ_HUGE=1: the weights that are read
//!   sit on 2 MiB pages if the kernel has them (the line printed says how many MiB it gave); otherwise 4 KiB pages.
//! The leaf groups are those of Search::flast: for every board of the pool, every chance node of depth 1 of its 3-ply
//! search, the leaves under it that are not in a leaf table of 8,192 slots, in groups of 16. Each thread replays the
//! groups of its own share of the boards (as games in parallel do): all the weights of a group are prefetched, then
//! each leaf is summed in the order of Net::v. `mixed` reads the same weights from a copy of the tables in which line L
//! of a table (16 weights, 64 bytes) sits at position mix(L): the values must be the same bits.
use g2048::{board::*, net::{idx8, syms, Net}};
use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
/// relabelling of the 2^20 lines of a pattern block. K = 0: none. K = 1 (`mixed`): every bit of the line number is mixed.
/// K = 2 (`pagemix`): the 64 lines of a 4 KiB page stay together and in order, the page number (14 bits) is mixed: the
/// cache sets are used as on scattered 4 KiB frames, and neighbours stay neighbours.
#[inline(always)] fn mix<const K: u8>(l: usize) -> usize {
    if K == 0 { return l; }
    if K == 1 { let mut l = l; l ^= l >> 10; l = l.wrapping_mul(0x9E3779B1) & 0xFFFFF; l ^= l >> 10; l = l.wrapping_mul(0x85EBCA6B) & 0xFFFFF; return l ^ (l >> 10); }
    let mut q = l >> 6; q ^= q >> 7; q = q.wrapping_mul(0x9E3779B1) & 0x3FFF; q ^= q >> 7; q = q.wrapping_mul(0x85EBCA6B) & 0x3FFF; q ^= q >> 7; (q << 6) | (l & 63)
}
fn huge_mb() -> u64 { std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|s| s.lines().find(|l| l.starts_with("AnonHugePages")).and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()))).unwrap_or(0) / 1024 }
#[inline(never)] fn replay<const K: u8>(w: &[f32], groups: &[Vec<(u64, usize)>]) -> (u64, u64) {
    let wp = w.as_ptr(); let mut idx = [0u32; 1024]; let (mut sum, mut n) = (0u64, 0u64);
    for g in groups { let mut j = 0;
        for &(b, base) in g { for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let i = (mix::<K>(i8[p] >> 4) << 4) | (i8[p] & 15);
            let a = base + ((p << 24) | i); idx[j] = a as u32; unsafe { _mm_prefetch(wp.add(a) as *const i8, _MM_HINT_T0); } j += 1; } } }
        for k in 0..g.len() { let mut v = 0.0f32; for q in 0..64 { v += unsafe { *wp.add(idx[64 * k + q] as usize) }; } sum = sum.wrapping_mul(31).wrapping_add(v.to_bits() as u64); n += 1; } }
    (sum, n)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (nb, rep): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let small = std::env::var("LEAFSEQ_HUGE").map_or(true, |v| v != "1");
    // the buffer that is read gets the large pages: the loaded network for `plain`, the relabelled copy otherwise
    if small || a[5] != "plain" { std::env::set_var("G2048_HUGE", "0"); } else { std::env::remove_var("G2048_HUGE"); }
    let ms = pool[..nb].iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap();
    let (net, tables) = Net::load_from_sum(&a[1], "8x6", ms); let tl = net.w.len() / net.stages; let tb = Tables::new();
    let threads = rayon::current_num_threads();
    // the groups of each thread
    let per: Vec<Vec<Vec<(u64, usize)>>> = (0..threads).map(|th| { let mut groups = Vec::new(); let mut lc = vec![u64::MAX; 1 << 13];
        for &b in &pool[nb * th / threads..nb * (th + 1) / threads] { for d in 0..4 { let (x, _) = tb.mv(b, d); if x == b { continue; }
            for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for t in [1u64, 2] { let s = x | t << (4 * i);
                for d2 in 0..4 { let (x2, _) = tb.mv(s, d2); if x2 == s { continue; } let mut todo = Vec::new();
                    for i2 in 0..16 { if (x2 >> (4 * i2)) & 0xF != 0 { continue; } for t2 in [1u64, 2] { let s2 = x2 | t2 << (4 * i2);
                        for d3 in 0..4 { let (x3, _) = tb.mv(s2, d3); if x3 == s2 { continue; } let h = (x3.wrapping_mul(0x9E3779B97F4A7C15) >> 51) as usize; if lc[h] != x3 { lc[h] = x3; todo.push((x3, net.stage_base(x3))); } } } }
                    for c in todo.chunks(16) { groups.push(c.to_vec()); } } } } } }
        groups }).collect();
    let leaves: usize = per.iter().flatten().map(|g| g.len()).sum(); let ngroups: usize = per.iter().map(|g| g.len()).sum();
    let check: u64 = per.iter().map(|gs| { let mut s = 0u64; for g in gs { for &(b, _) in g { s = s.wrapping_mul(31).wrapping_add(net.v(b).to_bits() as u64); } } s }).fold(0, |x, y| x ^ y);
    println!("leafseq: {nb} boards, {leaves} leaves in {ngroups} groups, {threads} threads, {} pages, tables {tables:?}", if small { "4 KiB" } else { "2 MiB asked" });
    for mode in &a[5..] {
        let k: u8 = match mode.as_str() { "plain" => 0, "mixed" => 1, "pagemix" => 2, _ => panic!("mode") }; let mixed = k != 0;
        let mixk = |l: usize| if k == 1 { mix::<1>(l) } else { mix::<2>(l) };
        // the copy for `mixed`: same weights, line L of every loaded table at mix(L) inside its pattern block
        let copy: Option<Vec<f32>> = if mixed { let mut c: Vec<f32> = vec![0.0; net.w.len()];
            if !small { let p = (c.as_ptr() as usize + 4095) & !4095; unsafe { madvise(p as *mut _, c.len() * 4 - 4096, 14); } } else { let p = (c.as_ptr() as usize + 4095) & !4095; unsafe { madvise(p as *mut _, c.len() * 4 - 4096, 15); } }
            for &t in &tables { for p in 0..8 { let base = t * tl + (p << 24); for l in 0..(1usize << 20) { let (s, d) = (base + (l << 4), base + (mixk(l) << 4)); c[d..d + 16].copy_from_slice(&net.w[s..s + 16]); } } }
            Some(c) } else { None };
        let w: &[f32] = copy.as_deref().unwrap_or(&net.w);
        let hm = huge_mb(); let t = std::time::Instant::now();
        let r: Vec<(u64, u64)> = std::thread::scope(|sc| { let hs: Vec<_> = per.iter().map(|gs| sc.spawn(move || { let mut o = (0, 0); for _ in 0..rep { o = match k { 0 => replay::<0>(w, gs), 1 => replay::<1>(w, gs), _ => replay::<2>(w, gs) }; } o })).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        let dt = t.elapsed().as_secs_f64(); let sum = r.iter().fold(0u64, |x, y| x ^ y.0);
        println!("   {mode:7} lines, {hm:5} MiB on 2 MiB pages in the process: {:6.1} ns per leaf per thread, {:6.2} M leaves per second in all | values {}", dt * 1e9 * threads as f64 / (leaves * rep) as f64, (leaves * rep) as f64 / dt / 1e6, if sum == check { "the same as Net::v" } else { "DIFFERENT" });
    }
}
