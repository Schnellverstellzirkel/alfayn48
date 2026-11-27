//! playbench TABLE LAYOUT BOARDS [--shapes NAMES] [--stages E,..] [--sums S,..] [--ahead K] [--pcut P] [--first N] [--print N]
//! The cost of one call of `g2048::fastplay::TablePlayer::value_ahead` (all the legal moves of a board) on the boards of
//! BOARDS (u64 each), and an example of the call (speed agent, 2026-11-18). Every board is asked once, in the order of
//! the file, on every thread of the pool (boards that do not follow each other: the caches help inside a call only).
//! --print N: the values of the first N boards, as `rails --eval HEX` prints them, for runs/speed_check_fastplay.sh.
use g2048::fastplay::TablePlayer;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let names = opt("--shapes").unwrap_or("lines,squares,L,T,S".into());
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let sums: Vec<u64> = opt("--sums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let (tiles, pcut): (usize, f64) = (opt("--ahead").map_or(6, |x| x.parse().unwrap()), opt("--pcut").map_or(1e-2, |x| x.parse().unwrap()));
    let tp = TablePlayer::load(&a[1], &names, &stages, &sums, &a[2]).unwrap_or_else(|e| panic!("{e}"));
    let mut boards: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    if let Some(n) = opt("--first") { boards.truncate(n.parse().unwrap()); }
    if let Some(n) = opt("--print") { let names = ["left", "right", "up", "down"];
        for &b in boards.iter().take(n.parse().unwrap()) { let v = tp.value_ahead(b, tiles, pcut);
            println!("{:016x} {} | chosen {}", b, (0..4).filter_map(|d| v[d].map(|x| format!("{} {:.1}", names[d], x))).collect::<Vec<_>>().join(" "), tp.best(b, tiles, pcut).map_or("none", |e| names[e.0])); }
        return; }
    let t0 = std::time::Instant::now();
    let mut ms: Vec<f64> = boards.par_iter().map(|&b| { let t = std::time::Instant::now(); std::hint::black_box(tp.value_ahead(b, tiles, pcut)); t.elapsed().as_secs_f64() * 1e3 }).collect();
    let wall = t0.elapsed().as_secs_f64(); ms.sort_by(|x, y| x.partial_cmp(y).unwrap()); let n = ms.len(); let q = |f: f64| ms[((n - 1) as f64 * f) as usize];
    println!("playbench | {} boards | {} tiles ahead, cut at {} | per call (all the moves of a board), on {} threads: mean {:.3} ms, median {:.3}, 90% under {:.3}, 99% under {:.3}, largest {:.1} | {:.1} s wall",
        n, tiles, pcut, rayon::current_num_threads(), ms.iter().sum::<f64>() / n as f64, q(0.5), q(0.9), q(0.99), ms[n - 1], wall);
}
