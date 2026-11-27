//! p1play: real games at 1-ply from the start boards of POOL, for paired comparisons of two pickers.
//!   p1play WEIGHTS MODE POOL GAMES SEED OUT   MODE: score (pick by reward + value), prob (pick by value alone)
//!   p1play pair A.out B.out                   paired difference B - A of two runs with the same POOL, GAMES and SEED
//!   p1play check WEIGHTS DATA                 load WEIGHTS with Net::load (set G2048_LOADFROM) and compare its values
//!                                             with the targets of the first records of an envit afterstate file
//! Game g starts from board g mod (number of boards) with the random numbers of (SEED, g): the k-th new tile of
//! game g uses the same random number in every run. A move that makes the 32768 wins at once. OUT: one byte per
//! game (1 = win). Set the table rule (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP) and G2048_LOADFROM = smallest tile
//! sum of the boards: the tables of the later bands are read, without table 1 (boards with a 32768 are never valued).
use g2048::board::{max_exp, spawn, Rng, Tables};
use g2048::net::{load_f32_tables, Net};
use rayon::prelude::*;

const TL: usize = 8 << 24;

fn play(t: &Tables, net: &Net, prob: bool, b0: u64, rng: &mut Rng) -> (u8, u32) {
    let (mut b, mut moves) = (b0, 0u32);
    loop {
        let (mut best, mut ba) = (f32::NEG_INFINITY, 0u64);
        for d in 0..4 {
            let (a, r) = t.mv(b, d); if a == b { continue; }
            if max_exp(a) == 15 { return (1, moves); }
            let s = if prob { net.v(a) } else { r as f32 + net.v(a) };
            if s > best { best = s; ba = a; }
        }
        if best == f32::NEG_INFINITY { return (0, moves); }
        b = spawn(ba, rng); moves += 1;
    }
}

fn read_recs(path: &str, n: usize) -> Vec<(u64, f32)> {
    use std::io::Read;
    let mut buf = vec![0u8; 20 * n]; let mut f = std::fs::File::open(path).unwrap(); let mut got = 0;
    while got < buf.len() { let k = f.read(&mut buf[got..]).unwrap(); if k == 0 { break; } got += k; }
    buf[..got].chunks_exact(20).map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), f32::from_le_bytes(c[8..12].try_into().unwrap()))).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "pair" {
        let (x, y) = (std::fs::read(&a[2]).unwrap(), std::fs::read(&a[3]).unwrap()); assert_eq!(x.len(), y.len(), "the two runs must have the same number of games");
        let n = x.len() as f64; let (mut sa, mut sb, mut ab, mut ba) = (0f64, 0f64, 0f64, 0f64);
        for (&p, &q) in x.iter().zip(&y) { sa += p as f64; sb += q as f64; if p > q { ab += 1.0; } if q > p { ba += 1.0; } }
        let d = (ba - ab) / n; let var = (ba + ab) / n - d * d; let se = (var / n).sqrt();
        let se1 = |p: f64| (p * (1.0 - p) / n).sqrt();
        println!("games {} | A {:.4} +- {:.4} | B {:.4} +- {:.4} | B - A {:+.4} +- {:.4} ({:+.1} sd) | A wins alone {} | B wins alone {}",
            n, sa / n, se1(sa / n), sb / n, se1(sb / n), d, se, d / se.max(1e-12), ab, ba);
        return;
    }
    if a[1] == "check" {
        let net = Net::load(&a[2], "8x6"); let recs = read_recs(&a[3], 200_000);
        let sse: f64 = recs.iter().map(|&(af, v)| ((net.v(af) - v) as f64).powi(2)).sum();
        println!("Net::load accepted {} ({} tables) | rmse against the targets of the first {} records: {:.4}", a[2], net.stages, recs.len(), (sse / recs.len() as f64).sqrt());
        return;
    }
    let prob = match a[2].as_str() { "prob" => true, "score" => false, _ => panic!("MODE is score or prob") };
    let boards: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let games: u64 = a[4].parse::<f64>().unwrap() as u64; let seed: u64 = a[5].parse().unwrap();
    let stages = std::fs::metadata(&a[1]).expect("weights").len() as usize / 4 / TL;
    let ms: u64 = std::env::var("G2048_LOADFROM").expect("set G2048_LOADFROM").parse().unwrap();
    let tabs: Vec<usize> = Net::tables_from_sum(stages, ms).into_iter().filter(|&t| t != 1).collect();
    let net = Net::from_weights(load_f32_tables(&a[1], TL, &tabs), "8x6"); let t = Tables::new(); let t0 = std::time::Instant::now();
    let res: Vec<(u8, u32)> = (0..games).into_par_iter().map(|g| {
        let mut rng = Rng(seed.wrapping_mul(0xD1B54A32D192ED03) ^ g.wrapping_mul(0x9E3779B97F4A7C15)); rng.next();
        play(&t, &net, prob, boards[(g % boards.len() as u64) as usize], &mut rng) }).collect();
    let n = games as f64; let w: f64 = res.iter().map(|x| x.0 as f64).sum(); let p = w / n;
    let mv: f64 = res.iter().map(|x| x.1 as f64).sum::<f64>() / n;
    println!("{} mode {} | tables {:?} | games {} seed {} | win rate {:.4} +- {:.4} | moves per game {:.1} | {:.0} s", a[1], a[2], tabs, games, seed, p, (p * (1.0 - p) / n).sqrt(), mv, t0.elapsed().as_secs_f64());
    let per: Vec<String> = (0..boards.len()).map(|k| { let (mut s, mut c) = (0f64, 0f64); for (g, x) in res.iter().enumerate() { if g % boards.len() == k { s += x.0 as f64; c += 1.0; } } format!("{:.3}", s / c.max(1.0)) }).collect();
    println!("per start board: {}", per.join(" "));
    std::fs::write(&a[6], res.iter().map(|x| x.0).collect::<Vec<u8>>()).unwrap();
}
