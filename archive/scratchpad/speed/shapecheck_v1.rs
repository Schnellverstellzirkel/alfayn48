//! shapecheck FILE NAMES [--stages E,E,..] [--layout FILE] [--boards N] [--seed S]: the reader of rails for the tables of
//! any set of shapes (src/fastline.rs `Shapes`) against the trainer's band-sum reader (src/fasttd.rs `Bands::v_sums`, the
//! value of tdlines --evalsums) on the same file, bit for bit (speed agent, 2026-11-18).
//! Boards: from games played with the table itself (greedy by the value, one move in ten at random), the boards after a
//! move and the boards after the new tile, then boards of random tiles up to 8192 (every stage).
//! For each board: Shapes::plain (every band from the tables), Shapes::value (through the table of band sums) and
//! Bands::v_sums must be the same f32 bits. For one afterstate in 16: Shapes::leaf against the same leaf written with
//! plain moves and Shapes::plain.
use g2048::board::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let (file, names) = (a[1].clone(), a[2].clone());
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let layout_file = opt("--layout").unwrap_or("eval/tdlines_layout.txt".to_string());
    let nb: usize = opt("--boards").map_or(200_000, |x| x.parse().unwrap()); let seed: u64 = opt("--seed").map_or(1, |x| x.parse().unwrap());
    let sh = g2048::fastline::Shapes::load(&file, &names, &stages, &layout_file).unwrap_or_else(|e| panic!("{e}"));
    // the trainer's reader on the same numbers: its own parse of the layout, tables in file order, every entry its own
    let raw = std::fs::read(&file).unwrap(); let w: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    let text = std::fs::read_to_string(&layout_file).unwrap(); let mut lists: Vec<(String, Vec<[usize; 4]>)> = Vec::new();
    for l in text.lines() { if l.starts_with('#') || l.trim().is_empty() { continue; } let f: Vec<&str> = l.split_whitespace().collect();
        if f[0] == "shape" { lists.push((f[1].to_string(), Vec::new())); } else { let c: Vec<usize> = f.iter().map(|x| x.parse().unwrap()).collect(); lists.last_mut().unwrap().1.push([c[0], c[1], c[2], c[3]]); } }
    let ident: Vec<u32> = (0..65536u32).collect(); let nl: Vec<&str> = names.split(',').collect(); let per = nl.len() * 65536;
    let shapes: Vec<(usize, &[u32], &[[usize; 4]])> = nl.iter().enumerate().map(|(k, n)| (k * 65536, &ident[..], &lists.iter().find(|l| l.0 == *n).unwrap().1[..])).collect();
    let mut bands = g2048::fasttd::Bands::new(w.as_ptr(), per, &stages, &shapes).expect("the trainer's band reader refuses these shapes"); bands.sums = true;
    let t = Tables::new(); let mut rng = Rng(seed); let mut boards: Vec<(Board, bool)> = Vec::new();   // (board, is an afterstate)
    while boards.len() < nb * 3 / 4 { let mut b = new_game(&mut rng);
        loop { let mut mv: Vec<Board> = (0..4).map(|d| t.mv(b, d).0).filter(|&x| x != b).collect(); if mv.is_empty() { break; }
            let x = if rng.below(10) == 0 { mv[rng.below(mv.len() as u32) as usize] } else { mv.sort_by(|p, q| sh.plain(*q).partial_cmp(&sh.plain(*p)).unwrap()); mv[0] };
            boards.push((x, true)); b = spawn(x, &mut rng); boards.push((b, false)); } }
    while boards.len() < nb { let mut b = 0u64; for i in 0..16 { let e = if rng.below(4) == 0 { 0 } else { rng.below(14) as u64 }; b |= e << (4 * i); } boards.push((b, rng.below(2) == 0)); }
    let (mut bad, mut badleaf, mut leaves) = (0u64, 0u64, 0u64); let mut top = [0u64; 16];
    for (n, &(b, after)) in boards.iter().enumerate() { top[max_exp(b) as usize] += 1;
        let (x, y, z) = (sh.plain(b), sh.value(b), bands.v_sums(b));
        if x.to_bits() != y.to_bits() || x.to_bits() != z.to_bits() { bad += 1; if bad <= 3 { println!("DIFF on board {b:016x}: rails full {x}, rails with band table {y}, trainer band sums {z}"); } }
        if after && n % 16 == 0 && (b & 0xF == 0 || b.count_zeros() > 0) { for skip4 in [false, true] { leaves += 1;
            let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] }; let (mut sum, mut tot) = (0f64, 0f64);
            for i in 0..16 { if (b >> (4 * i)) & 15 != 0 { continue; } for &(e, wt) in tiles { let b2 = b | e << (4 * i); tot += wt; let (mut best, mut any) = (f64::MIN, false);
                for d in 0..4 { let (m, _) = t.mv(b2, d); if m != b2 { best = f64::max(best, sh.plain(m) as f64); any = true; } }
                if any { sum += wt * best; } } }
            let want = if tot > 0.0 { sum / tot } else { sh.plain(b) as f64 };
            if want.to_bits() != sh.leaf(&t, b, skip4).to_bits() { badleaf += 1; if badleaf <= 3 { println!("DIFF leaf on board {b:016x}: {} against {}", sh.leaf(&t, b, skip4), want); } } } } }
    let t0 = std::time::Instant::now(); let mut s = 0f32; for &(b, _) in &boards { s += sh.plain(b); } let tf = t0.elapsed().as_secs_f64();
    let t1 = std::time::Instant::now(); for &(b, _) in &boards { s += sh.value(b); } let tv = t1.elapsed().as_secs_f64(); std::hint::black_box(s);
    println!("shapecheck | {} | shapes {} ({} reads per board) | stages {:?} | {} boards (largest tile 2^e, count per e from 1: {:?})", file, names, sh.reads(), stages, boards.len(), &top[1..15]);
    println!("shapecheck | values: {} boards differ between rails (tables), rails (band table) and the trainer's band sums | leaves: {} of {} differ | {:.0} ns per board from the tables, {:.0} ns through the band table",
        bad, badleaf, leaves, 1e9 * tf / boards.len() as f64, 1e9 * tv / boards.len() as f64);
    println!("{}", if bad == 0 && badleaf == 0 { "ALL SAME" } else { "DIFFERENT" });
}
