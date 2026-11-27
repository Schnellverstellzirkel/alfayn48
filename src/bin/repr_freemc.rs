//! repr_freemc POOL GAMES (data agent 2026-11-25): free play of the record's free12_2048 stage from given roots, by sampled games.
//! A root must hold the walls 16384 8192 4096 2048 (the 5th tile under 2048). From each root GAMES games are played with the f94
//! network (CLOS_NET and the f94 layout env) at FREE_PLY plies of search (1 = greedy). Real tile values are kept: distinct walls
//! cannot merge, so the real board is the record's wall board. The stage is won when a move makes a second 2048; no legal move loses.
//! Prints the stage win share, the moves to a win, and the decisions per game. FREE_KEYS=file writes one record per decision:
//! (u64 key, u32 game, u32 root), the key being the masked board (tiles of 2048 and above -> 15) at its least of the 8 turns, as the
//! record's full canonical mode stores it. CLOS_SAMPLE / CLOS_OFFSET pick the roots; FREE_SEED; FREE_CAP caps the moves of a game.
use g2048::{blkt::fsym, board::{spawn, Rng, Tables}, search::Search};
use rayon::prelude::*;
use std::io::Write;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn mask(b: u64) -> u64 { let mut m = b; for i in 0..16 { if (b >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m }
fn key(b: u64) -> u64 { let m = mask(b); (0..8).map(|s| fsym(m, s)).min().unwrap() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let games: usize = a[2].parse().unwrap();
    let env = |k: &str, d: u64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let ply = env("FREE_PLY", 1) as u32; let seed = env("FREE_SEED", 1); let cap = env("FREE_CAP", 4000) as usize;
    let (k, off) = (env("CLOS_SAMPLE", 1) as usize, env("CLOS_OFFSET", 0) as usize);
    let walls = |b: u64| { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 };
    let roots: Vec<u64> = pool.into_iter().skip(off).step_by(k).filter(|&b| walls(b)).collect();
    // the free12 boards have tile sums from 30720 up: load the tables of that band and the later ones
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", 30720).0;
    println!("{} roots, {games} games each, {ply}-ply f94; small sum of the roots: mean {:.1}", roots.len(), roots.iter().map(|&b| (tsum(b) - 30720) as f64).sum::<f64>() / roots.len() as f64);
    let t0 = std::time::Instant::now();
    let jobs: Vec<(usize, usize)> = (0..roots.len()).flat_map(|r| (0..games).map(move |g| (r, g))).collect();
    // per game: (won, moves, small sum at the end, keys)
    let res: Vec<(bool, usize, u64, Vec<u64>)> = jobs.par_iter().map(|&(r, g)| {
        let s = Search::new(&net, &t); let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((r as u64) << 24 | g as u64).wrapping_mul(0xd1b5_4a32_d192_ed03));
        for _ in 0..4 { rng.next(); }
        let mut b = roots[r]; let mut ks = Vec::with_capacity(1200);
        loop {
            if ks.len() >= cap { return (false, ks.len(), tsum(b) - 30720, ks); }
            let c = if ply <= 1 { (0..4).filter_map(|d| { let (x, rw) = t.mv(b, d); if x == b { None } else { Some((rw as f32 + net.v(x), x)) } }).max_by(|p, q| p.0.partial_cmp(&q.0).unwrap()).map(|p| p.1) }
                    else { s.choose(b, ply).map(|c| c.0) };
            let Some(x) = c else { return (false, ks.len(), tsum(b) - 30720, ks); };
            ks.push(key(b));
            if (0..16).filter(|&c| (x >> (4 * c)) & 15 == 11).count() >= 2 { return (true, ks.len(), tsum(x) - 30720, ks); }
            b = spawn(x, &mut rng);
        }
    }).collect();
    let n = res.len() as f64; let w = res.iter().filter(|x| x.0).count() as f64; let p = w / n;
    let mw = res.iter().filter(|x| x.0).map(|x| x.1 as f64).sum::<f64>() / w.max(1.0); let ml = res.iter().filter(|x| !x.0).map(|x| x.1 as f64).sum::<f64>() / (n - w).max(1.0);
    let sl = res.iter().filter(|x| !x.0).map(|x| x.2 as f64).sum::<f64>() / (n - w).max(1.0);
    let per_root: Vec<f64> = (0..roots.len()).map(|r| res[r * games..(r + 1) * games].iter().filter(|x| x.0).count() as f64 / games as f64).collect();
    let mr = per_root.iter().sum::<f64>() / per_root.len() as f64; let sd_root = (per_root.iter().map(|x| (x - mr) * (x - mr)).sum::<f64>() / per_root.len() as f64).sqrt();
    println!("stage won {:.4} +- {:.4} (games {}), {:.0} moves to a win, {:.0} moves to a loss (small sum at the loss {:.0}); spread of the root win share sd {:.3}; {:.0} s",
        p, (p * (1.0 - p) / n).sqrt(), n, mw, ml, sl, sd_root, t0.elapsed().as_secs_f64());
    let nd: usize = res.iter().map(|x| x.3.len()).sum(); println!("decisions {nd}, {:.0} a game", nd as f64 / n);
    if let Ok(f) = std::env::var("FREE_KEYS") { let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
        for (j, (_, _, _, ks)) in res.iter().enumerate() { let (r, g) = jobs[j]; for &x in ks { o.write_all(&x.to_le_bytes()).unwrap(); o.write_all(&(g as u32).to_le_bytes()).unwrap(); o.write_all(&(r as u32).to_le_bytes()).unwrap(); } } }
}
