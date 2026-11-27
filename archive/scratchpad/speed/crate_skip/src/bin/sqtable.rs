//! Exact table of the squeeze game (src/sq.rs, MATH.md Theorem 6).
//! sqtable G check                     probability mode: solve, then play the table policy and compare (small G)
//! sqtable G prob OUT                  probability mode: solve and write OUT (f32 per state, G^10 states)
//! sqtable TOP score WEIGHTS NET OUT   score mode: locked tiles 2^TOP .. 2^(TOP-5), exits valued by the network
use g2048::{board::*, net::Net, sq::*};
use rayon::prelude::*;
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let x: u64 = a[1].parse().unwrap(); let t = Tables::new();
    let net = if a[2] == "score" { Some(Net::load(&a[3], &a[4])) } else { None };
    let top = if net.is_some() { x } else { x + 5 };
    let n = ((top - 5) as usize).pow(10);
    let mut store = vec![0.0f32; n];
    let sq = Sq::new(top, store.as_mut_ptr(), &t, net.as_ref());
    let t0 = std::time::Instant::now();
    sq.solve();
    println!("G = {}: {n} states, solved in {:.0} s", sq.g, t0.elapsed().as_secs_f64());
    for e in 1..=2usize { print!("one {} alone, by free cell:", 1 << e); for k in 0..10 { print!(" {:.4}", sq.tab.get(e * sq.pw[k])); } println!(); }
    let start: f64 = (0..10).map(|k| 0.9 * sq.tab.get(sq.pw[k]) as f64 + 0.1 * sq.tab.get(2 * sq.pw[k]) as f64).sum::<f64>() / 10.0;
    println!("value from an empty free region (one random spawn): {start:.5}");
    if a[2] == "check" {
        let games = 400_000u64;
        let wins: u64 = (0..games).into_par_iter().map(|gi| { let mut rng = Rng(0x1234_5678 ^ (gi * 0x9E3779B97F4A7C15)); let mut b = spawn_free(sq.block, &mut rng);
            loop { let (_, d, ins) = sq.best(b); if d == 4 { return 0; } if !ins { return 1; } b = spawn_free(sq.t.mv(b, d).0, &mut rng); } }).sum();
        let p = wins as f64 / games as f64;
        println!("table policy played {games} times from an empty free region: win rate {:.5} (se {:.5}), table {start:.5}", p, (p * (1.0 - p) / games as f64).sqrt());
    } else {
        let out = a.last().unwrap();
        let bytes = unsafe { std::slice::from_raw_parts(store.as_ptr() as *const u8, n * 4) };
        let mut f = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(out).unwrap()); f.write_all(bytes).unwrap(); f.flush().unwrap();
        println!("wrote {out}");
    }
}
/// real spawn rule with exact 0.9 / 0.1 (the locked cells are full, so the empty cells are free cells)
fn spawn_free(b: u64, rng: &mut Rng) -> u64 {
    let e: Vec<usize> = FREE.iter().copied().filter(|&c| (b >> (4 * c)) & 0xF == 0).collect();
    let c = e[rng.below(e.len() as u32) as usize]; let tile = if rng.below(10) == 0 { 2u64 } else { 1 };
    b | (tile << (4 * c))
}
