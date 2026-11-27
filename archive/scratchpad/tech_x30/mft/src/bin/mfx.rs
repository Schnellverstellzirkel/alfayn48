//! minifree: the free table on a small board (R rows by 4 columns): K large tiles are anonymous blocks that slide
//! with the moves and never merge, the other cells hold tiles below 2^G. Value of a state = the largest probability,
//! over ALL ways of playing, of making a tile 2^G (the goal), a dead board being worth 0. This is the exact optimum
//! of the stage "make the next 2^G with K large tiles on the board" when the order of the large tiles does not matter.
//!   minifree ROWS G K [GAMES] [--only LAYOUT,LAYOUT,...]
//! With --only (layouts written like XX../X.../X...), only the listed layouts are allowed: a move that leaves them is
//! worth 0. This measures how many layouts a table needs.
//! With --env D1,D2: counts the states that play can reach from the best layout when, in every state, only the moves
//! within D1 (or D2) of the best value are played (D = 0: the best moves only, D = 1: every legal move). This is the
//! size of a table that stores only what a near-optimal player can meet.
//! Prints the value from each block layout with one random spawn (best layouts first), and, with GAMES, plays that
//! many games by the optimal policy from the best layout and prints how often each layout is on the board.
use rayon::prelude::*;
const W: u8 = 15;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let k: usize = a[3].parse().unwrap();
    let games: usize = a.get(4).filter(|x| !x.starts_with("--")).map_or(0, |x| x.parse().unwrap());
    let nc = rows * 4; let n = nc - k;
    let only: Option<Vec<u32>> = a.iter().position(|x| x == "--only").map(|i| a[i + 1].split(',').map(|l| { let mut m = 0u32;
        for (r, row) in l.split('/').enumerate() { for (c, ch) in row.chars().enumerate() { if ch == 'X' { m |= 1 << (4 * r + c); } } } assert_eq!(m.count_ones() as usize, k); m }).collect());
    let env: Option<(f64, f64)> = a.iter().position(|x| x == "--env").map(|i| { let v: Vec<f64> = a[i + 1].split(',').map(|x| x.parse().unwrap()).collect(); (v[0], v[1]) });
    let masks: Vec<u32> = match &only { Some(o) => o.clone(), None => (0u32..1 << nc).filter(|m| m.count_ones() as usize == k).collect() }; let nm = masks.len();
    let mut midx = vec![u32::MAX; 1 << nc]; for (i, &m) in masks.iter().enumerate() { midx[m as usize] = i as u32; }
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out = [0u8; 4]; let mut no = 0; let mut merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !merged && e != W && out[no - 1] == e { out[no - 1] = e + 1; merged = true; } else { out[no] = e; no += 1; merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < no { out[i] } else { 0 }; } }
        o };
    // (mask index, code of the free cells in increasing cell order), None when a tile 2^g or above exists
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> { let (mut m, mut x, mut j) = (0u32, 0usize, 0usize);
        for c in 0..nc { if b[c] == W { m |= 1 << c; } else { if b[c] as usize >= g { return None; } x += b[c] as usize * pw[j]; j += 1; } }
        Some((midx[m as usize] as usize, x)) };
    const OUT: usize = u32::MAX as usize;
    let board = |mi: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; let mut y = x; for c in 0..nc { if masks[mi] >> c & 1 == 1 { b[c] = W; } else { b[c] = (y % g) as u8; y /= g; } } b };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    for x in 0..per { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } lay[h].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3]; let mut pol: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    let t0 = std::time::Instant::now();
    let eval = |b: &[u8; 16], v1: &[f32], v2: &[f32], l1: usize, l2: usize| -> (f32, u8, u8, u8) { let (mut best, mut bd) = (-1f64, 0u8); let mut vs = [-1f64; 4];
        let mi0 = code(b).map_or(OUT, |x| x.0); let mut beststay = -1f64;
        for d in 0..4 { let a2 = mv(b, d); if a2 == *b { continue; }
            let v = match code(&a2) { None => 1.0, Some((OUT, _)) => 0.0, Some((m2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
                for c in 0..nc { if a2[c] != 0 { continue; } ne += 1;
                    bb[c] = 1; s += 0.9 * v1[m2 * l1 + pos[code(&bb).unwrap().1] as usize] as f64;
                    if g > 2 { bb[c] = 2; s += 0.1 * v2[m2 * l2 + pos[code(&bb).unwrap().1] as usize] as f64; } else { s += 0.1; }
                    bb[c] = 0; }
                if ne == 0 { 0.0 } else { s / ne as f64 } } };
            vs[d] = v; if v > best { best = v; bd = d as u8; }
            if match code(&a2) { None => true, Some((m2, _)) => m2 == mi0 } && v > beststay { beststay = v; } }
        // cost of staying in the layout, in thousandths (255 = no move keeps the layout)
        let cs = if beststay < 0.0 { 255u8 } else { (((best - beststay) * 1000.0).round() as i64).clamp(0, 254) as u8 };
        let mut mk = 0u8; if let Some((d1, d2)) = env { for d in 0..4 { if vs[d] >= 0.0 { if vs[d] >= best - d1 { mk |= 1 << d; } if vs[d] >= best - d2 { mk |= 16 << d; } } } }
        (best.max(0.0) as f32, bd, mk, cs) };
    let mut mks: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    let mut stay: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; }
        let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let r: Vec<(f32, u8, u8, u8)> = (0..nm * l.len()).into_par_iter().map(|i| eval(&board(i / l.len(), l[i % l.len()] as usize), &val[h + 1], &val[h + 2], l1, l2)).collect();
        val[h] = r.iter().map(|x| x.0).collect(); if games > 0 { pol[h] = r.iter().map(|x| x.1).collect(); stay[h] = r.iter().map(|x| x.3).collect(); } if env.is_some() { mks[h] = r.iter().map(|x| x.2).collect(); }
        if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); }
    }
    println!("{} rows, G = {}, {} free blocks, {} free cells, {} layouts: {} states, {:.0} s", rows, g, k, n, nm, nm * per, t0.elapsed().as_secs_f64());
    let show = |m: u32| (0..rows).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/");
    let start = |mi: usize| -> f64 { let (mut s, mut ne) = (0f64, 0); for j in 0..n { ne += 1;
        s += 0.9 * val[1][mi * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * val[2][mi * lay[2].len() + pos[2 * pw[j]] as usize] as f64; } s / ne as f64 };
    let mut v: Vec<(f64, usize)> = (0..nm).map(|mi| (start(mi), mi)).collect(); v.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    println!("value from the empty region with one spawn, by layout of the blocks: best {:.5}, median {:.5}, worst {:.5}", v[0].0, v[nm / 2].0, v[nm - 1].0);
    for (x, mi) in v.iter().take(12) { println!("   {:.5}  {}", x, show(masks[*mi])); }
    if only.is_some() { for (x, mi) in v.iter() { println!("   {:.5}  {}", x, show(masks[*mi])); } }
    let named: Vec<(&str, u32)> = if only.is_some() { vec![] } else if k == 4 { vec![("row of four", 0b1111), ("corner block 2x2", 0b110011), ("two pairs, same side", 0b11 | 0b11 << (4 * (rows - 1))), ("two pairs, opposite corners", 0b11 | 0b1100 << (4 * (rows - 1))), ("row of three + cell under the corner", 0b10111), ("row of three + cell under the third", 0b1000111)] }
        else if k == 3 { vec![("row of three", 0b111), ("corner block", 0b10011), ("pair + cell under the free cell", 0b1000011), ("pair + other corner", 0b1011), ("pair + far corner same side", 0b11 | 1 << (4 * (rows - 1)))] } else { vec![] };
    for (nme, m) in named { let mi = midx[m as usize] as usize; println!("   {:<38} {}  {:.5}  (rank {} of {})", nme, show(m), start(mi), v.iter().position(|x| x.1 == mi).unwrap() + 1, nm); }
    if let Some((d1, d2)) = env {
        // forward closure from the best layout with one spawn, under the kept moves
        let mut rb: Vec<Vec<u8>> = (0..hmax + 3).map(|h| if h <= 2 { vec![0u8; nm * lay[h].len()] } else { Vec::new() }).collect();
        let b0 = board(v[0].1, 0); let mut tot = [0u64; 2]; let mut perl: Vec<(usize, u64, u64)> = Vec::new();
        for c in 0..nc { if b0[c] != 0 { continue; } let mut bb = b0; bb[c] = 1; let (m, x) = code(&bb).unwrap(); rb[1][m * lay[1].len() + pos[x] as usize] = 3;
            bb[c] = 2; let (m, x) = code(&bb).unwrap(); rb[2][m * lay[2].len() + pos[x] as usize] = 3; }
        for h in 1..=hmax { let len = lay[h].len(); if len == 0 { continue; } let cur = std::mem::take(&mut rb[h]); let (mut c1, mut c2) = (0u64, 0u64);
            for q in [h + 1, h + 2] { if rb[q].is_empty() { rb[q] = vec![0u8; nm * lay[q].len()]; } }
            let mkh = std::mem::take(&mut mks[h]);
            for i in 0..cur.len() { let f = cur[i]; if f == 0 { continue; } c1 += (f & 1) as u64; c2 += (f >> 1 & 1) as u64;
                let b = board(i / len, lay[h][i % len] as usize); let mk = mkh[i];
                for d in 0..4 { let k1 = f & 1 != 0 && mk >> d & 1 != 0; let k2 = f & 2 != 0 && mk >> (4 + d) & 1 != 0; if !k1 && !k2 { continue; }
                    let fl = k1 as u8 | (k2 as u8) << 1; let a2 = mv(&b, d); let Some((m2, _)) = code(&a2) else { continue }; if m2 == OUT { continue; }
                    let mut bb = a2; for c in 0..nc { if a2[c] != 0 { continue; }
                        bb[c] = 1; rb[h + 1][m2 * lay[h + 1].len() + pos[code(&bb).unwrap().1] as usize] |= fl;
                        if g > 2 { bb[c] = 2; rb[h + 2][m2 * lay[h + 2].len() + pos[code(&bb).unwrap().1] as usize] |= fl; }
                        bb[c] = 0; } } }
            tot[0] += c1; tot[1] += c2; perl.push((h, c1, c2)); }
        let all = (nm * per) as f64;
        println!("states that play can reach from the best layout: moves within {} of the best: {} ({:.4}% of all states) | within {}: {} ({:.4}%)", d1, tot[0], 100.0 * tot[0] as f64 / all, d2, tot[1], 100.0 * tot[1] as f64 / all);
        let big = perl.iter().max_by_key(|x| x.2).unwrap(); println!("   largest layer: half-sum {} with {} and {} states of {}", big.0, big.1, big.2, nm * lay[big.0].len());
    }
    if games > 0 {
        // play by the optimal policy from the best layout: share of the boards with each layout
        let mut rng = 0x9E3779B97F4A7C15u64; let mut next = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
        let mut cnt = vec![0u64; nm]; let (mut wins, mut tot) = (0usize, 0u64);
        // --from LAYOUT: the games start from this layout in place of the best one
        let from: usize = match a.iter().position(|x| x == "--from") { Some(i) => { let mut m = 0u32; for (r, row) in a[i + 1].split('/').enumerate() { for (c, ch) in row.chars().enumerate() { if ch == 'X' { m |= 1 << (4 * r + c); } } } midx[m as usize] as usize }, None => v[0].1 };
        let mut early = vec![0u64; nm]; let mut etot = 0u64;
        // moves of best play that change the layout: by number of empty free cells before the move and by what staying would cost
        let mut leave = [[0u64; 5]; 17]; let mut bye = [0u64; 17];
        let mut tr: std::collections::HashMap<(u32, u32, usize), u64> = std::collections::HashMap::new(); let mut firstch = vec![0u64; 200]; let mut nfirst = 0u64; let mut winby = [[0u64; 2]; 2]; let mut fc: std::collections::HashMap<(usize, usize, String, u8), u64> = std::collections::HashMap::new(); let mut goaladj = [0u64; 5]; let mut goalcell = vec![0u64; 16]; let mut fcwin = [[0u64;2];2];
        for _ in 0..games { let mut b = board(from, 0); let mut step = 0; let mut changed = false; let mut won = false;
            loop { // spawn
                let empt: Vec<usize> = (0..nc).filter(|&c| b[c] == 0).collect(); if empt.is_empty() { break; }
                let c = empt[(next() % empt.len() as u64) as usize]; b[c] = if next() % 10 == 0 { 2 } else { 1 };
                let Some((mi, x)) = code(&b) else { break }; if mi == OUT { break; } let h: usize = (0..nc).map(|c| if b[c] == W { 0 } else { hv(b[c] as usize) }).sum();
                cnt[mi] += 1; tot += 1; step += 1; if step == 12 { early[mi] += 1; etot += 1; }
                let d = pol[h][mi * lay[h].len() + pos[x] as usize] as usize; let a2 = mv(&b, d);
                { let ne = (0..nc).filter(|&c| b[c] == 0).count(); bye[ne] += 1;
                  if let Some((m2, _)) = code(&a2) { if m2 != mi && m2 != OUT { *tr.entry((masks[mi], masks[m2], ne)).or_insert(0) += 1; if !changed { changed = true; firstch[step.min(199)] += 1; nfirst += 1; let cs0 = stay[h][mi * lay[h].len() + pos[x] as usize]; let pat: String = (0..nc).map(|c| if b[c] == W { 'X' } else if b[c] == 0 { '.' } else if b[c] as usize == g - 1 { 'T' } else if b[c] as usize >= g - 3 { 'm' } else { 'o' }).collect::<Vec<char>>().chunks(4).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/"); *fc.entry((d, ne, pat, if cs0 == 255 { 255 } else if cs0 >= 50 { 50 } else if cs0 >= 5 { 5 } else { 0 })).or_insert(0) += 1; } let cs = stay[h][mi * lay[h].len() + pos[x] as usize];
                      leave[ne][if cs == 255 { 4 } else if cs >= 50 { 3 } else if cs >= 5 { 2 } else if cs >= 1 { 1 } else { 0 }] += 1; } } }
                if a2 == b { break; }
                if code(&a2).is_none() { wins += 1; won = true; for c in 0..nc { if a2[c] != W && a2[c] as usize >= g { goalcell[c] += 1; let (r0, c0) = (c / 4, c % 4); let mut adj = 0; for (dr, dc) in [(0i32,1i32),(0,-1),(1,0),(-1,0)] { let (r1, c1) = (r0 as i32 + dr, c0 as i32 + dc); if r1 >= 0 && (r1 as usize) < rows && c1 >= 0 && c1 < 4 && a2[r1 as usize * 4 + c1 as usize] == W { adj += 1; } } goaladj[adj.min(4)] += 1; } } break; } if code(&a2).unwrap().0 == OUT { break; }
                b = a2; }
            winby[changed as usize][won as usize] += 1; }
        println!("{} games by the optimal policy from the best layout: {:.2}% reach the goal", games, 100.0 * wins as f64 / games as f64);
        let mut c: Vec<(u64, usize)> = cnt.iter().cloned().zip(0..nm).collect(); c.sort_by(|x, y| y.0.cmp(&x.0));
        { let mut e: Vec<(u64, usize)> = early.iter().cloned().zip(0..nm).collect(); e.sort_by(|x, y| y.0.cmp(&x.0)); println!("layout on the board at move 12:");
          for (n_, mi) in e.iter().take(5) { println!("   {:6.2}%  {}", 100.0 * *n_ as f64 / etot.max(1) as f64, show(masks[*mi])); } }
        println!("moves that change the layout, by empty cells before the move (share of the moves at that count) and by the cost of staying: under 0.001 | 0.001 to 0.005 | 0.005 to 0.05 | more | no move keeps the layout");
        for ne in 0..=n { if bye[ne] == 0 { continue; } let t: u64 = leave[ne].iter().sum(); println!("   {:2} empty: {:8} moves, {:5.2}% change the layout | {} | {} | {} | {} | {}", ne, bye[ne], 100.0 * t as f64 / bye[ne] as f64, leave[ne][0], leave[ne][1], leave[ne][2], leave[ne][3], leave[ne][4]); }
        { let mut t: Vec<_> = tr.iter().collect(); t.sort_by(|x, y| y.1.cmp(x.1)); println!("commonest layout changes (from -> to, empty cells before the move, count):");
          for ((f, t2, ne), c) in t.iter().take(30) { println!("   {} -> {}  {} empty  {}", show(*f), show(*t2), ne, c); }
          let mut acc = 0u64; print!("move of the first layout change (cumulative share of games): "); for st in 0..200 { acc += firstch[st]; if [3,5,8,12,20,40,80,199].contains(&st) { print!("{}:{:.1}% ", st, 100.0 * acc as f64 / games as f64); } } println!(" (games with a change {})", nfirst);
          println!("games that never change the layout: {} won {:.2}% | that change it: {} won {:.2}%", winby[0][0]+winby[0][1], 100.0*winby[0][1] as f64/(winby[0][0]+winby[0][1]).max(1) as f64, winby[1][0]+winby[1][1], 100.0*winby[1][1] as f64/(winby[1][0]+winby[1][1]).max(1) as f64); }
        { let mut t: Vec<_> = fc.iter().collect(); t.sort_by(|x, y| y.1.cmp(x.1)); println!("first layout change: move (0 L, 1 R, 2 U, 3 D), empty cells, board before the move (X block, T tile 2^(G-1), m tiles 2^(G-3)..2^(G-2), o smaller, . empty), cost of staying class (thousandths), count:");
          for ((d, ne, p, cs), c) in t.iter().take(25) { println!("   move {} | {} empty | {} | stay costs {} | {}", d, ne, p, cs, c); } }
        println!("goal tile made next to how many blocks (0..4): {:?}", goaladj);
        println!("goal tile cell counts: {:?}", goalcell);
        println!("share of the boards by layout of the blocks:");
        for (n_, mi) in c.iter().take(10) { println!("   {:6.2}%  {}", 100.0 * *n_ as f64 / tot as f64, show(masks[*mi])); }
    }
}
