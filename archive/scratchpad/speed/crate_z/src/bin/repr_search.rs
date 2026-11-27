//! repr_search TABLE DUMP NET N PLY[,PLY...] (data agent 2026-11-24, round 4: search as the rule)
//! Reads the advised states of a repr_rule dump (16-byte records: board on the family frame, mask, legal, family, 0,
//! layer, empties), keeps the held-out ones (layer h % 20 == 10), takes every k-th of them so that N remain, and
//! counts how often the k-ply expectimax of the network (Search::choose, leaves = the network, no table) picks a move
//! outside the table's mask. TABLE (blku mask dir) gives the family frames, so the mask bits can be matched by afterstate.
use g2048::{blku::UMask, board::Tables, net::Net, search::Search};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let um = UMask::open(&a[1]); let raw = std::fs::read(&a[2]).unwrap();
    let (net, tb) = Net::load_from_sum(&a[3], "8x6", 31744); eprintln!("net tables {tb:?}");
    let n: usize = a[4].parse().unwrap(); let plies: Vec<u32> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    // a blku probe file (.txt: board, value, 4 move values on the turned board, turn): mask = moves within 2e-4 of the best,
    // family found by the table's locate on the turned board
    if a[2].ends_with(".txt") { let t = Tables::new(); let mut v: Vec<(u64, u8, [f32; 4], u64, usize)> = Vec::new();
        for l in std::str::from_utf8(&raw).unwrap().lines() { let x: Vec<&str> = l.split_whitespace().collect(); let b = u64::from_str_radix(x[0], 16).unwrap(); let s: usize = x[6].parse().unwrap();
            let q: Vec<f32> = (2..6).map(|i| x[i].parse().unwrap()).collect(); let best = q.iter().cloned().fold(f32::MIN, f32::max);
            let m: u8 = (0..4).filter(|&d| q[d] >= 0.0 && q[d] >= best - 2e-4).map(|d| 1u8 << d).sum(); let legal: u8 = (0..4).filter(|&d| q[d] >= 0.0).map(|d| 1u8 << d).sum();
            if m != legal { v.push((if s == 0 { b } else { g2048::blkt::fsym(b, s) }, m, [q[0], q[1], q[2], q[3]], b, s)); } }
        let step = (v.len() / n).max(1); let pick: Vec<_> = v.iter().step_by(step).take(n).copied().collect();
        // SEARCH_REAL=1: search the real board and map the move to the turned frame by its afterstate
        let real = std::env::var("SEARCH_REAL").map_or(false, |x| x == "1");
        for &p in &plies { let r: Vec<(usize, f64)> = pick.par_iter().map(|&(tb, m, q, b, sy)| { let s = Search::new(&net, &t); let best = q.iter().cloned().fold(f32::MIN, f32::max) as f64;
                let d = if real { let Some((x, _, _)) = s.choose(b, p) else { return (1, best) }; let xt = if sy == 0 { x } else { g2048::blkt::fsym(x, sy) };
                    match (0..4).find(|&d2| t.mv(tb, d2).0 == xt) { Some(d2) => d2, None => return (1, best) } }
                    else { let Some((_, _, d)) = s.choose(tb, p) else { return (1, best) }; d };
                (if m >> d & 1 == 1 { 0 } else { 1 }, best - q[d] as f64) }).collect();
            let miss: usize = r.iter().map(|x| x.0).sum(); let loss: f64 = r.iter().map(|x| x.1).sum::<f64>() / r.len() as f64;
            let big = r.iter().filter(|x| x.1 > 0.01).count();
            println!("probe boards, ply {p}: {miss} of {} advised boards outside the mask ({:.3}%), mean exact loss {:.5} per board, {} boards lose more than 0.01", pick.len(), 100.0 * miss as f64 / pick.len() as f64, loss, big); }
        return; }
    let recs: Vec<(u64, u8, usize, u16)> = raw.chunks_exact(16).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), r[8], r[10] as usize, u16::from_le_bytes(r[12..14].try_into().unwrap())))
        .filter(|x| x.3 % 20 == 10).collect();
    let step = (recs.len() / n).max(1); let pick: Vec<_> = recs.iter().step_by(step).take(n).copied().collect();
    let t = Tables::new();
    for &p in &plies {
        let t0 = std::time::Instant::now();
        let miss: usize = pick.par_iter().map(|&(bd, m, f, _)| { let s = Search::new(&net, &t);
            let Some((x, _, _)) = s.choose(bd, p) else { return 1 }; let fam = &um.t.fams[f];
            if (0..4).any(|d2| m >> d2 & 1 == 1 && unsafe { fam.x.mv(bd, d2).0 } == x) { 0 } else { 1 } }).sum();
        println!("ply {p}: {miss} of {} held-out advised states outside the mask ({:.3}%), {:.2} ms per state on {} threads",
            pick.len(), 100.0 * miss as f64 / pick.len() as f64, 1e3 * t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / pick.len() as f64, rayon::current_num_threads());
    }
}
