//! bench WEIGHTS POOL [LEAVES] [THREADS]: speed of the leaf evaluation and of the 3-ply search, variant by variant.
//! Every time is CPU time of the thread (the machine is often shared), the best of 5 interleaved rounds.
//! The leaf stream is the list of leaves of real 3-ply search trees in visit order, so the memory access pattern is
//! the one of a search. Every variant must return the same checksum bit for bit.
//! G2048_HUGE=0 loads the weights on 4 KiB pages (the old way); default = madvise(MADV_HUGEPAGE) before the read.
use g2048::{board::*, net::{Net, syms, PATS_8X6, load_f32}, search::{Search, LEAVES}};
#[repr(C)] struct Timespec { s: i64, ns: i64 }
extern "C" { fn clock_gettime(id: i32, t: *mut Timespec) -> i32; }
fn cpu() -> f64 { let mut t = Timespec { s: 0, ns: 0 }; unsafe { clock_gettime(3, &mut t); } t.s as f64 + t.ns as f64 * 1e-9 }
fn status(key: &str) -> String { std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with(key)).unwrap_or("").to_string() }
fn rollup(key: &str) -> String { std::fs::read_to_string("/proc/self/smaps_rollup").unwrap().lines().find(|l| l.starts_with(key)).unwrap_or("").to_string() }
fn chance(t: &Tables, a: u64, depth: u32, out: &mut Vec<u64>, cap: usize) {
    if out.len() >= cap { return; }
    if depth == 0 { out.push(a); return; }
    for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
        for tile in [1u64, 2] { let s = a | (tile << (4 * i)); for d in 0..4 { let (x, _) = t.mv(s, d); if x != s { chance(t, x, depth - 1, out, cap); } } } }
}
// the first version of the value function: pattern loop for the index, loops for the table choice
fn sum_old(net: &Net, s: &[u64]) -> f64 {
    let mut tot = 0.0f64;
    for &b in s { let base = net.stage_base_ref(b); let mut v = 0.0f32;
        for x in syms(b) { for p in 0..net.pats.len() { v += net.w[base + ((p << net.sh) | net.index(x, p))]; } }
        tot += v as f64; }
    tot
}
fn sum_v(net: &Net, s: &[u64]) -> f64 { let mut tot = 0.0f64; for &b in s { tot += net.v(b) as f64; } tot }
fn sum_batch(net: &Net, s: &[u64], bsz: usize) -> f64 {
    let mut tot = 0.0f64; let mut out = vec![0.0f32; bsz]; let mut idx = Vec::new();
    for c in s.chunks(bsz) { net.v_batch(c, &mut out[..c.len()], &mut idx); for &v in &out[..c.len()] { tot += v as f64; } }
    tot
}
fn run(name: &str, net: &Net, _m: &[u64; 8], s: &[u64]) -> f64 {
    match name { "old" => sum_old(net, s), "v" => sum_v(net, s), "batch16" => sum_batch(net, s, 16), "batch100" => sum_batch(net, s, 100), _ => f64::NAN }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let nl: usize = a.get(3).map_or(2_000_000, |x| x.parse().unwrap());
    let nt: usize = a.get(4).map_or(16, |x| x.parse().unwrap());
    let huge = std::env::var("G2048_HUGE").map_or(true, |v| v != "0");
    let t0 = std::time::Instant::now();
    let _ = huge; let net = if std::env::var("G2048_OLDLOAD").is_ok() { let bytes = std::fs::read(&a[1]).unwrap(); Net::from_weights(bytes.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>(), "8x6") } else { Net::from_weights(load_f32(&a[1]), "8x6") };
    println!("load {:.2} s | {} | {} | {}", t0.elapsed().as_secs_f64(), status("VmHWM"), status("VmRSS"), rollup("AnonHugePages"));
    let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut m = [0u64; 8]; for (p, s) in PATS_8X6.iter().enumerate() { for c in s.chars() { m[p] |= 0xF << (4 * c.to_digit(16).unwrap()); } }
    // leaf stream: 1-ply games from pool boards, the 3-ply tree of every 16th position (at most 4000 leaves each)
    let mut leaves: Vec<u64> = Vec::with_capacity(nl + 4000); let mut rng = Rng(12345); let mut g = 0;
    'o: loop {
        let mut b = pool[(g * 37) % pool.len()]; g += 1; let mut k = 0;
        loop {
            if max_exp(b) >= 15 { break; }
            let s = Search::new(&net, &t); let Some((x, _, _)) = s.choose(b, 1) else { break };
            if k % 16 == 0 { let cap = (leaves.len() + 4000).min(nl); for d in 0..4 { let (y, _) = t.mv(b, d); if y != b { chance(&t, y, 2, &mut leaves, cap); } } if leaves.len() >= nl { break 'o; } }
            k += 1; b = spawn(x, &mut rng);
        }
    }
    println!("{} leaves from {} games", leaves.len(), g);
    let names = ["old", "v", "batch16", "batch100"];
    // the table choice: the fast code against the reference, on the stream and on random boards
    let mut r2 = Rng(99); let mut bad = 0u64;
    for &b in &leaves { if net.stage_base(b) != net.stage_base_ref(b) { bad += 1; } }
    for _ in 0..4_000_000 { let b = r2.next() & r2.next(); if net.stage_base(b) != net.stage_base_ref(b) { bad += 1; } let b = b & r2.next() & 0xEEEE_EEEE_EEEE_EEEE | (14u64 << (4 * (r2.next() % 16))); if net.stage_base(b) != net.stage_base_ref(b) { bad += 1; } }
    println!("table choice: {bad} differences between the fast code and the reference | BMI2 build: {}", cfg!(target_feature = "bmi2"));
    // one thread
    let mut best = [f64::INFINITY; 4]; let mut sums = [0.0f64; 4];
    for _ in 0..5 { for (i, n) in names.iter().enumerate() { let c0 = cpu(); let s = run(n, &net, &m, &leaves); let dt = cpu() - c0; sums[i] = s; if dt < best[i] { best[i] = dt; } } }
    println!("one thread, leaf stream:");
    for (i, n) in names.iter().enumerate() { println!("  {n:11} {:7.2} M leaves per CPU-second | {:6.1} ns per leaf | checksum {} {}", leaves.len() as f64 / best[i] / 1e6, 1e9 * best[i] / leaves.len() as f64, sums[i], if sums[i].to_bits() == sums[0].to_bits() { "same" } else { "DIFFERENT" }); }
    // all threads at once: every thread runs the stream from another offset
    println!("{nt} threads at once, leaf stream:");
    for (_i, n) in names.iter().enumerate() {
        let w0 = std::time::Instant::now();
        let cs: Vec<f64> = std::thread::scope(|sc| { let hs: Vec<_> = (0..nt).map(|k| { let (net, m, leaves) = (&net, &m, &leaves); sc.spawn(move || {
            let off = k * leaves.len() / nt; let c0 = cpu(); let mut s = run(n, net, m, &leaves[off..]); s += run(n, net, m, &leaves[..off]); std::hint::black_box(s); cpu() - c0 }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        let wall = w0.elapsed().as_secs_f64(); let ct: f64 = cs.iter().sum();
        println!("  {n:11} {:7.2} M leaves per second in total | {:6.1} ns of CPU per leaf | wall {:.2} s", (nt * leaves.len()) as f64 / wall / 1e6, 1e9 * ct / (nt * leaves.len()) as f64, wall);
    }
    // the 3-ply search as the tools run it: 200 moves from each of 32 pool boards per thread
    for threads in [1, nt] {
        let w0 = std::time::Instant::now();
        let r: Vec<(f64, u64, u64)> = std::thread::scope(|sc| { let hs: Vec<_> = (0..threads).map(|k| { let (net, t, pool) = (&net, &t, &pool); sc.spawn(move || {
            let s = Search::new(net, t); let mut rng = Rng(777 + k as u64); let c0 = cpu(); let l0 = LEAVES.with(|c| c.get()); let mut moves = 0u64;
            for g in 0..8 { let mut b = pool[(k * 101 + g * 13) % pool.len()]; for _ in 0..200 { if max_exp(b) >= 15 { break; } let Some((x, _, _)) = s.choose(b, 3) else { break }; moves += 1; b = spawn(x, &mut rng); } }
            (cpu() - c0, LEAVES.with(|c| c.get()) - l0, moves) }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        let wall = w0.elapsed().as_secs_f64(); let ct: f64 = r.iter().map(|x| x.0).sum(); let lv: u64 = r.iter().map(|x| x.1).sum(); let mv: u64 = r.iter().map(|x| x.2).sum();
        println!("3-ply search, {threads} thread(s): {mv} moves, {:.0} leaves per move | {:.0} moves per CPU-second | {:.2} M leaves per CPU-second | {:.0} moves per second in total | wall {:.2} s", lv as f64 / mv as f64, mv as f64 / ct, lv as f64 / ct / 1e6, mv as f64 / wall, wall);
    }
}
