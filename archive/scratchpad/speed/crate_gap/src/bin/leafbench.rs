//! leafbench: the leaf evaluation of the network alone, by page size and by the number of boards whose weights are
//! prefetched together (speed agent, 2026-11-17).
//!   leafbench WEIGHTS NET POOL BOARDS REPEAT     (environment of the network set; G2048_HUGE=0 for small pages)
//! The leaves are real ones: for the first boards of the pool, every afterstate three plies down (move, new tile,
//! move, new tile, move), without duplicates inside one chance node, in the order the search meets them.
//! Each chunk size evaluates the same list with the code of Net::v_batch_k (index, prefetch, then the sums) and
//! must give the same values bit for bit as Net::v.
use g2048::{board::*, net::{idx8, syms, Net}};
use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
fn anon_huge_mb() -> u64 { std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|s| s.lines().find(|l| l.starts_with("AnonHugePages")).and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()))).unwrap_or(0) / 1024 }
#[inline(never)] fn batch(net: &Net, xs: &[u64], out: &mut [f32], chunk: usize, idx: &mut [u32]) {
    let w = net.w.as_ptr(); let ip = idx.as_mut_ptr();
    for (cx, co) in xs.chunks(chunk).zip(out.chunks_mut(chunk)) { let mut j = 0;
        for &b in cx { let base = net.stage_base(b);
            for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let i = base + ((p << 24) | i8[p]); unsafe { *ip.add(j) = i as u32; _mm_prefetch(w.add(i) as *const i8, _MM_HINT_T0); } j += 1; } } }
        for (k, o) in co.iter_mut().enumerate() { let mut v = 0.0f32; for q in 0..64 { v += unsafe { *w.add(*ip.add(64 * k + q) as usize) }; } *o = v; } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (nb, rep): (usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let ms = pool[..nb].iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap();
    let (net, _) = Net::load_from_sum(&a[1], &a[2], ms); assert!(net.fast8);
    let tb = Tables::new(); let mut leaves: Vec<u64> = Vec::new();
    for &b in &pool[..nb] { for d in 0..4 { let (x, _) = tb.mv(b, d); if x == b { continue; }
        for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for t in [1u64, 2] { let s = x | t << (4 * i);
            for d2 in 0..4 { let (x2, _) = tb.mv(s, d2); if x2 == s { continue; } let n0 = leaves.len();
                for i2 in 0..16 { if (x2 >> (4 * i2)) & 0xF != 0 { continue; } for t2 in [1u64, 2] { let s2 = x2 | t2 << (4 * i2);
                    for d3 in 0..4 { let (x3, _) = tb.mv(s2, d3); if x3 != s2 && !leaves[n0..].contains(&x3) { leaves.push(x3); } } } } } } } } }
    let threads = rayon::current_num_threads(); let n = leaves.len();
    let reference: Vec<f32> = leaves.iter().map(|&x| net.v(x)).collect();
    println!("leafbench: {n} leaves of {nb} boards, {} MiB of the network on huge pages, {threads} threads", anon_huge_mb());
    for chunk in [1usize, 2, 4, 8, 16, 32, 64] {
        let t = std::time::Instant::now();
        let bad: usize = std::thread::scope(|sc| { let hs: Vec<_> = (0..threads).map(|th| { let (net, leaves, reference) = (&net, &leaves, &reference);
            sc.spawn(move || { let mut idx = vec![0u32; 64 * 64]; let mut out = vec![0f32; n]; let mut bad = 0;
                // each thread walks the list from its own starting point, so the threads do not read the same weights at the same time
                let off = (n / threads) * th / 64 * 64; let (l2, r2): (Vec<u64>, Vec<f32>) = (leaves[off..].iter().chain(&leaves[..off]).copied().collect(), reference[off..].iter().chain(&reference[..off]).copied().collect());
                for _ in 0..rep { batch(net, &l2, &mut out, chunk, &mut idx); bad += out.iter().zip(&r2).filter(|(x, y)| x.to_bits() != y.to_bits()).count(); }
                bad }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).sum() });
        let dt = t.elapsed().as_secs_f64();
        println!("   {chunk:2} boards per prefetch group: {:6.1} ns per leaf per thread, {:5.2} M leaves per second in all, {bad} values differ from Net::v", dt * 1e9 / (n * rep) as f64, (n * rep * threads) as f64 / dt / 1e6);
    }
}
