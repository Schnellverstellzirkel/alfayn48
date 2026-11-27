//! gpulabel WEIGHTS ARCH BOARDS OUT --ply D [--cprob P] [--moves] [--first N] [--chunk N] [--gpuflight K] [--check N]
//! Labels from the big network for a file of boards, computed on the GPU (speed agent, 2026-11-18).
//!   BOARDS: boards to move, u64 little endian each (a dump of rails --dumpboards, a pool, a trace).
//!   OUT: for every board, in order, f32 little endian: the search value of the board at depth D, that is the best over
//!        its legal moves of `Search::scores(board, D)` (reward of the move + value of the afterstate D - 1 chance layers
//!        deep); 0 for a board without a legal move. With --moves: five f32 per board, the value and then the score of
//!        each move in the order left, right, up, down (NaN for a move that is not legal).
//!   --ply 3: the plain 3-ply search, in batches (`fastgpu::batch3`): the bits of `Search::scores` on the CPU.
//!   --ply 4 and more: the search of luck with the games in flight (`fastgpu::GS`; --gpuflight K boards in flight, default
//!        512). With --cprob P the search is pruned by path probability with the reproducible rule; the bits of the CPU
//!        search with the same P. Without --cprob the full search (slow from 5-ply on).
//!   --first N: only the first N boards. --chunk N: boards per request at 3-ply (default 2048) or per block in flight (16).
//!   --check N: the first N boards are also searched on the CPU (`Search::scores` with the same depth and P) and every
//!        score must be the same f32 bits; prints the count of differences and stops with an error if there is one.
//! WEIGHTS ARCH: as for luck (the network f94: $M/nets/j11_ema_f94.bin 8x6).
use g2048::{board::*, fastgpu::{batch3, par_games, Flight, GpuNodes, GS}, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone()); let flag = |k: &str| a.iter().any(|x| x == k);
    let ply: u32 = opt("--ply").expect("--ply D").parse().unwrap(); assert!(ply >= 3, "--ply 3 or more");
    let cprob: f32 = opt("--cprob").map_or(0.0, |v| v.parse().unwrap()); assert!(ply > 3 || cprob == 0.0, "--ply 3 is the plain search: no --cprob");
    let moves = flag("--moves"); let check: usize = opt("--check").map_or(0, |x| x.parse().unwrap());
    let mut boards: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    if let Some(n) = opt("--first") { boards.truncate(n.parse().unwrap()); }
    let n = boards.len(); let t = Tables::new(); let t0 = std::time::Instant::now();
    let net = Net::load(&a[1], &a[2]); let tload = t0.elapsed().as_secs_f64();
    let t1 = std::time::Instant::now();
    let scores: Vec<[Option<f32>; 4]> = if ply == 3 {
        let gpu = GpuNodes::start_folded(&net, &a[2], net.fsh()).unwrap(); let chunk: usize = opt("--chunk").map_or(2048, |x| x.parse().unwrap());
        boards.par_chunks(chunk).flat_map_iter(|bs| batch3(&t, &gpu, bs).into_iter().map(|m| { let mut o = [None; 4]; for d in 0..4 { if m.ok[d] { o[d] = Some(m.sc[d]); } } o }).collect::<Vec<_>>()).collect()
    } else {
        g2048::fastgpu::flight_pool();
        let fl = Flight::from_args_folded(&net, &a[2], net.fsh()).expect("--ply 4 and more: give --gpuflight K (boards in flight, for example 512)");
        let block: usize = opt("--chunk").map_or(16, |x| x.parse().unwrap()); let nb = (n + block - 1) / block;
        let r = par_games(nb as u64, Some(fl), |g| { let mut s = Search::new(&net, &t); s.cprob = cprob; let gs = GS::new(s, Some(fl));
            boards[g as usize * block..((g as usize + 1) * block).min(n)].iter().map(|&b| gs.scores(b, ply)).collect::<Vec<_>>() });
        eprintln!("gpulabel | {}", fl.report());
        r.into_iter().flatten().collect()
    };
    let dt = t1.elapsed().as_secs_f64();
    let value = |s: &[Option<f32>; 4]| -> f32 { let mut b: Option<f32> = None; for d in 0..4 { if let Some(v) = s[d] { if b.map_or(true, |x| v > x) { b = Some(v); } } } b.unwrap_or(0.0) };
    let mut out: Vec<u8> = Vec::with_capacity(n * if moves { 20 } else { 4 });
    for s in &scores { out.extend_from_slice(&value(s).to_le_bytes()); if moves { for d in 0..4 { out.extend_from_slice(&s[d].unwrap_or(f32::NAN).to_le_bytes()); } } }
    std::fs::write(&a[4], &out).unwrap();
    let dead = scores.iter().filter(|s| s.iter().all(|x| x.is_none())).count();
    println!("gpulabel | {} | {} boards of {} | {}-ply{} | {:.1} s ({:.0} boards per second; {:.0} s to load the network) | {} f32 per board in {} | {} boards without a legal move",
        a[1], n, a[3], ply, if cprob > 0.0 { format!(", pruned at {cprob}") } else { String::new() }, dt, n as f64 / dt, tload, if moves { 5 } else { 1 }, a[4], dead);
    if check > 0 { let m = check.min(n); let t2 = std::time::Instant::now();
        let cpu: Vec<[Option<f32>; 4]> = boards[..m].par_iter().map(|&b| { let mut s = Search::new(&net, &t); s.cprob = cprob; s.scores(b, ply) }).collect();
        let bad = (0..m).filter(|&i| (0..4).any(|d| cpu[i][d].map(|x| x.to_bits()) != scores[i][d].map(|x| x.to_bits()))).count();
        let tc = t2.elapsed().as_secs_f64();
        println!("gpulabel | check against the CPU search on the first {} boards: {} boards differ | CPU: {:.1} s on {} threads ({:.0} boards per second)", m, bad, tc, rayon::current_num_threads(), m as f64 / tc);
        if let Some(i) = (0..m).find(|&i| (0..4).any(|d| cpu[i][d].map(|x| x.to_bits()) != scores[i][d].map(|x| x.to_bits()))) { println!("gpulabel | first difference: board {:016x}: CPU {:?}, GPU {:?}", boards[i], cpu[i], scores[i]); std::process::exit(1); }
        println!("ALL SAME"); }
}
