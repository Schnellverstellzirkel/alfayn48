//! shapecheck FILE NAMES [--stages E,E,..] [--layout FILE] [--boards N] [--seed S] [--dump BOARDS]: the reader of rails for
//! the tables of any set of shapes (src/fastline.rs `Shapes`) against the trainer's band-sum reader (src/fasttd.rs
//! `Bands::v_sums`, the value of tdlines --evalsums) on the same file, bit for bit (speed agent, 2026-11-18).
//! Also against the definition written here from the layout alone (`naive`): per band, the placements in the order of the
//! shapes, index = sum of e(c_j) << 4j read cell by cell from the board. Shapes of 5 and 6 cells and one list of shapes
//! per stage (NAMES with ';') have no trainer reader: for them the definition is the reference.
//! The trainer's larger shapes ("bigshape" lines of the layout, tdlines --big) are read after the listed shapes of their
//! stage. Every board is also valued in the trainer's own order of the additions (Net::v): equal up to rounding.
//! --sums S1,S2,..: stages cut by the tile sum after the stages by the largest tile (rails --lsums, tdlines --sums).
//! FILE = random: tables of random numbers of the right size. --dump BOARDS: these boards (u64 each) are checked too.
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
    let sums: Vec<u64> = opt("--sums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());   // stages by the tile sum after the stages by the largest tile
    let tsum = |b: Board| -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() };
    // the tight rule of the layout ("tight E S1,..,Sk N"): a board of stage Sj with E or fewer empty cells reads the twin stage N + j - 1
    let tight: Option<(u32, Vec<usize>, usize)> = std::fs::read_to_string(opt("--layout").unwrap_or("eval/tdlines_layout.txt".to_string())).unwrap().lines().find(|l| l.starts_with("tight "))
        .map(|l| { let f: Vec<&str> = l.split_whitespace().collect(); (f[1].parse().unwrap(), f[2].split(',').map(|x| x.parse().unwrap()).collect(), f[3].parse().unwrap()) });
    let stage = |b: Board| -> usize { let s = stages.iter().filter(|&&e| max_exp(b) >= e).count() + sums.iter().filter(|&&x| tsum(b) >= x).count();
        if let Some((e, list, n)) = &tight { if count_empty(b) as u32 <= *e { if let Some(j) = list.iter().position(|&x| x == s) { return n + j; } } } s };
    let layout_file = opt("--layout").unwrap_or("eval/tdlines_layout.txt".to_string());
    let nb: usize = opt("--boards").map_or(200_000, |x| x.parse().unwrap()); let seed: u64 = opt("--seed").map_or(1, |x| x.parse().unwrap());
    // the trainer's reader on the same numbers: its own parse of the layout, tables in file order, every entry its own
    let text = std::fs::read_to_string(&layout_file).unwrap(); let mut all: Vec<(String, Vec<Vec<usize>>)> = Vec::new();
    let mut bigs: Vec<(usize, usize, Vec<Vec<usize>>)> = Vec::new(); let mut in_big = false;   // the trainer's larger shapes: (stage, place of the table, placements)
    for l in text.lines() { if l.starts_with('#') || l.trim().is_empty() { continue; } let f: Vec<&str> = l.split_whitespace().collect();
        if f[0] == "shape" { all.push((f[1].to_string(), Vec::new())); in_big = false; }
        else if f[0] == "tight" { continue; }
        else if f[0] == "bigshape" { let num = |k: &str| f[f.iter().position(|x| *x == k).unwrap() + 1].parse::<usize>().unwrap(); bigs.push((num("stage"), num("offset"), Vec::new())); in_big = true; }
        else { let c: Vec<usize> = f.iter().map(|x| x.parse().unwrap()).collect(); if in_big { bigs.last_mut().unwrap().2.push(c); } else { all.last_mut().unwrap().1.push(c); } } }
    // the definition: per stage the shapes of its list with the place of their table in the file
    let ns = stages.len() + 1 + sums.len() + tight.as_ref().map_or(0, |t| t.1.len()); let per_stage: Vec<&str> = names.split(';').collect(); assert!(per_stage.len() == 1 || per_stage.len() == ns, "one list of shapes, or one per stage");
    let mut plan: Vec<Vec<(usize, &Vec<Vec<usize>>)>> = Vec::new(); let mut total = 0usize;
    for st in 0..ns { let mut v = Vec::new(); for n in per_stage[if per_stage.len() == 1 { 0 } else { st }].split(',') { let pl = &all.iter().find(|l| l.0 == n).unwrap_or_else(|| panic!("the layout has no shape {n}")).1; v.push((total, pl)); total += 1usize << (4 * pl[0].len()); } plan.push(v); }
    let nreg: Vec<usize> = plan.iter().map(|v| v.len()).collect();   // the larger shapes come after the listed shapes of their stage
    for bg in &bigs { plan[bg.0].push((bg.1, &bg.2)); total = total.max(bg.1 + (1usize << (4 * bg.2[0].len()))); }
    let w: Vec<f32> = if file == "random" { let mut r = Rng(seed ^ 0xABCD); (0..total).map(|_| (r.next() >> 40) as f32 / 16384.0 - 300.0).collect() }
        else { let raw = std::fs::read(&file).unwrap(); raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
    let sh = g2048::fastline::Shapes::new_sums(w.clone(), &names, &stages, &sums, &text).unwrap_or_else(|e| panic!("{e}"));
    // the band of a placement: the first pair of rows that holds it (rows k, k + 1 with k at most 2), else the first pair of columns
    let band_of = |p: &Vec<usize>| -> usize { let (r0, r1) = (p.iter().map(|c| c >> 2).min().unwrap(), p.iter().map(|c| c >> 2).max().unwrap()); let c0 = p.iter().map(|c| c & 3).min().unwrap();
        if r1 - r0 <= 1 { r0.min(2) } else { 3 + c0.min(2) } };
    let naive = |b: Board| -> f32 { let st = stage(b); let mut s = 0f32;
        for k in 0..6 { let (mut t, mut any) = (0f32, false);
            for (off, pl) in &plan[st] { for p in pl.iter() { if band_of(p) != k { continue; } any = true;
                let i = p.iter().enumerate().fold(0usize, |i, (j, &c)| i | (((b >> (4 * c)) & 15) as usize) << (4 * j)); t += w[off + i]; } }
            if any { s += t; } }
        s };
    // the trainer's own value (Net::v of tdlines): the larger shapes of the stage first, then the listed shapes, one sum.
    // The same numbers as the band sums in another order of the additions: equal up to the rounding of f32.
    let netv = |b: Board| -> (f32, f32) { let st = stage(b); let (mut s, mut size) = (0f32, 0f32);
        for (off, pl) in plan[st][nreg[st]..].iter().chain(plan[st][..nreg[st]].iter()) { for p in pl.iter() {
            let i = p.iter().enumerate().fold(0usize, |i, (j, &c)| i | (((b >> (4 * c)) & 15) as usize) << (4 * j)); s += w[off + i]; size += w[off + i].abs(); } }
        (s, size) };
    // the trainer's reader on the same numbers (shapes of 4 cells, one list): tables in file order, every entry its own
    let four = per_stage.len() == 1 && plan[0][..nreg[0]].iter().all(|x| x.1[0].len() == 4);
    let lists: Vec<(String, Vec<[usize; 4]>)> = if four { all.iter().filter(|l| l.1[0].len() == 4).map(|l| (l.0.clone(), l.1.iter().map(|p| [p[0], p[1], p[2], p[3]]).collect())).collect() } else { Vec::new() };
    let ident: Vec<u32> = (0..65536u32).collect(); let nl: Vec<&str> = if four { names.split(',').collect() } else { Vec::new() }; let per = nl.len() * 65536;
    let shapes: Vec<(usize, &[u32], &[[usize; 4]])> = nl.iter().enumerate().map(|(k, n)| (k * 65536, &ident[..], &lists.iter().find(|l| l.0 == *n).unwrap().1[..])).collect();
    let bands = if four && tight.is_none() { let mut f = g2048::fasttd::Bands::new(w.as_ptr(), per, &stages, &shapes).expect("the trainer's band reader refuses these shapes"); f.sums = true; if !sums.is_empty() { f.set_sums(&sums); }
        for bg in &bigs { let idn: Vec<u32> = (0..1u32 << (4 * bg.2[0].len())).collect(); assert!(f.add_big(bg.0, bg.1, &idn, &bg.2), "the trainer's band reader refuses a larger shape"); }
        Some(f) } else { None };
    let t = Tables::new(); let mut rng = Rng(seed); let mut boards: Vec<(Board, bool)> = Vec::new();   // (board, is an afterstate)
    while boards.len() < nb * 3 / 4 { let mut b = new_game(&mut rng);
        loop { let mut mv: Vec<Board> = (0..4).map(|d| t.mv(b, d).0).filter(|&x| x != b).collect(); if mv.is_empty() { break; }
            let x = if rng.below(10) == 0 { mv[rng.below(mv.len() as u32) as usize] } else { mv.sort_by(|p, q| sh.plain(*q).partial_cmp(&sh.plain(*p)).unwrap()); mv[0] };
            boards.push((x, true)); b = spawn(x, &mut rng); boards.push((b, false)); } }
    if let Some(d) = opt("--dump") { let raw = std::fs::read(&d).unwrap(); let step = (raw.len() / 8 / (nb / 4).max(1)).max(1); for c in raw.chunks_exact(8).step_by(step) { let b = u64::from_le_bytes(c.try_into().unwrap()); boards.push((b, false)); for d in 0..4 { let x = t.mv(b, d).0; if x != b { boards.push((x, true)); } } } }
    let nb = nb.max(boards.len() + nb / 4);
    while boards.len() < nb { let mut b = 0u64; for i in 0..16 { let e = if rng.below(4) == 0 { 0 } else { rng.below(14) as u64 }; b |= e << (4 * i); } boards.push((b, rng.below(2) == 0)); }
    let (mut bad, mut badleaf, mut leaves) = (0u64, 0u64, 0u64); let mut top = [0u64; 16]; let (mut far, mut worst) = (0u64, 0f32);
    for (n, &(b, after)) in boards.iter().enumerate() { top[max_exp(b) as usize] += 1;
        let (x, y, z, d) = (sh.plain(b), sh.value(b), bands.as_ref().map_or(f32::NAN, |f| f.v_sums(b)), naive(b));
        let exact_ok = bands.as_ref().map_or(true, |f| f.v_exact(b).to_bits() == netv(b).0.to_bits());   // the trainer's exact reader = Net::v, bit for bit
        if x.to_bits() != y.to_bits() || (bands.is_some() && x.to_bits() != z.to_bits()) || x.to_bits() != d.to_bits() || !exact_ok { bad += 1; if bad <= 3 { println!("DIFF on board {b:016x}: rails full {x}, rails with band table {y}, trainer band sums {z}, the definition {d}"); } }
        { let (nv, size) = netv(b); let dif = (nv - x).abs(); if dif > 2e-6 * size + 1e-30 { far += 1; if far <= 3 { println!("FAR on board {b:016x}: band sums {x}, the trainer's order {nv}"); } } if size > 0.0 && dif / size > worst { worst = dif / size; } }
        if after && n % 16 == 0 && (b & 0xF == 0 || b.count_zeros() > 0) { for skip4 in [false, true] { leaves += 1;
            let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] }; let (mut sum, mut tot) = (0f64, 0f64);
            for i in 0..16 { if (b >> (4 * i)) & 15 != 0 { continue; } for &(e, wt) in tiles { let b2 = b | e << (4 * i); tot += wt; let (mut best, mut any) = (f64::MIN, false);
                for d in 0..4 { let (m, _) = t.mv(b2, d); if m != b2 { best = f64::max(best, sh.plain(m) as f64); any = true; } }
                if any { sum += wt * best; } } }
            let want = if tot > 0.0 { sum / tot } else { sh.plain(b) as f64 };
            if want.to_bits() != sh.leaf(&t, b, skip4).to_bits() { badleaf += 1; if badleaf <= 3 { println!("DIFF leaf on board {b:016x}: {} against {}", sh.leaf(&t, b, skip4), want); } } } } }
    let t0 = std::time::Instant::now(); let mut s = 0f32; for &(b, _) in &boards { s += sh.plain(b); } let tf = t0.elapsed().as_secs_f64();
    let t1 = std::time::Instant::now(); for &(b, _) in &boards { s += sh.value(b); } let tv = t1.elapsed().as_secs_f64(); std::hint::black_box(s);
    println!("shapecheck | {} | shapes {} ({} reads per board, {} at the last stage) | stages {:?} | {} boards (largest tile 2^e, count per e from 1: {:?})", file, names, sh.reads(), sh.reads_at(ns - 1), stages, boards.len(), &top[1..15]);
    if let Some((e, list, n)) = &tight { println!("shapecheck | tight rule: the stages {:?} have twins from {} on for boards with {} or fewer empty cells; the reference is the definition from the layout and Net::v's order (the trainer's band reader does not know the rule)", list, n, e); }
    else if !four { println!("shapecheck | no trainer reader for these shapes: the reference is the definition from the layout"); }
    else if bands.is_some() { println!("shapecheck | the trainer's band reader (src/fasttd.rs) on the same numbers: its band sums against rails, its exact reading against Net::v, bit for bit{}", if bigs.is_empty() { "" } else { ", with the larger shapes" }); }
    println!("shapecheck | values: {} boards differ between rails (tables), rails (band table), the definition and the trainer's band sums | leaves: {} of {} differ | {:.0} ns per board from the tables, {:.0} ns through the band table",
        bad, badleaf, leaves, 1e9 * tf / boards.len() as f64, 1e9 * tv / boards.len() as f64);
    println!("shapecheck | against the trainer's own order of the additions (Net::v): {} boards beyond 2e-6 of the size of the terms; the largest difference is {:.1e} of that size", far, worst);
    // --twin FILE2 LAYOUT2: another table with the same stages by tiles and sums (for example the table before its twin stages were
    // added, each twin a copy of its stage): every board and every leaf must read the same bits in both
    let mut badtwin = 0u64;
    if let Some(i) = a.iter().position(|x| x == "--twin") { let (f2, l2) = (a[i + 1].clone(), a[i + 2].clone());
        let sh2 = g2048::fastline::Shapes::load_sums(&f2, &names, &stages, &sums, &l2).unwrap_or_else(|e| panic!("{e}")); let mut nl = 0u64;
        for (n, &(b, after)) in boards.iter().enumerate() { if sh.value(b).to_bits() != sh2.value(b).to_bits() { badtwin += 1; if badtwin <= 3 { println!("DIFF twin on board {b:016x}: {} against {}", sh.value(b), sh2.value(b)); } }
            if after && n % 16 == 0 { nl += 1; if sh.leaf(&t, b, false).to_bits() != sh2.leaf(&t, b, false).to_bits() { badtwin += 1; if badtwin <= 3 { println!("DIFF twin leaf on board {b:016x}"); } } } }
        println!("shapecheck | --twin {}: {} differences on {} boards and {} leaves", f2, badtwin, boards.len(), nl); }
    println!("{}", if bad == 0 && badleaf == 0 && far == 0 && badtwin == 0 { "ALL SAME" } else { "DIFFERENT" });
}
