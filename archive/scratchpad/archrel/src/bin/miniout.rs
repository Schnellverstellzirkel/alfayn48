//! miniout (Lean agent, 2026-11-25): the lab test of exit values (IDEAS_1125 Lean idea 1).
//! Every exact table of the player counts a move that leaves its list as 0, so its values are lower bounds and its moves
//! near the list edge are pulled inward. Here, on a small board (ROWS rows by 4 columns), the full game of a stage is solved
//! exactly over every placement of the fixed tiles (the "true" game), then a narrow list of placements (those carrying a
//! fraction F of the exact player's visits) is solved with a list exit worth c, and the narrow player (its argmax on its
//! list, exact play elsewhere) is evaluated exactly in the full game. The loss V* - V(pi) shows what the exit value costs.
//!   miniout ROWS G W FIXED START
//! FIXED: exponents of the fixed tiles (distinct, all >= G, one of them G), START: their cells at the start (comma lists).
//! Free cells hold tiles under 2^G. A second 2^G next to the fixed 2^G is the goal (worth 1), a second 2^G elsewhere is
//! worth W, any other tile of 2^G or more formed is worth 0, a board with no move is worth 0.
//! MO_F (default 0.5,0.8,0.95,0.99): the visit fractions of the narrow lists. MO_C (default 0,0.25,0.5,0.75,1): the exit
//! values; the oracle (the exact value of the exit afterstate) is always run as well.
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let w: f64 = a[3].parse().unwrap();
    let fx: Vec<u8> = a[4].split(',').map(|x| x.parse().unwrap()).collect(); let st: Vec<usize> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    let fr: Vec<f64> = std::env::var("MO_F").unwrap_or("0.5,0.8,0.95,0.99".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let cs: Vec<f64> = std::env::var("MO_C").unwrap_or("0,0.25,0.5,0.75,1".into()).split(',').map(|x| x.parse().unwrap()).collect();
    assert!(g >= 3 && fx.iter().all(|&e| e as usize >= g) && fx.iter().any(|&e| e as usize == g) && st.len() == fx.len());
    let nc = rows * 4; let k = fx.len(); let n = nc - k;
    let mut pls: Vec<Vec<usize>> = Vec::new();
    for code in 0..nc.pow(k as u32) { let mut c = code; let mut v = Vec::new(); for _ in 0..k { v.push(c % nc); c /= nc; } v.reverse();
        if (0..k).all(|i| (0..i).all(|j| v[i] != v[j])) { pls.push(v); } }
    let np = pls.len(); let key = |cells: &[usize]| cells.iter().fold(0usize, |s, &c| s * nc + c);
    let mut pidx = vec![u32::MAX; nc.pow(k as u32)]; for (p, pl) in pls.iter().enumerate() { pidx[key(pl)] = p as u32; }
    let free: Vec<Vec<usize>> = pls.iter().map(|pl| (0..nc).filter(|c| !pl.contains(c)).collect()).collect();
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..4).map(|c| 4 * r + c).collect()).collect(),
        1 => (0..rows).map(|r| (0..4).rev().map(|c| 4 * r + c).collect()).collect(),
        2 => (0..4).map(|c| (0..rows).map(|r| 4 * r + c).collect()).collect(),
        _ => (0..4).map(|c| (0..rows).rev().map(|r| 4 * r + c).collect()).collect() } };
    let ln: Vec<Vec<Vec<usize>>> = (0..4).map(lines).collect();
    let mv = |b: &[u8; 16], d: usize| -> [u8; 16] { let mut o = [0u8; 16];
        for l in &ln[d] { let mut out: Vec<u8> = Vec::with_capacity(4); let mut last_merged = true;
            for &c in l { let e = b[c]; if e == 0 { continue; }
                if !last_merged && *out.last().unwrap() == e { *out.last_mut().unwrap() = e + 1; last_merged = true; } else { out.push(e); last_merged = false; } }
            for (i, &c) in l.iter().enumerate() { o[c] = if i < out.len() { out[i] } else { 0 }; } }
        o };
    // the state of a board: each fixed tile once, no other tile of 2^G or more
    let code = |b: &[u8; 16]| -> Option<(usize, usize)> { let mut cells = [usize::MAX; 8];
        for c in 0..nc { let e = b[c]; if e as usize >= g { match fx.iter().position(|&f| f == e) { Some(i) if cells[i] == usize::MAX => cells[i] = c, _ => return None } } }
        if cells[..k].iter().any(|&c| c == usize::MAX) { return None; }
        let p = pidx[key(&cells[..k])] as usize; let mut x = 0usize; for (j, &c) in free[p].iter().enumerate() { x += b[c] as usize * pw[j]; } Some((p, x)) };
    let adj = |x: usize, y: usize| (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1;
    // a board outside every state: the goal (two 2^G next to each other, the other fixed tiles once each) = 1, two 2^G apart = W, else 0
    let goal = |b: &[u8; 16]| -> f64 { let mut cnt = [0usize; 16]; let mut gc = Vec::new();
        for c in 0..nc { let e = b[c] as usize; if e >= g { cnt[e] += 1; if e == g { gc.push(c); } } }
        if cnt[g] != 2 || fx.iter().any(|&e| e as usize != g && cnt[e as usize] != 1) || (g..16).any(|e| cnt[e] > 0 && !fx.contains(&(e as u8))) { return 0.0; }
        if adj(gc[0], gc[1]) { 1.0 } else { w } };
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    let hof: Vec<u16> = (0..per).into_par_iter().map(|x| { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } h as u16 }).collect();
    for x in 0..per { lay[hof[x] as usize].push(x as u32); }
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let board = |p: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; for (i, &c) in pls[p].iter().enumerate() { b[c] = fx[i]; } let mut y = x; for &c in &free[p] { b[c] = (y % g) as u8; y /= g; } b };
    // the spawn mean of an afterstate in a model: inm = placements in the model, ex = value of a list exit, v = the model's values
    let q = |a2: &[u8; 16], inm: &[bool], ex: &(dyn Fn(&[u8; 16]) -> f64 + Sync), v: &Vec<Vec<f32>>| -> f64 {
        match code(a2) { None => goal(a2), Some((p2, x2)) => if !inm[p2] { ex(a2) } else {
            let h2 = hof[x2] as usize; let (l1, l2) = (lay[h2 + 1].len(), lay[h2 + 2].len()); let (mut s, mut ne) = (0f64, 0usize);
            for (j, &c) in free[p2].iter().enumerate() { if a2[c] != 0 { continue; } ne += 1;
                s += 0.9 * v[h2 + 1][p2 * l1 + pos[x2 + pw[j]] as usize] as f64 + 0.1 * v[h2 + 2][p2 * l2 + pos[x2 + 2 * pw[j]] as usize] as f64; }
            s / ne as f64 } } };
    // solve a model by layers; ch(p, x, b) = Some(d) forces the move d at that state (a fixed policy), None = the best move
    let solve = |inm: &[bool], ex: &(dyn Fn(&[u8; 16]) -> f64 + Sync), ch: &(dyn Fn(usize, usize, &[u8; 16]) -> Option<usize> + Sync)| -> Vec<Vec<f32>> {
        let mut v: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect(); let ps: Vec<usize> = (0..np).filter(|&p| inm[p]).collect();
        for h in (0..=hmax).rev() { let l = &lay[h]; if l.is_empty() { continue; } let nl = l.len();
            let out: Vec<(usize, f32)> = (0..ps.len() * nl).into_par_iter().map(|i| { let (p, x) = (ps[i / nl], l[i % nl] as usize); let b = board(p, x);
                let val = match ch(p, x, &b) { Some(d) => q(&mv(&b, d), inm, ex, &v),
                    None => { let mut best = 0f64; for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; } let t = q(&a2, inm, ex, &v); if t > best { best = t; } } best } };
                (p * nl + i % nl, val as f32) }).collect();
            for (j, x) in out { v[h][j] = x; } }
        v };
    let argmax = |b: &[u8; 16], inm: &[bool], ex: &(dyn Fn(&[u8; 16]) -> f64 + Sync), v: &Vec<Vec<f32>>| -> Option<usize> { let mut bd = None; let mut bq = -1f64;
        for d in 0..4 { let a2 = mv(b, d); if a2 == *b { continue; } let t = q(&a2, inm, ex, v); if t > bq { bq = t; bd = Some(d); } } bd };
    let p0 = pidx[key(&st)] as usize;
    let start = |v: &Vec<Vec<f32>>| -> f64 { let mut s = 0f64; for j in 0..n { s += 0.9 * v[1][p0 * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * v[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] as f64; } s / n as f64 };
    let all = vec![true; np]; let none_ex = |_: &[u8; 16]| 0.0; let free_ch = |_: usize, _: usize, _: &[u8; 16]| None;
    let t0 = std::time::Instant::now(); let vs = solve(&all, &none_ex, &free_ch); let vstar = start(&vs);
    println!("{} rows, G = {}, fixed {:?} from cells {:?}, W {}: {} placements, {} states; exact value {:.6} ({:.0} s)", rows, g, fx, st, w, np, np * per, vstar, t0.elapsed().as_secs_f64());
    // visits of the exact player from the start, per placement
    let mut mass: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
    for j in 0..n { mass[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / n as f32; mass[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / n as f32; }
    let mut visits = vec![0f64; np];
    for h in 0..=hmax { let nl = lay[h].len(); if nl == 0 { continue; } let live: Vec<usize> = (0..np * nl).filter(|&i| mass[h][i] > 0.0).collect();
        for &i in &live { visits[i / nl] += mass[h][i] as f64; }
        let moves: Vec<Vec<(usize, usize, f32)>> = live.par_iter().map(|&i| { let (p, x) = (i / nl, lay[h][i % nl] as usize); let b = board(p, x); let m = mass[h][i];
            let Some(d) = argmax(&b, &all, &none_ex, &vs) else { return Vec::new() }; let a2 = mv(&b, d);
            let Some((p2, x2)) = code(&a2) else { return Vec::new() }; let h2 = hof[x2] as usize; let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count() as f32;
            let mut o = Vec::new(); for (j, &c) in free[p2].iter().enumerate() { if a2[c] != 0 { continue; }
                o.push((h2 + 1, p2 * lay[h2 + 1].len() + pos[x2 + pw[j]] as usize, 0.9 * m / ne)); o.push((h2 + 2, p2 * lay[h2 + 2].len() + pos[x2 + 2 * pw[j]] as usize, 0.1 * m / ne)); }
            o }).collect();
        for o in moves { for (hh, j, m) in o { mass[hh][j] += m; } } }
    drop(mass);
    let tot: f64 = visits.iter().sum(); let mut ord: Vec<usize> = (0..np).collect(); ord.sort_by(|&x, &y| visits[y].partial_cmp(&visits[x]).unwrap());
    let reached = visits.iter().filter(|&&x| x > 0.0).count();
    println!("exact player: {:.3} visits a game over {} reached placements", tot, reached);
    for &f in &fr { let mut inn = vec![false; np]; let mut cum = 0f64; let mut kept = 0usize;
        for &p in &ord { if cum >= f * tot { break; } inn[p] = true; cum += visits[p]; kept += 1; }
        println!("== list of {} placements ({:.1}% of the reached ones), {:.4} of the visits", kept, 100.0 * kept as f64 / reached as f64, cum / tot);
        let mut arms: Vec<(String, Box<dyn Fn(&[u8; 16]) -> f64 + Sync + '_>)> = cs.iter().map(|&c| (format!("exit {:.2}", c), Box::new(move |_: &[u8; 16]| c) as Box<dyn Fn(&[u8; 16]) -> f64 + Sync + '_>)).collect();
        { let vsr = &vs; let allr = &all; let qr = &q; arms.push(("exit exact".into(), Box::new(move |a2: &[u8; 16]| qr(a2, allr, &|_: &[u8; 16]| 0.0, vsr)))); }
        for (name, ex) in &arms { let vn = solve(&inn, ex.as_ref(), &free_ch); let vin = start(&vn);
            let ch = |p: usize, _x: usize, b: &[u8; 16]| -> Option<usize> { if inn[p] { argmax(b, &inn, ex.as_ref(), &vn) } else { None } };
            let vp = solve(&all, &none_ex, &ch); let vpi = start(&vp);
            println!("  {}: value inside the list {:.6}; the list's player in the full game {:.6}, loss {:.6}", name, vin, vpi, vstar - vpi); }
    }
}
