//! tabbench TABLE LAYOUT POOL [--shapes NAMES] [--stages E,..] [--sums S,..] [--ahead K] [--pcut P] [--games G] [--seed S]
//!          [--stopsum T] [--dump FILE]
//! The cost of `TablePlayer::best` in the order of a game (speed agent, 2026-11-19): games from the boards of POOL, every
//! move is the small tables' best move, until the tile sum reaches T. Prints the time per call by tile sum and a
//! checksum of (board, move, value) over all the calls: two builds that print the same checksum made the same moves
//! with the same values. Built with `--features cnt` it counts leaves, band sums and cache answers (and is slower).
use g2048::board::*;
use g2048::fastplay::TablePlayer;
use rayon::prelude::*;
fn tsum(b: Board) -> u64 { (0..16).map(|i| (1u64 << ((b >> (4 * i)) & 15)) & !1).sum() }
const CUTS: [u64; 6] = [0, 16384, 20480, 23552, 26880, 28928];
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let names = opt("--shapes").unwrap_or("lines,squares,L,T,S".into());
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let sums: Vec<u64> = opt("--sums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let (tiles, pcut): (usize, f64) = (opt("--ahead").map_or(6, |x| x.parse().unwrap()), opt("--pcut").map_or(1e-2, |x| x.parse().unwrap()));
    let games: usize = opt("--games").map_or(8, |x| x.parse().unwrap()); let seed: u64 = opt("--seed").map_or(1, |x| x.parse().unwrap());
    let stop: u64 = opt("--stopsum").map_or(26880, |x| x.parse().unwrap());
    let tp = TablePlayer::load(&a[1], &names, &stages, &sums, &a[2]).unwrap_or_else(|e| panic!("{e}"));
    let boards: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    // --replay FILE: every thread asks the boards of FILE in order, whatever move comes out (the same work for builds whose values differ)
    let replay: Option<Vec<u64>> = opt("--replay").map(|f| std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    let every: usize = opt("--dumpevery").map_or(16, |x| x.parse().unwrap());
    let t = Tables::new(); let t0 = std::time::Instant::now();
    // per game: per band of tile sums (calls, seconds), checksum, counts, visited boards
    let r: Vec<([(u64, f64); 6], u64, [u64; 8], Vec<u64>, ([u64; 8], [u64; 8]), [[u64; 9]; 2])> = (0..games).into_par_iter().map(|g| {
        let mut b = boards[g % boards.len()]; let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (g as u64) << 32 ^ b);
        let (mut by, mut h, mut seen) = ([(0u64, 0f64); 6], 0xcbf2_9ce4_8422_2325u64, Vec::new());
        #[cfg(feature = "cnt")] { g2048::fastline::cnt::take(); g2048::fastline::cnt::forget(); g2048::fastline::cnt::shadow(); g2048::fastline::cnt::smemos(); }
        let mut ri = 0usize;
        loop { if let Some(rp) = &replay { if ri >= rp.len() { break; } b = rp[ri]; ri += 1; }
            let s = tsum(b); if s >= stop { break; }
            let t1 = std::time::Instant::now(); let Some((d, v)) = tp.best(b, tiles, pcut) else { break }; let dt = t1.elapsed().as_secs_f64();
            let k = CUTS.iter().rposition(|&x| s >= x).unwrap(); by[k].0 += 1; by[k].1 += dt; seen.push(b);
            for x in [b, d as u64, v.to_bits()] { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 29; }
            let (x, _) = t.mv(b, d); b = spawn(x, &mut rng); }
        #[cfg(feature = "cnt")] let c = g2048::fastline::cnt::take();
        #[cfg(not(feature = "cnt"))] let c = [0u64; 8];
        #[cfg(feature = "cnt")] let sh = g2048::fastline::cnt::shadow();
        #[cfg(not(feature = "cnt"))] let sh = ([0u64; 8], [0u64; 8]);
        #[cfg(feature = "cnt")] let sm = g2048::fastline::cnt::smemos();
        #[cfg(not(feature = "cnt"))] let sm = [[0u64; 9]; 2];
        (by, h, c, seen, sh, sm) }).collect();
    let wall = t0.elapsed().as_secs_f64(); let mut by = [(0u64, 0f64); 6]; let (mut h, mut c) = (0u64, [0u64; 8]);
    for x in &r { for k in 0..6 { by[k].0 += x.0[k].0; by[k].1 += x.0[k].1; } h = h.rotate_left(7) ^ x.1; for k in 0..8 { c[k] += x.2[k]; } }
    let (n, s): (u64, f64) = (by.iter().map(|x| x.0).sum(), by.iter().map(|x| x.1).sum());
    println!("tabbench | {} games on {} threads | {} tiles ahead, cut at {} | {} calls, {:.3} ms per call, {:.1} CPU s per game | {} | checksum {:016x} | {:.1} s wall", games, rayon::current_num_threads(), tiles, pcut, n, 1e3 * s / n.max(1) as f64, s / games as f64,
        (0..6).filter(|&k| by[k].0 > 0).map(|k| format!("from {}: {} calls, {:.3} ms", CUTS[k], by[k].0, 1e3 * by[k].1 / by[k].0 as f64)).collect::<Vec<_>>().join(" | "), h, wall);
    if cfg!(feature = "cnt") { let m = n.max(1) as f64; let pc = g2048::fastline::pcut_counts();
        println!("tabbench | per call: {:.0} nodes expanded, {:.0} answered by the tree table, {:.0} leaves asked, {:.0} cut at their score | {:.0} leaves computed, {:.0} values computed | {:.0} band probes, {:.0} band sums computed ({:.0} of them for a band computed before in the game) | board table: {:.0} answers, {:.0} computed ({:.0} of them computed before in the game)",
            pc[1] as f64 / m, pc[2] as f64 / m, pc[3] as f64 / m, pc[4] as f64 / m, c[6] as f64 / m, c[7] as f64 / m, c[0] as f64 / m, c[1] as f64 / m, c[2] as f64 / m, c[3] as f64 / m, c[4] as f64 / m, c[5] as f64 / m); }
    if cfg!(feature = "cnt") { let m = n.max(1) as f64; let (mut sb, mut sv) = ([0u64; 8], [0u64; 8]); for x in &r { for i in 0..8 { sb[i] += x.4 .0[i]; sv[i] += x.4 .1[i]; } }
        println!("tabbench | band sums computed per call with a table of 2^16, 2^17, ..: {} | board values computed per call with a table of 2^12, 2^13, ..: {}", sb.iter().map(|&x| format!("{:.0}", x as f64 / m)).collect::<Vec<_>>().join(" "), sv.iter().map(|&x| format!("{:.0}", x as f64 / m)).collect::<Vec<_>>().join(" ")); }
    if cfg!(feature = "cnt") { let m = n.max(1) as f64; let mut sm = [[0u64; 9]; 2]; for x in &r { for w in 0..2 { for i in 0..9 { sm[w][i] += x.5[w][i]; } } }
        for w in 0..2 { println!("tabbench | {} per call: {:.0} asked; computed with a memo of 2^12, 2^13, ..: {}", ["leaves", "scores"][w], sm[w][8] as f64 / m, sm[w][..8].iter().map(|&x| format!("{:.0}", x as f64 / m)).collect::<Vec<_>>().join(" ")); } }
    if let Some(f) = opt("--dump") { let mut o = Vec::new(); for x in &r { for (i, b) in x.3.iter().enumerate() { if i % every == 0 { o.extend_from_slice(&b.to_le_bytes()); } } } std::fs::write(f, o).unwrap(); }
}
