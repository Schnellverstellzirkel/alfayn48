//! gpuluck: the plain test of luck (`luck WEIGHTS NET GAMES SEED 3 [--pool FILE] --out FILE`, no other option) with the
//! last chance layer of the 3-ply search on the GPU (speed agent, 2026-11-17, SPEED.md "GPU for the network search").
//!   gpuluck WEIGHTS NET GAMES SEED 3 [--pool FILE] --out FILE [--chunk N]
//! SEED may be a list (3,4,5): the weights go to the GPU once and each seed is played in turn; the text SEED in the
//! name of --out is replaced by the seed (--out run_SEED.out), and one summary line is printed per seed.
//! The games of one chunk (N games, default 256) advance in lockstep on one CPU thread: one request to the GPU per move
//! of the chunk (src/fastgpu.rs, `batch3`). Every number is computed with the operations of luck in their order, so the
//! --out file must be the same bytes as luck's (compare with cmp; SPEED.md gives the check that was run).
//! Not for G2048_LEAFMIN, --cprob or any option of luck that changes the player.
use g2048::{board::*, fastgpu::{batch3, GpuNodes}, net::Net};
use rayon::prelude::*;
use std::io::Write;
const NB: usize = 33;
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
struct G { b: u64, rng: Rng, score: u64, moves: u64, la: [f64; NB], lr: [f64; NB], won: bool, live: bool }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let games: u64 = a[3].parse().unwrap(); let seeds: Vec<u64> = a[4].split(',').map(|x| x.parse().unwrap()).collect();
    assert!(seeds.len() == 1 || opt("--out").map_or(true, |f| f.contains("SEED")), "several seeds need SEED in the name of --out");
    assert!(a[5] == "3", "gpuluck plays 3-ply only"); assert!(std::env::var("G2048_LEAFMIN").is_err(), "gpuluck does not know G2048_LEAFMIN");
    for x in &a[6..] { assert!(!x.starts_with("--") || ["--pool", "--out", "--chunk"].contains(&x.as_str()), "gpuluck does not know {x}: use luck"); }
    let pool: Option<Vec<u64>> = opt("--pool").map(|f| std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    let chunk: usize = opt("--chunk").map_or(256, |x| x.parse().unwrap());
    // only the tables the games can read are loaded when every start board holds a 16384 and no 32768 (as luck --lazy)
    let lazy = pool.as_ref().map_or(false, |p| p[..games as usize].iter().all(|&b| max_exp(b) == 14));
    let net = if lazy { let ms = pool.as_ref().unwrap()[..games as usize].iter().map(|&b| g2048::net::tile_sum(b)).min().unwrap(); Net::load_from_sum(&a[1], &a[2], ms).0 } else { Net::load(&a[1], &a[2]) };
    let gpu = GpuNodes::start(&net, &a[2]).unwrap(); drop(net);   // the CPU needs no weight from here on
    let t = Tables::new();
    for &seed in &seeds { let t0 = std::time::Instant::now();
    let ids: Vec<u64> = (0..games).collect();
    let r: Vec<Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], u64)>> = ids.par_chunks(chunk).map(|gs| {
        let mut st: Vec<G> = gs.iter().map(|&g| { let (rng, b) = match &pool {
                Some(p) => (Rng(seed ^ ((g + 1) * 0x9E3779B97F4A7C15)), p[g as usize]),
                None => { let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let b = new_game(&mut rng); (rng, b) } };
            G { b, rng, score: 0, moves: 0, la: [0.0; NB], lr: [0.0; NB], won: false, live: true } }).collect();
        loop {
            for g in st.iter_mut() { if g.live && max_exp(g.b) >= 15 { g.won = true; g.live = false; } }
            let live: Vec<usize> = (0..st.len()).filter(|&k| st[k].live).collect(); if live.is_empty() { break; }
            let boards: Vec<u64> = live.iter().map(|&k| st[k].b).collect();
            let mv = batch3(&t, &gpu, &boards);
            for (m, &k) in mv.iter().zip(&live) { let g = &mut st[k];
                let Some(d) = m.best() else { g.live = false; continue };
                let (x, rr, q) = (m.x[d], m.r[d], m.sc[d]);
                g.score += rr as u64; g.moves += 1;
                let eu = (q - rr as f32) as f64;
                g.b = spawn(x, &mut g.rng);
                let u = m.state_v(d, g.b) as f64;
                let band = ((tsum(x) >> 10) as usize).min(NB - 1);
                g.la[band] += u - eu;
                if eu > 1.0 { g.lr[band] += u / eu - 1.0; } }
        }
        st.iter().map(|g| (g.won, max_exp(g.b) >= 14, g.moves, g.score, g.la, g.lr, tsum(g.b))).collect()
    }).collect();
    let r: Vec<_> = r.into_iter().flatten().collect();
    let n = games as f64; let w = r.iter().filter(|x| x.0).count() as f64; let p = w / n; let dt = t0.elapsed().as_secs_f64();
    println!("luck | {} | ply 3 | {} | {games} games | seed {seed} | 16384 {:.2}% | 32768 {:.2}% +- {:.2} (plain count) | {:.3} s per game per core (gpuluck: {:.1} s for the games, {:.0} moves per second, {} CPU threads and the GPU)",
        a[1], opt("--pool").map_or("from an empty board".to_string(), |f| format!("from {f}")), 100.0 * r.iter().filter(|x| x.1).count() as f64 / n, 100.0 * p, 100.0 * (p * (1.0 - p) / n).sqrt(),
        dt * rayon::current_num_threads() as f64 / n, dt, r.iter().map(|x| x.2).sum::<u64>() as f64 / dt, rayon::current_num_threads());
    if let Some(f) = opt("--out") { let f = f.replace("SEED", &seed.to_string());
        let mut o = std::io::BufWriter::new(std::fs::File::create(&f).unwrap());
        for x in &r {
            write!(o, "{} {} {} {}", x.0 as u8, x.1 as u8, x.2, x.3).unwrap();
            for v in x.4.iter().chain(x.5.iter()) { write!(o, " {v:.6e}").unwrap(); }
            writeln!(o, " {}", x.6).unwrap();
        }
    }
    }
}
