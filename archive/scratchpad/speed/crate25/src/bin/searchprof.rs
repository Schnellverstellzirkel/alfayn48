//! Cost profile of the search: time and CPU leaf evaluations per move at each depth, on boards from a bank.
//! searchprof WEIGHTS NET BANK N PLIES   (single thread, fresh cache per board). G2048_GPU=1 adds GPU leaf evaluation
//! and checks that every chosen move matches the CPU search.
use g2048::{board::*, gpuleaf::GpuLeaf, net::Net, search::{Search, LEAVES, PROF}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let bank: Vec<u64> = std::fs::read_to_string(&a[3]).unwrap().lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect();
    let n: usize = a[4].parse().unwrap();
    let gpu = if std::env::var("G2048_GPU").is_ok() { Some(GpuLeaf::start(&net, &a[2]).unwrap()) } else { None };
    for ply in a[5].split(',').map(|x| x.parse::<u32>().unwrap()) {
        let cpu = Search::new(&net, &t);
        let mut s = Search::new(&net, &t); s.gpu = gpu.as_ref();
        PROF.with(|p| p.set((0.0, 0.0, 0)));
        let (mut secs, mut leaves, mut same) = (0.0, 0u64, 0);
        for &b in bank.iter().take(n) {
            Search::clear_cache(); LEAVES.with(|c| c.set(0));
            let t0 = std::time::Instant::now(); let m = s.choose(b, ply); secs += t0.elapsed().as_secs_f64();
            leaves += LEAVES.with(|c| c.get());
            if gpu.is_some() { Search::clear_cache(); same += (cpu.choose(b, ply).map(|x| x.2) == m.map(|x| x.2)) as usize; }
        }
        let (tc, tg, ng) = PROF.with(|p| p.get()); let nf = n as f64;
        println!("  collect {:.2} ms, gpu wait {:.2} ms, {:.0} GPU leaves per move", 1e3 * tc / nf, 1e3 * tg / nf, ng as f64 / nf);
        println!("ply {ply}: {:.2} ms/move, {:.0} CPU leaves/move{}", 1e3 * secs / n as f64, leaves as f64 / n as f64,
                 if gpu.is_some() { format!(", same move {same}/{n}") } else { String::new() });
    }
}
