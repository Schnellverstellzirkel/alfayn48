//! shapebench DUMP LAYOUT NAMES [--stages E,E,..] [--roots N] [--line M] [--ahead K] [--no4 L] [--seed S]: what a set of shapes costs
//! in the look-ahead of rails, before a learned table exists (speed agent, 2026-11-18, cycle 15).
//! The tables are filled with random numbers: the look-ahead looks at every new tile and every move, so the boards it
//! values and the table entries it reads do not depend on the values. DUMP: boards to move (u64 each); N of them, evenly
//! spaced, are the roots, and M moves are played from each (the best move of the look-ahead, a random new tile). For each
//! board to move: every legal move, K new tiles ahead (the 4 only at the first L tiles), with
//! the exact caches of rails (src/fastmemo.rs) and the leaf of the shapes reader (src/fastline.rs `Shapes::leaf`).
//! NAMES: as rails --lshapes; one list per stage separated by ';' when the stages hold different shapes.
use g2048::board::*;
use g2048::fastline::Shapes;
use g2048::fastmemo::{cached, AHEAD, LEAF};
fn ahead(sh: &Shapes, t: &Tables, tag: usize, a: Board, n: usize, depth: usize, no4: usize) -> f64 {
    let skip4 = depth >= no4;
    if n <= 1 { return cached(tag, LEAF + skip4 as usize, a, || sh.leaf(t, a, skip4)); }
    cached(tag, AHEAD + n, a, || { let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] }; let (mut sum, mut tot) = (0f64, 0f64);
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } for &(e, w) in tiles { let b = a | e << (4 * i); tot += w; let (mut best, mut any) = (f64::MIN, false);
            for d in 0..4 { let (x, _) = t.mv(b, d); if x != b { best = f64::max(best, ahead(sh, t, tag, x, n - 1, depth + 1, no4)); any = true; } }
            if any { sum += w * best; } } }
        if tot > 0.0 { sum / tot } else { 0.0 } })
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let (dump, layout_file, names) = (a[1].clone(), a[2].clone(), a[3].clone());
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let nroots: usize = opt("--roots").map_or(2000, |x| x.parse().unwrap()); let k: usize = opt("--ahead").map_or(3, |x| x.parse().unwrap());
    let no4: usize = opt("--no4").map_or(2, |x| x.parse().unwrap()); let line: usize = opt("--line").map_or(20, |x| x.parse().unwrap()); let seed: u64 = opt("--seed").map_or(1, |x| x.parse().unwrap());
    let layout = std::fs::read_to_string(&layout_file).unwrap();
    // the count of numbers: 16^cells per shape of every stage's list
    let mut cells: Vec<(String, usize)> = Vec::new(); let mut bigend = 0usize;   // bigend: the end of the tables of the trainer's larger shapes ("bigshape" lines)
    for l in layout.lines() { let f: Vec<&str> = l.split_whitespace().collect(); if f.is_empty() || f[0].starts_with('#') { continue; }
        if f[0] == "shape" { cells.push((f[1].to_string(), 0)); }
        else if f[0] == "bigshape" { let num = |k: &str| f[f.iter().position(|x| *x == k).unwrap() + 1].parse::<usize>().unwrap(); bigend = bigend.max(num("offset") + (1usize << (4 * num("cells")))); cells.push((String::new(), 9)); }
        else if cells.last().unwrap().1 == 0 { cells.last_mut().unwrap().1 = f.len(); } }
    let per: Vec<&str> = names.split(';').collect(); let ns = stages.len() + 1;
    let total: usize = (0..ns).map(|st| per[if per.len() == 1 { 0 } else { st }].split(',').map(|n| 1usize << (4 * cells.iter().find(|c| c.0 == n).unwrap_or_else(|| panic!("no shape {n}")).1)).sum::<usize>()).sum::<usize>().max(bigend);
    let mut rng = Rng(seed); let values: Vec<f32> = (0..total).map(|_| (rng.next() >> 40) as f32 / 16384.0).collect();
    let sh = Shapes::new(values, &names, &stages, &layout).unwrap_or_else(|e| panic!("{e}"));
    let raw = std::fs::read(&dump).unwrap(); let boards: Vec<Board> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let roots: Vec<Board> = (0..nroots).map(|i| boards[i * boards.len() / nroots]).collect();
    let t = Tables::new(); let tag = &sh as *const Shapes as usize; let mut acc = 0f64; let mut moves = 0u64;
    let t0 = std::time::Instant::now();
    // from every root a line of moves is played (the best move of the look-ahead, then a random new tile), so that the
    // moves follow each other as in a game and the caches see what they see in play
    for &r in &roots { let mut b = r;
        for _ in 0..line { let mut best: Option<(f64, Board)> = None;
            for d in 0..4 { let (x, _) = t.mv(b, d); if x != b { let v = ahead(&sh, &t, tag, x, k, 0, no4); acc += v; if best.map_or(true, |e| v > e.0) { best = Some((v, x)); } } }
            let Some((_, x)) = best else { break }; moves += 1; b = spawn(x, &mut rng); } }
    let el = t0.elapsed().as_secs_f64(); std::hint::black_box(acc);
    let last = ns - 1;
    println!("shapebench | {} | {} MB of tables | reads per board at the last stage {} | {} moves, {} tiles ahead, the 4 at the first {} | {:.3} ms per move | sum {:.6e}",
        names.split(';').last().unwrap(), total * 4 / 1_000_000, sh.reads_at(last), moves, k, no4, 1000.0 * el / moves as f64, acc);
}
