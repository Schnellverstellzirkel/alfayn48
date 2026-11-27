//! sbench WEIGHTS POOL PLY MOVES THREADS[,THREADS...] [CHECK]: the fast search path against the first one.
//! First the check: on CHECK boards (default 2000) taken along greedy games from the pool, the scores of the four moves
//! at PLY must be the same bit for bit on both paths (cprob = 0). Then the speed of both paths, for each thread count:
//! every thread plays MOVES moves from each of 4 pool boards.
//! G2048_TTBITS and G2048_LCBITS set the table sizes of the fast path, G2048_SKIPOLD=1 skips the timing of the first path.
use g2048::{board::*, net::Net, search::{Search, LEAVES}};
#[repr(C)] struct Timespec { s: i64, ns: i64 }
extern "C" { fn clock_gettime(id: i32, t: *mut Timespec) -> i32; }
fn cpu() -> f64 { let mut t = Timespec { s: 0, ns: 0 }; unsafe { clock_gettime(3, &mut t); } t.s as f64 + t.ns as f64 * 1e-9 }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ply: u32 = a[3].parse().unwrap(); let moves: usize = a[4].parse().unwrap();
    let ths: Vec<usize> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    let ncheck: usize = a.get(6).map_or(2000, |x| x.parse().unwrap());
    let t = Tables::new(); let net = Net::load(&a[1], "8x6");
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    // boards for the check: every 7th position of greedy games
    let mut boards = Vec::new(); let mut rng = Rng(4242); let mut g = 0;
    while boards.len() < ncheck {
        let mut b = pool[(g * 53) % pool.len()]; g += 1; let mut k = 0;
        loop { if max_exp(b) >= 15 || boards.len() >= ncheck { break; } let s = Search::new(&net, &t); let Some((x, _, _)) = s.choose(b, 1) else { break };
            if k % 7 == 0 { boards.push(b); } k += 1; b = spawn(x, &mut rng); }
    }
    let nt = *ths.iter().max().unwrap();
    let bad: usize = std::thread::scope(|sc| { let hs: Vec<_> = (0..nt).map(|k| { let (net, t, boards) = (&net, &t, &boards); sc.spawn(move || {
        let mut f = Search::new(net, t); f.fast = true; let mut o = Search::new(net, t); o.fast = false; let mut bad = 0;
        for (i, &b) in boards.iter().enumerate() { if i % nt != k { continue; }
            let (x, y) = (f.scores(b, ply), o.scores(b, ply));
            if (0..4).any(|d| x[d].map(f32::to_bits) != y[d].map(f32::to_bits)) { bad += 1; if bad <= 3 { eprintln!("DIFFERENT at {b:016x}: fast {x:?} first {y:?}"); } }
            if f.choose(b, ply).map(|m| m.2) != o.choose(b, ply).map(|m| m.2) { bad += 1; } }
        bad }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).sum() });
    println!("check, {ply}-ply, {} boards: {bad} differences between the fast path and the first path", boards.len());
    let skip_old = std::env::var("G2048_SKIPOLD").is_ok();
    for &threads in &ths { for fast in [false, true] {
        if !fast && skip_old { continue; }
        let w0 = std::time::Instant::now();
        let r: Vec<(f64, u64, u64)> = std::thread::scope(|sc| { let hs: Vec<_> = (0..threads).map(|k| { let (net, t, pool) = (&net, &t, &pool); sc.spawn(move || {
            let mut s = Search::new(net, t); s.fast = fast; let mut rng = Rng(777 + k as u64); let c0 = cpu(); let l0 = LEAVES.with(|c| c.get()); let mut mv = 0u64;
            for g in 0..4 { let mut b = pool[(k * 101 + g * 13) % pool.len()]; for _ in 0..moves { if max_exp(b) >= 15 { break; } let Some((x, _, _)) = s.choose(b, ply) else { break }; mv += 1; b = spawn(x, &mut rng); } }
            (cpu() - c0, LEAVES.with(|c| c.get()) - l0, mv) }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        let wall = w0.elapsed().as_secs_f64(); let ct: f64 = r.iter().map(|x| x.0).sum(); let lv: u64 = r.iter().map(|x| x.1).sum(); let mv: u64 = r.iter().map(|x| x.2).sum();
        println!("{ply}-ply {} path, {threads:2} thread(s): {mv} moves, {:.0} evaluations per move | {:.0} moves per CPU-second | {:.0} moves per second in total | wall {:.2} s",
            if fast { "fast " } else { "first" }, lv as f64 / mv as f64, mv as f64 / ct, mv as f64 / wall, wall);
    } }
}
