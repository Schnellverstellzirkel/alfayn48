//! mini: exact families on a small board (R rows by 4 columns, R = 3 by default), a wind tunnel for the design of the
//! large tables. A family = a list of placements of the fixed tiles (all 2^G and above, pairwise distinct), the other
//! cells free below 2^G. The value of a state is the largest probability, over the policies that keep the fixed
//! tiles on a listed placement, of making a second tile 2^G next to the fixed 2^G (after which the cascade into the
//! fixed tiles is counted as won when W1 = 1; a second 2^G made elsewhere is worth W). A dead board and any other
//! exit are worth 0. Solved by layers of the tile sum of the free cells.
//!   mini ROWS G W PLACEMENT [PLACEMENT ...]
//! PLACEMENT = cell:exp,cell:exp,... (cells numbered row by row, 4 per row). Prints the value from the empty region
//! with one random spawn, for each placement, and the number of states.
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let w: f64 = a[3].parse().unwrap();
    let nc = rows * 4;
    let pls: Vec<Vec<(usize, u8)>> = a[4..].iter().map(|s| s.split(',').map(|x| { let (c, e) = x.split_once(':').unwrap(); (c.parse().unwrap(), e.parse().unwrap()) }).collect()).collect();
    let k = pls[0].len(); assert!(pls.iter().all(|p| p.len() == k && p.iter().all(|x| x.1 as usize >= g)));
    let n = nc - k; let np = pls.len();
    let free: Vec<Vec<usize>> = pls.iter().map(|p| (0..nc).filter(|c| !p.iter().any(|x| x.0 == *c)).collect()).collect();
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    // a board is an array of exponents. Lines for the four moves.
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),            // left
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),      // right
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),            // up
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };  // down
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out: Vec<u8> = Vec::with_capacity(4); let mut last_merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !last_merged && *out.last().unwrap() == e { *out.last_mut().unwrap() = e + 1; last_merged = true; } else { out.push(e); last_merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < out.len() { out[i] } else { 0 }; } }
        o };
    // code of a board in the family: (placement, base-g code of the free cells), None outside
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> {
        'p: for (p, pl) in pls.iter().enumerate() {
            for &(c, e) in pl { if b[c] != e { continue 'p; } }
            let mut x = 0usize; for (j, &c) in free[p].iter().enumerate() { if b[c] as usize >= g { continue 'p; } x += b[c] as usize * pw[j]; }
            return Some((p, x)); }
        None };
    let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
    // value of an afterstate outside the family: a second 2^g next to the fixed 2^g (fixed tiles in place) = 1, a second 2^g elsewhere = w, else 0
    // MINI_CHAINWIN=1: a second 2^G next to the fixed 2^G is a win only on a placement whose fixed tiles, taken from the largest down,
    // form a path of neighbouring cells (the cascade then runs); on any other placement it is worth W
    let chainwin = std::env::var("MINI_CHAINWIN").map_or(false, |v| v == "1");
    let chain: Vec<bool> = pls.iter().map(|pl| { let mut q = pl.clone(); q.sort_by(|x, y| y.1.cmp(&x.1)); q.windows(2).all(|w| adj(w[0].0, w[1].0)) }).collect();
    let exit = |b: &[u8; 16]| -> f64 {
        for (pi, pl) in pls.iter().enumerate() { if pl.iter().any(|&(c, e)| b[c] != e) { continue; } if chainwin && !chain[pi] { let big: Vec<usize> = (0..nc).filter(|&c| b[c] as usize >= g && !pl.iter().any(|x| x.0 == c)).collect(); return if big.len() == 1 && b[big[0]] as usize == g { w } else { 0.0 }; }
            let big: Vec<usize> = (0..nc).filter(|&c| b[c] as usize >= g && !pl.iter().any(|x| x.0 == c)).collect();
            if big.len() != 1 || b[big[0]] as usize != g { return 0.0; }
            return match pl.iter().find(|x| x.1 as usize == g) { Some(&(tc, _)) => if adj(tc, big[0]) { 1.0 } else { w }, None => w }; }
        0.0 };
    // layers: states by half-sum of the free cells
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    let hof: Vec<u16> = (0..per).into_par_iter().map(|x| { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } h as u16 }).collect();
    for x in 0..per { lay[hof[x] as usize].push(x as u32); }
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let board = |p: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; for &(c, e) in &pls[p] { b[c] = e; } let mut y = x; for &c in &free[p] { b[c] = (y % g) as u8; y /= g; } b };
    // MINI_WHY=1: keep the exact policy and follow it forward from the first placement's empty start (where play dies, which shapes it uses)
    // MINI_DUMP=FILE: write every state of the first placement as (u32 base-g code of the free cells, f32 value, u8 best move, 255 = none)
    let dump = std::env::var("MINI_DUMP").ok();
    let why = std::env::var("MINI_WHY").map_or(false, |v| v == "1") || dump.is_some(); let mut pol: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
    let t0 = std::time::Instant::now();
    for h in (0..=hmax).rev() {
        let l = &lay[h]; if l.is_empty() { continue; }
        let (v1, v2) = (&val[h + 1], &val[h + 2]); let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let v0: Vec<(f32, u8)> = (0..np * l.len()).into_par_iter().map(|i| { let (p, x) = (i / l.len(), l[i % l.len()] as usize); let b = board(p, x); let mut best = 0f64; let mut bd = 255u8;
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; }
                let v = match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0);
                    let mut bb = a2;
                    for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                        bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * v1[p2 * l1 + pos[x1] as usize] as f64;
                        if g > 2 { bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * v2[p2 * l2 + pos[x2] as usize] as f64; }
                        bb[c] = 0; }
                    if ne == 0 { 0.0 } else { s / ne as f64 } } };
                if v > best { best = v; bd = d as u8; } }
            (best as f32, bd) }).collect();
        if why { pol[h] = v0.iter().map(|x| x.1).collect(); }
        val[h] = v0.into_iter().map(|x| x.0).collect(); if h + 3 <= hmax + 2 && dump.is_none() { val[h + 3] = Vec::new(); }
    }
    println!("{} rows, G = {}, {} fixed tiles, {} free cells, {} placements: {} states, {:.0} s", rows, g, k, n, np, np * per, t0.elapsed().as_secs_f64());
    // value from the empty region with one spawn, per placement
    for p in 0..np { let (mut s, mut ne) = (0f64, 0); for (j, _) in free[p].iter().enumerate() { ne += 1;
        s += 0.9 * val[1][p * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * val[2][p * lay[2].len() + pos[2 * pw[j]] as usize] as f64; }
        println!("  placement {:<34} value from the empty region with one spawn: {:.5}", a[4 + p], s / ne as f64); }

    if let Some(f) = &dump { let mut o: Vec<u8> = Vec::new();
        for h in 0..=hmax { let ln = lay[h].len(); if ln == 0 || val[h].is_empty() { continue; } for i in 0..ln { o.extend((lay[h][i]).to_le_bytes()); o.extend(val[h][i].to_le_bytes()); o.push(pol[h][i]); } }
        std::fs::write(f, &o).unwrap(); println!("dump: {} records of placement {} to {}", o.len() / 9, a[4], f); }
    if why {
        let mut reach: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3]; let alloc = |h: usize| vec![0f32; np * lay[h].len()];
        reach[1] = alloc(1); reach[2] = alloc(2); let ne0 = free[0].len() as f32;
        for j in 0..free[0].len() { reach[1][pos[pw[j]] as usize] += 0.9 / ne0; if g > 2 { reach[2][pos[2 * pw[j]] as usize] += 0.1 / ne0; } }
        let mut win = 0f64; let mut winp = vec![0f64; np]; let mut visp = vec![0f64; np]; let mut chg = 0f64;
        // losses: 0 dead (no move changes the board), 1 every legal move leaves the family, 2 moves stay in the family but none can still win
        let mut loss = [0f64; 3]; let mut lossh: Vec<[f64; 3]> = vec![[0f64; 3]; hmax + 3]; let mut losse = [0f64; 3]; let mut lossp: Vec<[f64; 3]> = vec![[0f64; 3]; np];
        let (mut fullm, mut fulln, mut full1) = (0f64, 0f64, 0f64);
        for h in 0..=hmax { if reach[h].is_empty() { continue; } if reach[h + 1].is_empty() { reach[h + 1] = alloc(h + 1); } if reach[h + 2].is_empty() { reach[h + 2] = alloc(h + 2); }
            let ln = lay[h].len(); let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len()); let cur = std::mem::take(&mut reach[h]);
            for i in 0..np * ln { let r = cur[i] as f64; if r <= 0.0 { continue; } let (p, x) = (i / ln, lay[h][i % ln] as usize); let b = board(p, x); visp[p] += r;
                let empt = free[p].iter().filter(|&&c| b[c] == 0).count();
                let stay = (0..4).filter(|&d| { let a2 = mv(&b, d); a2 != b && code(&a2).is_some() }).count();
                if empt <= 1 { fullm += r; fulln += r * stay as f64; if stay == 1 { full1 += r; } }
                let d = pol[h][i]; if d == 255 { let legal = (0..4).filter(|&d| mv(&b, d) != b).count(); let k = if legal == 0 { 0 } else if stay == 0 { 1 } else { 2 };
                    loss[k] += r; lossh[h][k] += r; losse[k] += r * empt as f64; lossp[p][k] += r; continue; }
                let a2 = mv(&b, d as usize); let Some((p2, _)) = code(&a2) else { win += r * exit(&a2); winp[p] += r * exit(&a2); continue; };
                if p2 != p { chg += r; }
                let mut bb = a2; let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count() as f64;
                for &c in &free[p2] { if a2[c] != 0 { continue; } bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h + 1][p2 * l1 + pos[x1] as usize] += (r * 0.9 / ne) as f32;
                    if g > 2 { bb[c] = 2; let x2 = code(&bb).unwrap().1; reach[h + 2][p2 * l2 + pos[x2] as usize] += (r * 0.1 / ne) as f32; } bb[c] = 0; } } }
        let lt: f64 = loss.iter().sum();
        println!("why: win {:.5}, loss {:.5} (dead board {:.5}, every move leaves the shapes {:.5}, in the shapes but lost {:.5}); shape changes {:.3} a game", win, lt, loss[0], loss[1], loss[2], chg);
        for k in 0..3 { if loss[k] > 0.0 { let mut acc = 0f64; let mut qs = Vec::new(); for h in 0..=hmax { acc += lossh[h][k]; for q in [0.25, 0.5, 0.75] { if qs.len() < 3 && acc >= q * loss[k] && qs.len() == [0.25, 0.5, 0.75].iter().position(|&z| z == q).unwrap() { qs.push(2 * h); } } }
            println!("   loss kind {}: mean empty free cells {:.2}; free-tile sum at the loss, quartiles {:?} (the build needs {})", k, losse[k] / loss[k], qs, 1usize << g); } }
        println!("   boards with at most one empty free cell: {:.3} visits a game, {:.2} moves stay in the shapes on average, a single such move on {:.1}%", fullm, fulln / fullm.max(1e-12), 100.0 * full1 / fullm.max(1e-12));
        let mut o: Vec<usize> = (0..np).collect(); o.sort_by(|&x, &y| visp[y].partial_cmp(&visp[x]).unwrap());
        for &p in o.iter().take(8) { println!("   shape {:<34} visits {:.2} a game, wins from it {:.4}, losses in it {:.4} {:.4} {:.4}", a[4 + p], visp[p], winp[p], lossp[p][0], lossp[p][1], lossp[p][2]); }
    }
}
