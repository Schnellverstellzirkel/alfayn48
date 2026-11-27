//! leaftune NET OUT PLY CPROB LO TRACE... (architecture agent, 2026-11-23, THEORY 9.72's rule for the curvature a of G2048_LEAFA): for every
//! board to move with tile sum LO or more in the --trace --tracex files (b0 x0 b1 x1 ... b_last 0 per game), the f94 search value at PLY
//! plies (G2048_LEAFA/LEAFC/LEAFLO act on the leaves; one a per process), the points the game really made from that board to its end,
//! and whether the game won (a 32768 on its last board). Text lines "sum U R W".
use g2048::board::Tables;
use g2048::net::Net;
use g2048::search::Search;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6");
    let t = Tables::new();
    let (ply, cp, lo): (u32, f32, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap());
    let mut roots: Vec<(u64, u64, f64, u8)> = Vec::new();   // board, sum, realized points, win
    for f in &a[6..] {
        let w: Vec<u64> = std::fs::read(f).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut i = 0;
        while i < w.len() {
            let mut j = i; while j < w.len() && w[j] != 0 { j += 1; }
            let g = &w[i..j]; i = j + 1;
            if g.len() < 3 { continue; }
            let last = if g.len() % 2 == 1 { g[g.len() - 1] } else { g[g.len() - 2] };
            let won = (0..16).any(|k| (last >> (4 * k)) & 15 >= 15) as u8;
            let n = g.len() / 2;
            let mut rew = vec![0f64; n];
            for m in 0..n { let (b, x) = (g[2 * m], g[2 * m + 1]); rew[m] = (0..4).map(|d| t.mv(b, d)).find(|&(y, _)| y == x).map_or(0.0, |(_, r)| r as f64); }
            let mut fut = 0.0; let mut futv = vec![0f64; n];
            for m in (0..n).rev() { fut += rew[m]; futv[m] = fut; }
            for m in 0..n { let b = g[2 * m]; let s = g2048::net::tile_sum(b); if s >= lo && s < 32768 { roots.push((b, s, futv[m], won)); } }
        }
    }
    let t0 = std::time::Instant::now();
    let out: Vec<String> = roots.par_iter().map(|&(b, s, r, w)| {
        let mut sr = Search::new(&net, &t); sr.cprob = cp;
        let u = sr.state_v(b, ply, ply - 1).unwrap_or(f32::NAN);
        format!("{s} {u} {r} {w}")
    }).collect();
    std::fs::write(&a[2], out.join("\n") + "\n").unwrap();
    eprintln!("leaftune: {} roots, {:.1} s", roots.len(), t0.elapsed().as_secs_f64());
}
