// loadbench DIR... (speed agent, 2026-11-20): the start-up of the whole player's exact tables (UMask::open), one after the other
// as src/bin/luck.rs opens them, then all at once on threads; times only (each open is a pure function of its files)
use std::time::Instant;
fn main() {
    let dirs: Vec<String> = std::env::args().skip(1).collect();
    for round in 0..2 {
        let t = Instant::now(); let mut each = vec![];
        for d in &dirs { let t1 = Instant::now(); let m = g2048::blku::UMask::open(d); each.push(format!("{} {:.2}", d.rsplit('/').next().unwrap(), t1.elapsed().as_secs_f64())); drop(m); }
        println!("round {round}, one after the other: {:.2} s ({})", t.elapsed().as_secs_f64(), each.join(", "));
        let t = Instant::now();
        let ms: Vec<g2048::blku::UMask> = std::thread::scope(|s| { let hs: Vec<_> = dirs.iter().map(|d| s.spawn(move || g2048::blku::UMask::open(d))).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        println!("round {round}, all at once on {} threads: {:.2} s", dirs.len(), t.elapsed().as_secs_f64()); drop(ms);
    }
}
