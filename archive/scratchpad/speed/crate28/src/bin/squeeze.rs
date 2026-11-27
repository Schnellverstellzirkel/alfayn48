//! Census of the boards on which games die with 16384 on the board (MATH.md, "Where our games die").
//! For each such game it looks at the board LAG moves before the death and reports:
//! - the chain: the longest run of the largest tiles that are all different (frozen until the rest builds its smallest tile T)
//! - the free cells m = 16 - chain length, and the size of the small game (log2 T values per free cell)
//! - the layout: how many chain tiles sit on the snake path from a corner, and whether the top 4 fill one edge line
//! squeeze WEIGHTS NET GAMES SEED PLY
use g2048::{board::*, net::{Net, syms}, search::Search};
use rayon::prelude::*;
fn half(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 0xF; if e == 0 { 0 } else { 1u64 << (e - 1) } }).sum() }
const CPS: [f64; 4] = [0.5, 0.75, 0.9, 0.97];
const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
/// (chain length, exponent of the smallest chain tile, snake prefix, top 4 on one edge line, adjacency prefix)
fn chain(b: u64) -> (usize, u32, usize, bool, usize) {
    let mut ex: Vec<u32> = (0..16).map(|i| ((b >> (4 * i)) & 0xF) as u32).filter(|&e| e > 0).collect();
    ex.sort_by(|a, b| b.cmp(a));
    let mut l = 0; while l < ex.len() && (l + 1 == ex.len() || ex[l] != ex[l + 1]) && (l == 0 || ex[l] != ex[l - 1]) { l += 1; }
    if l == 0 { return (0, 0, 0, false, 0); }
    let mut snake = 0; let mut edge = false; let mut adj = 0;
    for y in syms(b) {
        let cell = |e: u32| (0..16).find(|&i| ((y >> (4 * i)) & 0xF) as u32 == e).unwrap();
        let mut s = 0; while s < l && cell(ex[s]) == SNAKE[s] { s += 1; }
        snake = snake.max(s);
        if l >= 4 { let mut c: Vec<usize> = (0..4).map(|i| cell(ex[i])).collect(); c.sort(); if c == [0, 1, 2, 3] { edge = true; } }
        let mut a = 1; while a < l { let (p, q) = (cell(ex[a - 1]), cell(ex[a])); let d = (p / 4).abs_diff(q / 4) + (p % 4).abs_diff(q % 4); if d != 1 { break; } a += 1; }
        adj = adj.max(a);
    }
    (l, ex[l - 1], snake, edge, adj)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap();
    let lags = [0usize, 10, 30, 100, 300];
    // per game: reached 32768?, and the boards LAG moves before the end
    let res: Vec<(bool, u32, Vec<u64>, [u64; 4])> = (0..games).into_par_iter().map(|g| {
        Search::clear_cache();
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut hist: Vec<u64> = vec![b];
        let mut won = false; let mut cp = [0u64; 4];
        while let Some((x, _, _)) = s.choose(b, ply) {
            if max_exp(x) >= 15 { won = true; break; }
            b = spawn(x, &mut rng); hist.push(b);
            if max_exp(b) == 14 { let f = (half(b) as f64 - 8192.0) / 8192.0; for (i, c) in CPS.iter().enumerate() { if cp[i] == 0 && f >= *c { cp[i] = b; } } }
        }
        let n = hist.len();
        (won, max_exp(b), lags.iter().map(|&l| hist[n - 1 - l.min(n - 1)]).collect(), cp)
    }).collect();
    // does the layout at a fixed point of the band predict the outcome?
    for (i, c) in CPS.iter().enumerate() {
        let at: Vec<(bool, (usize, u32, usize, bool, usize))> = res.iter().filter(|r| r.3[i] != 0).map(|r| (r.0, chain(r.3[i]))).collect();
        let pw = |f: &dyn Fn(&(usize, u32, usize, bool, usize)) -> bool| { let v: Vec<&(bool, (usize, u32, usize, bool, usize))> = at.iter().filter(|r| f(&r.1)).collect(); format!("{:.0}% of {}", v.iter().filter(|r| r.0).count() as f64 / v.len().max(1) as f64 * 100.0, v.len()) };
        println!("at {:.0}% of the 16384 band ({} games): P(32768) all {} | top 4 on an edge line {} | not {} | snake prefix >= 5: {} | >= 6: {} | >= 7: {} | under 5: {}", c * 100.0, at.len(),
            pw(&|_| true), pw(&|r| r.3), pw(&|r| !r.3), pw(&|r| r.2 >= 5), pw(&|r| r.2 >= 6), pw(&|r| r.2 >= 7), pw(&|r| r.2 < 5));
    }
    // where do the 6 largest tiles sit at 97% of the band? Layout = cells of the tiles by rank, smallest code over the 8 symmetries
    let lay = |b: u64, k: usize| -> Vec<usize> { let mut best = vec![99; k];
        for y in syms(b) { let mut c: Vec<(u32, usize)> = (0..16).map(|i| (((y >> (4 * i)) & 0xF) as u32, i)).collect(); c.sort_by(|a, b| b.0.cmp(&a.0)); let v: Vec<usize> = c[..k].iter().map(|x| x.1).collect(); if v < best { best = v; } }
        best };
    for k in [5usize, 6, 7] {
        let mut m: std::collections::HashMap<Vec<usize>, (u32, u32)> = Default::default();
        let mut tot = 0;
        for r in res.iter().filter(|r| r.3[3] != 0) { let c = chain(r.3[3]); if c.0 < k { continue; } let e = m.entry(lay(r.3[3], k)).or_default(); e.0 += 1; e.1 += r.0 as u32; tot += 1; }
        let mut v: Vec<(Vec<usize>, (u32, u32))> = m.into_iter().collect(); v.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        println!("layout of the {k} largest tiles at 97% of the band ({tot} games with {k} different largest tiles, {} layouts); cells row-major from the corner:", v.len());
        for (l, (n, w)) in v.iter().take(6) { println!("   {:?}: {:.0}% of games, P(32768) {:.0}%", l, *n as f64 / tot as f64 * 100.0, *w as f64 / *n as f64 * 100.0); }
    }
    let n = res.len() as f64;
    println!("{games} games at {ply}-ply: 32768 {:.1}%, died with 16384 on the board {:.1}%, died before 16384 {:.1}%",
        res.iter().filter(|r| r.0).count() as f64 / n * 100.0, res.iter().filter(|r| !r.0 && r.1 == 14).count() as f64 / n * 100.0, res.iter().filter(|r| !r.0 && r.1 < 14).count() as f64 / n * 100.0);
    let dead: Vec<&(bool, u32, Vec<u64>, [u64; 4])> = res.iter().filter(|r| !r.0 && r.1 == 14).collect();
    let d = dead.len() as f64;
    for (li, &lag) in lags.iter().enumerate() {
        let rows: Vec<(usize, u32, usize, bool, usize, u64)> = dead.iter().map(|r| { let c = chain(r.2[li]); (c.0, c.1, c.2, c.3, c.4, r.2[li]) }).collect();
        println!("\n{lag} moves before the death ({} games):", dead.len());
        print!("  chain length:"); for l in 2..=14 { let k = rows.iter().filter(|r| r.0 == l).count(); if k > 0 { print!("  {l}: {:.0}%", k as f64 / d * 100.0); } } println!();
        print!("  smallest chain tile T:"); for e in 1..=14u32 { let k = rows.iter().filter(|r| r.1 == e).count(); if k > 0 { print!("  {}: {:.0}%", 1u32 << e, k as f64 / d * 100.0); } } println!();
        // size of the small game: (log2 T) values per free cell (empty, 2, ..., T/2)
        let size = |r: &(usize, u32, usize, bool, usize, u64)| (16 - r.0) as f64 * (r.1 as f64).log10();
        for cap in [7.0, 8.0, 9.0, 10.0, 11.0] { print!("  small game under 1e{cap:.0} states: {:.0}%", rows.iter().filter(|r| size(r) <= cap).count() as f64 / d * 100.0); } println!();
        println!("  top 4 fill one edge line: {:.0}%   whole chain on the snake: {:.0}%   first 6 (or all) on the snake: {:.0}%   first 4 on the snake: {:.0}%   whole chain is an adjacent path: {:.0}%",
            rows.iter().filter(|r| r.3).count() as f64 / d * 100.0, rows.iter().filter(|r| r.2 == r.0).count() as f64 / d * 100.0,
            rows.iter().filter(|r| r.2 >= r.0.min(6)).count() as f64 / d * 100.0, rows.iter().filter(|r| r.2 >= r.0.min(4)).count() as f64 / d * 100.0,
            rows.iter().filter(|r| r.4 == r.0).count() as f64 / d * 100.0);
        println!("  mean free cells (16 - chain): {:.1}   mean empty cells: {:.1}   position in the 16384 band (median): {:.1}%",
            rows.iter().map(|r| (16 - r.0) as f64).sum::<f64>() / d, rows.iter().map(|r| count_empty(r.5) as f64).sum::<f64>() / d,
            { let mut v: Vec<f64> = rows.iter().map(|r| (half(r.5) as f64 - 8192.0) / 8192.0 * 100.0).collect(); v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] });
        if lag == 0 || lag == 100 { for r in rows.iter().take(3) { println!("{}", show(r.5)); } }
    }
}
