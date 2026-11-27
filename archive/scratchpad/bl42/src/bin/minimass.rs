//! minimass: the envelope experiment on the small free-table game of minifree (R rows by 4 columns, K anonymous
//! blocks that slide and never merge, the other cells hold tiles below 2^G, the goal is a tile 2^G).
//! It solves the game exactly, builds noisy guides, and measures how much win probability is lost when only an
//! envelope of states (the states that play reaches with a probability above a threshold) is stored and solved.
//!   minimass ROWS G K CACHE TASK [ARGS]
//! TASK: main (exact solve with the guides, writes CACHE) | chk (checks) | m12 (M1 and M2) | m3 [--sig 0,1,2] [--del 0,1]
//! [--thr 1e-6,1e-8,1e-10] [--tc 1] [--it2] [--m4] (M3b, M3c with --it2, M4 with --m4)
use rayon::prelude::*;
const W: u8 = 15;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rows: usize = a[1].parse().unwrap(); let g: usize = a[2].parse().unwrap(); let k: usize = a[3].parse().unwrap();
    let cache = a[4].clone(); let task = a[5].clone();
    let lite = a.iter().any(|x| x == "--lite"); // --lite: no guides, the cache holds the best moves only
    let cols: usize = a.iter().position(|x| x == "--cols").map_or(4, |i| a[i + 1].parse().unwrap()); let nc = rows * cols; let n = nc - k;
    let masks: Vec<u32> = (0u32..1 << nc).filter(|m| m.count_ones() as usize == k).collect(); let nm = masks.len();
    let mut midx = vec![u32::MAX; 1 << nc]; for (i, &m) in masks.iter().enumerate() { midx[m as usize] = i as u32; }
    let pw: Vec<usize> = (0..=n).map(|j| g.pow(j as u32)).collect(); let per = pw[n];
    let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
    let lines = |d: usize| -> Vec<Vec<usize>> { match d {
        0 => (0..rows).map(|r| (0..cols).map(|c| cols * r + c).collect()).collect(),
        1 => (0..rows).map(|r| (0..cols).rev().map(|c| cols * r + c).collect()).collect(),
        2 => (0..cols).map(|c| (0..rows).map(|r| cols * r + c).collect()).collect(),
        _ => (0..cols).map(|c| (0..rows).rev().map(|r| cols * r + c).collect()).collect() } };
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
    let t0 = std::time::Instant::now();
    assert!(g >= 3 && lay[0].len() == 1);
    // --- the exact solve with the noisy guides ---------------------------------------------------------------------
    // guide j: guide(a) = exact(a) + SIG[j] * z(a), z(a) a fixed standard normal deviate from a hash of the afterstate a.
    // A move that makes the goal tile is worth 1 in every guide (no noise: the win is on the board).
    const SIG: [f64; 3] = [0.01, 0.03, 0.10]; const DEL: [f64; 2] = [0.02, 0.05];
    let znorm = |m2: usize, x2: usize| -> f64 { let mut s = ((m2 as u64) << 40 | x2 as u64).wrapping_mul(0xD6E8FEB86659FD93);
        let mut nx = || { s = s.wrapping_add(0x9E3779B97F4A7C15); let mut z = s; z = (z ^ z >> 30).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ z >> 27).wrapping_mul(0x94D049BB133111EB); z ^ z >> 31 };
        let u1 = ((nx() >> 11) as f64 + 0.5) / (1u64 << 53) as f64; let u2 = ((nx() >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos() };
    // the spawns after the afterstate a2 of code x: (position in the next layer with a 2, position two layers up with a 4)
    let spawns = |a2: &[u8; 16], x: usize| -> ([(u32, u32); 12], usize) { let mut s = [(0u32, 0u32); 12]; let (mut ne, mut j) = (0, 0);
        for c in 0..nc { if a2[c] == W { continue; } if a2[c] == 0 { s[ne] = (pos[x + pw[j]], pos[x + 2 * pw[j]]); ne += 1; } j += 1; }
        (s, ne) };
    #[derive(Clone, Copy)] struct Ev { v: f32, pb: u8, gm: [u8; 3], vg: [f32; 3] }
    let eval = |b: &[u8; 16], v1: &[f32], v2: &[f32], g1: &[Vec<f32>; 3], g2: &[Vec<f32>; 3], l1: usize, l2: usize| -> Ev {
        let mut q = [-1f64; 4]; let mut z = [0f64; 4]; let mut sp = [([(0u32, 0u32); 12], 0usize, 0usize); 4]; // spawns, count (0: a win), layout
        let (mut best, mut bd) = (-1f64, 0usize);
        for d in 0..4 { let a2 = mv(b, d); if a2 == *b { continue; }
            match code(&a2) { None => { q[d] = 1.0; }, Some((m2, x2)) => { let (s, ne) = spawns(&a2, x2); let mut t = 0f64;
                for &(i1, i2) in &s[..ne] { t += 0.9 * v1[m2 * l1 + i1 as usize] as f64 + 0.1 * v2[m2 * l2 + i2 as usize] as f64; }
                q[d] = t / ne as f64; z[d] = znorm(m2, x2); sp[d] = (s, ne, m2); } }
            if q[d] > best { best = q[d]; bd = d; } }
        let mut e = Ev { v: best.max(0.0) as f32, pb: bd as u8, gm: [0; 3], vg: [0.0; 3] };
        if best < 0.0 || lite { return e; }
        for j in 0..3 { let (mut gb, mut gd) = (f64::MIN, 0usize);
            for d in 0..4 { if q[d] >= 0.0 { let x = q[d] + SIG[j] * z[d]; if x > gb { gb = x; gd = d; } } }
            for d in 0..4 { if q[d] >= 0.0 { let x = q[d] + SIG[j] * z[d]; if x >= gb - DEL[0] { e.gm[j] |= 1 << d; } if x >= gb - DEL[1] { e.gm[j] |= 16 << d; } } }
            e.pb |= (gd as u8) << (2 + 2 * j);
            let (s, ne, m2) = &sp[gd]; e.vg[j] = if *ne == 0 { 1.0 } else { let mut t = 0f64;
                for &(i1, i2) in &s[..*ne] { t += 0.9 * g1[j][m2 * l1 + i1 as usize] as f64 + 0.1 * g2[j][m2 * l2 + i2 as usize] as f64; } (t / *ne as f64) as f32 }; }
        e };
    // cache file: polb, gm[0], gm[1], gm[2] for each layer, from the last layer down. polb: best move (bits 0-1) and greedy move
    // of guide j (bits 2+2j, 3+2j). gm[j]: moves of guide j within DEL[0] (low 4 bits) and DEL[1] (high 4 bits) of its best
    let mut head = [0f64; 5]; // best layout, optimum, value of the three greedy guide policies
    use std::io::{Read, Seek, Write};
    if task == "main" {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&cache).unwrap()); f.write_all(&[0u8; 40]).unwrap();
        let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3]; let mut vg: Vec<[Vec<f32>; 3]> = (0..hmax + 3).map(|_| [Vec::new(), Vec::new(), Vec::new()]).collect();
        for h in (0..=hmax).rev() { let l = &lay[h]; if l.is_empty() { continue; } let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
            let r: Vec<Ev> = (0..nm * l.len()).into_par_iter().map(|i| eval(&board(i / l.len(), l[i % l.len()] as usize), &val[h + 1], &val[h + 2], &vg[h + 1], &vg[h + 2], l1, l2)).collect();
            val[h] = r.iter().map(|x| x.v).collect(); f.write_all(&r.iter().map(|x| x.pb).collect::<Vec<u8>>()).unwrap();
            if !lite { for j in 0..3 { f.write_all(&r.iter().map(|x| x.gm[j]).collect::<Vec<u8>>()).unwrap(); vg[h][j] = r.iter().map(|x| x.vg[j]).collect(); } }
            if h + 3 <= hmax + 2 { val[h + 3] = Vec::new(); vg[h + 3] = [Vec::new(), Vec::new(), Vec::new()]; } }
        let st = |v1: &[f32], v2: &[f32], mi: usize| -> f64 { (0..n).map(|j| 0.9 * v1[mi * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * v2[mi * lay[2].len() + pos[2 * pw[j]] as usize] as f64).sum::<f64>() / n as f64 };
        let mut v: Vec<(f64, usize)> = (0..nm).map(|mi| (st(&val[1], &val[2], mi), mi)).collect(); v.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
        head[0] = v[0].1 as f64; head[1] = v[0].0; if !lite { for j in 0..3 { head[2 + j] = st(&vg[1][j], &vg[2][j], v[0].1); } }
        f.seek(std::io::SeekFrom::Start(0)).unwrap(); for x in head { f.write_all(&x.to_le_bytes()).unwrap(); } f.flush().unwrap();
        println!("exact solve with the guides: {:.0} s, cache written to {}", t0.elapsed().as_secs_f64(), cache);
    } else { let mut f = std::fs::File::open(&cache).unwrap(); let mut hb = [0u8; 8];
        for x in head.iter_mut() { f.read_exact(&mut hb).unwrap(); *x = f64::from_le_bytes(hb); } }
    // reads one table of the cache: 0 = polb, 1 + j = gm[j]
    let rd = |which: usize| -> Vec<Vec<u8>> { let mut f = std::fs::File::open(&cache).unwrap(); f.seek(std::io::SeekFrom::Start(40)).unwrap(); let mut t = vec![Vec::new(); hmax + 3];
        for h in (0..=hmax).rev() { let sz = nm * lay[h].len(); for w in 0..if lite { 1 } else { 4 } { if w == which { t[h] = vec![0u8; sz]; f.read_exact(&mut t[h]).unwrap(); } else { f.seek(std::io::SeekFrom::Current(sz as i64)).unwrap(); } } }
        t };
    let sigs: Vec<usize> = a.iter().position(|x| x == "--sig").map_or(vec![0, 1, 2], |i| a[i + 1].split(',').map(|x| x.parse().unwrap()).collect());
    let flag = |f: &str| a.iter().any(|x| x == f);
    let polb = if task == "m12" || task == "chk" || (task == "sc" && !flag("--nosolve")) || flag("--m4") { rd(0) } else { Vec::new() };
    let mi0 = head[0] as usize; let all = (nm * per) as f64;
    let show = |m: u32| (0..rows).map(|r| (0..cols).map(|c| if m >> (cols * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/");
    println!("{} rows, G = {}, {} blocks: {} states. Best start layout {} with one spawn: optimum {:.6}", rows, g, k, nm * per, show(masks[mi0]), head[1]);
    if !lite { println!("M3a. exact value of the greedy policy of the noisy guide from that start: sigma {} -> {:.6} | sigma {} -> {:.6} | sigma {} -> {:.6}", SIG[0], head[2], SIG[1], head[3], SIG[2], head[4]); }
    if task == "main" || task == "none" { return; }
    // --- forward: the exact probability of visiting each state from the start layout with one spawn -----------------
    // kept(h, i): 4-bit set of moves of the state; its mass is split equally among the legal moves of the set.
    // absorb(h, i): true when the state is outside the table: its mass leaves the game there (counted in `left`).
    // sink(h, masses of layer h) is called once per layer. Returns (mass that wins, mass that dies, mass that left).
    const NONE: u32 = u32::MAX; const WIN: u32 = u32::MAX - 1;
    let forward = |kept: &(dyn Fn(usize, usize) -> u8 + Sync), absorb: Option<&(dyn Fn(usize, usize) -> bool + Sync)>, sink: &mut dyn FnMut(usize, &[f64])| -> (f64, f64, f64) {
        let mut am: Vec<Vec<f64>> = vec![Vec::new(); hmax + 3]; am[0] = vec![0.0; nm]; am[0][mi0] = 1.0; // mass of the afterstates
        let (mut win, mut dead, mut left) = (0f64, 0f64, 0f64);
        for h in 1..=hmax { let len = lay[h].len(); if len == 0 { continue; }
            let a1 = &am[h - 1]; let a2: &[f64] = if h >= 2 { &am[h - 2] } else { &[] }; let (l1, l2) = (lay[h - 1].len(), if h >= 2 { lay[h - 2].len() } else { 0 });
            // a state with a 2 on a cell comes from the afterstate without it (0.9 / empty cells), same with a 4 (0.1)
            let mut mass: Vec<f64> = (0..nm * len).into_par_iter().map(|i| { let (mi, x) = (i / len, lay[h][i % len] as usize);
                let (mut y, mut ne, mut s1, mut s2) = (x, 1usize, 0f64, 0f64);
                for j in 0..n { let e = y % g; y /= g;
                    if e == 0 { ne += 1; } else if e == 1 { if !a1.is_empty() { s1 += a1[mi * l1 + pos[x - pw[j]] as usize]; } }
                    else if e == 2 && !a2.is_empty() { s2 += a2[mi * l2 + pos[x - 2 * pw[j]] as usize]; } }
                (0.9 * s1 + 0.1 * s2) / ne as f64 }).collect();
            if let Some(ab) = absorb { left += mass.par_iter_mut().enumerate().map(|(i, m)| if *m > 0.0 && ab(h, i) { let t = *m; *m = 0.0; t } else { 0.0 }).sum::<f64>(); }
            sink(h, &mass);
            let mut a = vec![0f64; nm * len]; const BLK: usize = 1 << 21;
            for i0 in (0..mass.len()).step_by(BLK) { let i1 = (i0 + BLK).min(mass.len());
            let tg: Vec<[u32; 4]> = (i0..i1).into_par_iter().map(|i| { let m = mass[i]; let mut t = [NONE; 4]; if m == 0.0 { return t; }
                let b = board(i / len, lay[h][i % len] as usize); let mk = kept(h, i);
                for d in 0..4 { if mk >> d & 1 == 0 { continue; } let a2 = mv(&b, d); if a2 == b { continue; }
                    t[d] = match code(&a2) { None => WIN, Some((m2, x2)) => (m2 * len) as u32 + pos[x2] }; }
                t }).collect();
            for i in i0..i1 { let m = mass[i]; if m == 0.0 { continue; } let t = &tg[i - i0];
                let nk = t.iter().filter(|&&x| x != NONE).count(); if nk == 0 { dead += m; continue; } let sh = m / nk as f64;
                for d in 0..4 { if t[d] == NONE { continue; } if t[d] == WIN { win += sh; } else { a[t[d] as usize] += sh; } } } }
            am[h] = a; if h >= 2 { am[h - 2] = Vec::new(); } }
        (win, dead, left) };
    // --- solve: backward induction inside nested sets of states, nt sets at once ------------------------------------
    // cls(h, i) = c: the state is inside set t for every t >= c (c >= nt: outside all). moves(h, i, t): the moves
    // allowed in set t (15: all). pay = (value of a win, of a dead board, of a state outside the set).
    // keep = (table, t): receives, per state, for set t, the moves within `delta` of the best (low 4 bits) and the best move (bits 4-5).
    // Returns the value at the start (best layout, one spawn) for each set.
    const NT: usize = 9;
    // front: frontier mode for `keep`: the best is taken among the moves whose successors are all inside the set, and every
    // move with a successor outside the set is kept too.
    let solve_f = |front: bool, nt: usize, cls: &(dyn Fn(usize, usize) -> u8 + Sync), moves: &(dyn Fn(usize, usize, usize) -> u8 + Sync), pay: (f32, f32, f32), delta: f64, mut keep: Option<(&mut Vec<Vec<u8>>, usize)>| -> Vec<f64> {
        let mut v: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
        for h in (1..=hmax).rev() { let len = lay[h].len(); if len == 0 { continue; }
            let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len()); let (v1, v2) = (&v[h + 1], &v[h + 2]);
            let mut out = vec![pay.2; nm * len * nt]; let mut kb = vec![0u8; nm * len * nt];
            out.par_chunks_mut(nt).zip(kb.par_chunks_mut(nt)).enumerate().for_each(|(i, (o, kbo))| { let c = cls(h, i) as usize; if c >= nt { return; }
                let b = board(i / len, lay[h][i % len] as usize);
                let mut mk = [0u8; NT]; let mut un = 0u8; for t in c..nt { mk[t] = moves(h, i, t); un |= mk[t]; }
                let mut q = [[0f64; NT]; 4]; let mut legal = 0u8; let mut fr = [0u8; NT];
                for d in 0..4 { if un >> d & 1 == 0 { continue; } let a2 = mv(&b, d); if a2 == b { continue; } legal |= 1 << d;
                    match code(&a2) { None => { for t in c..nt { q[d][t] = pay.0 as f64; } }, Some((m2, x2)) => { let (s, ne) = spawns(&a2, x2);
                        for &(i1, i2) in &s[..ne] { let (p1, p2) = ((m2 * l1 + i1 as usize) * nt, (m2 * l2 + i2 as usize) * nt);
                            if front { let (c1, c2) = (cls(h + 1, p1 / nt) as usize, cls(h + 2, p2 / nt) as usize); for t in c..nt { if c1 > t || c2 > t { fr[t] |= 1 << d; } } }
                            for t in c..nt { q[d][t] += 0.9 * v1[p1 + t] as f64 + 0.1 * v2[p2 + t] as f64; } }
                        for t in c..nt { q[d][t] /= ne as f64; } } } }
                for t in c..nt { let (mut best, mut bd) = (f64::MIN, 4usize);
                    for d in 0..4 { if (legal & mk[t]) >> d & 1 == 1 && q[d][t] > best { best = q[d][t]; bd = d; } }
                    if bd == 4 { o[t] = pay.1; continue; } o[t] = best as f32; kbo[t] = (bd as u8) << 4;
                    let mut bk = best; if front { bk = f64::MIN; for d in 0..4 { if (legal & mk[t] & !fr[t]) >> d & 1 == 1 && q[d][t] > bk { bk = q[d][t]; } } kbo[t] |= legal & mk[t] & fr[t]; }
                    for d in 0..4 { if (legal & mk[t] & !fr[t]) >> d & 1 == 1 && q[d][t] >= bk - delta { kbo[t] |= 1 << d; } } } });
            v[h] = out; if let Some(kp) = keep.as_mut() { kp.0[h] = kb.chunks(nt).map(|c| c[kp.1]).collect(); }
            if h + 3 <= hmax + 2 { v[h + 3] = Vec::new(); } }
        (0..nt).map(|t| (0..n).map(|j| 0.9 * v[1][(mi0 * lay[1].len() + pos[pw[j]] as usize) * nt + t] as f64 + 0.1 * v[2][(mi0 * lay[2].len() + pos[2 * pw[j]] as usize) * nt + t] as f64).sum::<f64>() / n as f64).collect() };
    let solve = |nt: usize, cls: &(dyn Fn(usize, usize) -> u8 + Sync), moves: &(dyn Fn(usize, usize, usize) -> u8 + Sync), pay: (f32, f32, f32), delta: f64, keep: Option<(&mut Vec<Vec<u8>>, usize)>| -> Vec<f64> { solve_f(false, nt, cls, moves, pay, delta, keep) };
    let pct = |c: u64| 100.0 * c as f64 / all;
    let el = || t0.elapsed().as_secs_f64();
    if task == "chk" {
        // all moves kept, threshold 0: the envelope is every state that play can reach; its solution must be the optimum
        let mut cl: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut cnt = 0u64;
        let r = forward(&|_, _| 15, None, &mut |h, m| { cl[h] = m.par_iter().map(|&x| if x > 0.0 { 0u8 } else { 255 }).collect(); cnt += cl[h].iter().filter(|&&c| c == 0).count() as u64; });
        println!("chk forward, all moves kept: {} states reached ({:.4}%), win {:.6} + dead {:.6} = {:.9}, {:.0} s", cnt, pct(cnt), r.0, r.1, r.0 + r.1, el());
        let v = solve(1, &|h, i| cl[h][i], &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, None);
        println!("chk solve inside the reached states, outside worth 0: {:.6} (optimum {:.6}), {:.0} s", v[0], head[1], el());
        let r = forward(&|h, i| 1 << (polb[h][i] & 3), None, &mut |_, _| {});
        println!("chk forward, best move only: win {:.6} + dead {:.6} = {:.9} (optimum {:.6}), {:.0} s", r.0, r.1, r.0 + r.1, head[1], el());
    }
    if task == "m12" {
        let thr: Vec<f64> = (4..=12).map(|k| 10f64.powi(-k)).collect(); let nt = thr.len();
        let mut cl: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut cnt = vec![0u64; nt + 1]; // cnt[nt]: above 0 and below the last threshold
        let r = forward(&|h, i| 1 << (polb[h][i] & 3), None, &mut |h, m| {
            cl[h] = m.par_iter().map(|&x| if x == 0.0 { 255u8 } else { thr.iter().position(|&t| x > t).unwrap_or(nt) as u8 }).collect();
            for &c in &cl[h] { if c != 255 { cnt[c as usize] += 1; } } });
        let reach: u64 = cnt.iter().sum();
        println!("M1. forward under the optimal policy (one best move per state): win {:.6} + dead {:.6} = {:.9}; states with a visit probability above 0: {} ({:.4}%), {:.0} s", r.0, r.1, r.0 + r.1, reach, pct(reach), el());
        // M2, and the probability of leaving E_t computed backward (cross-check of the forward one), three thresholds at a time
        let (mut v2, mut lb, mut wb) = (Vec::new(), Vec::new(), Vec::new());
        for c0 in (0..nt).step_by(3) { let n3 = (nt - c0).min(3);
            v2.extend(solve(n3, &|h, i| cl[h][i].saturating_sub(c0 as u8), &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, None));
            lb.extend(solve(n3, &|h, i| cl[h][i].saturating_sub(c0 as u8), &|h, i, _| 1 << (polb[h][i] & 3), (0.0, 0.0, 1.0), 0.0, None));
            if flag("--back") { wb.extend(solve(n3, &|h, i| cl[h][i].saturating_sub(c0 as u8), &|h, i, _| 1 << (polb[h][i] & 3), (1.0, 0.0, 0.0), 0.0, None)); } }
        println!("M2 solved, {:.0} s", el());
        println!("M1 and M2. E_t = states with a visit probability above t under the optimal policy. Optimum {:.6}", head[1]);
        println!("        t        states  share of all   P(leave E_t)  same, backward   win inside E_t, optimal policy   M2 value inside E_t (all moves)   loss of M2");
        let mut cum = 0u64;
        for t in 0..nt { cum += cnt[t];
            let f = if flag("--back") { (wb[t], 0.0, f64::NAN) } else { forward(&|h, i| 1 << (polb[h][i] & 3), Some(&|h, i| cl[h][i] as usize > t), &mut |_, _| {}) };
            println!("   {:6.0e}  {:11}  {:10.5}%   {:12.5e}   {:12.5e}   {:.6}                         {:.6}                          {:.6}", thr[t], cum, pct(cum), f.2, lb[t], f.0, v2[t], head[1] - v2[t]); }
        println!("M1 and M2 done, {:.0} s", el());
    }
    if task == "m3" {
        // M3b: envelope of a noisy guide. Arguments: --sig LIST (guides), --del LIST (indices in DEL), --tc T (index of the
        // threshold used by --it2 and --m4), --it2 (M3c: one iteration more), --m4 (M4: the combined player).
        let thr: Vec<f64> = a.iter().position(|x| x == "--thr").map_or(vec![1e-6, 1e-8, 1e-10], |i| a[i + 1].split(',').map(|x| x.parse().unwrap()).collect()); let nt = thr.len();
        assert!(nt <= NT && thr.windows(2).all(|w| w[0] > w[1]));
        let dels: Vec<usize> = a.iter().position(|x| x == "--del").map_or(vec![0, 1], |i| a[i + 1].split(',').map(|x| x.parse().unwrap()).collect());
        let tc: usize = a.iter().position(|x| x == "--tc").map_or(1, |i| a[i + 1].parse().unwrap());
        for &j in &sigs { let gmj = rd(1 + j);
            for &dd in &dels { let mut cl: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut cnt = vec![0u64; nt + 1];
                let r = forward(&|h, i| gmj[h][i] >> (4 * dd) & 15, None, &mut |h, m| {
                    cl[h] = m.par_iter().map(|&x| if x == 0.0 { 255u8 } else { thr.iter().position(|&t| x > t).unwrap_or(nt) as u8 }).collect();
                    for &c in &cl[h] { if c != 255 { cnt[c as usize] += 1; } } });
                let reach: u64 = cnt.iter().sum(); let mut kb: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
                let v = solve(nt, &|h, i| cl[h][i], &|_, _, _| 15, (1.0, 0.0, 0.0), DEL[dd], Some((&mut kb, tc)));
                println!("M3b sigma {} delta {}: player that splits equally among the kept moves wins {:.6}; states with mass above 0: {} ({:.4}%), {:.0} s", SIG[j], DEL[dd], r.0, reach, pct(reach), el());
                let mut cum = 0u64;
                for t in 0..nt { cum += cnt[t]; println!("M3b  sigma {:4}  delta {:4}  t {:6.0e}  states {:11}  share {:9.5}%  value inside {:.6}  loss {:.6}", SIG[j], DEL[dd], thr[t], cum, pct(cum), v[t], head[1] - v[t]); }
                if flag("--m4") { // inside E_tc the best move of the envelope solution, outside the greedy move of the guide
                    let vc = solve(1, &|_, _| 0, &|h, i, _| if cl[h][i] as usize <= tc { 1 << (kb[h][i] >> 4 & 3) } else { 1 << (polb[h][i] >> (2 + 2 * j) & 3) }, (1.0, 0.0, 0.0), 0.0, None);
                    println!("M4   sigma {:4}  delta {:4}  t {:6.0e}  combined player (envelope policy inside, greedy guide outside): {:.6}  loss {:.6} | envelope alone {:.6} | greedy guide alone {:.6}, {:.0} s", SIG[j], DEL[dd], thr[tc], vc[0], head[1] - vc[0], v[tc], head[2 + j], el()); }
                if flag("--it2") { // the kept moves: inside E_tc those within delta of the best of the envelope solution, outside those of the guide
                    for h in 0..=hmax { for i in 0..kb[h].len() { kb[h][i] = if cl[h][i] as usize <= tc { kb[h][i] & 15 } else { gmj[h][i] >> (4 * dd) & 15 }; } }
                    cl = Vec::new(); let mut cl2: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut c2 = 0u64;
                    let r2 = forward(&|h, i| kb[h][i], None, &mut |h, m| { cl2[h] = m.par_iter().map(|&x| if x > thr[tc] { 0u8 } else { 255 }).collect(); c2 += cl2[h].iter().filter(|&&c| c == 0).count() as u64; });
                    let v2 = solve(1, &|h, i| cl2[h][i], &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, None);
                    println!("M3c  sigma {:4}  delta {:4}  t {:6.0e}  states {:11}  share {:9.5}%  value inside {:.6}  loss {:.6} | split player wins {:.6}, {:.0} s", SIG[j], DEL[dd], thr[tc], c2, pct(c2), v2[0], head[1] - v2[0], r2.0, el()); }
                let _ = &cl; } }
    }
    if task == "m5" {
        // M5: envelope growth without the answer. Round 0: the frozen player (best play when the blocks may not leave the start
        // layout: a move that leaves it is worth 0), its envelope at t, solved exactly inside with all moves, outside worth 0.
        // Each round: forward from the start. In a known state the mass is split equally among the moves whose successors are
        // all known and that are within delta of the best of them, plus every move with a successor outside the known set.
        // In a state outside the known set: among all moves. New known set: the states with mass above t (--union: added to
        // the old known set). Then the exact solve inside the known set. No value from outside the known set is ever used.
        let t: f64 = a.iter().position(|x| x == "--t").map_or(1e-8, |i| a[i + 1].parse().unwrap()); let dl = 0.05; let union = flag("--union");
        let rounds: usize = a.iter().position(|x| x == "--rounds").map_or(6, |i| a[i + 1].parse().unwrap());
        let mut kb: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
        let fz = solve(1, &|h, i| if i / lay[h].len() == mi0 { 0 } else { 255 }, &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, Some((&mut kb, 0)));
        println!("M5 ({}) frozen player, blocks stay in the start layout: value {:.6}, {:.0} s", if union { "known set grows" } else { "known set recomputed" }, fz[0], el());
        let mut kn: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut sz = 0u64;
        let r = forward(&|h, i| if i / lay[h].len() == mi0 { 1 << (kb[h][i] >> 4 & 3) } else { 0 }, None, &mut |h, m| { kn[h] = m.par_iter().map(|&x| if x > t { 0u8 } else { 255 }).collect(); sz += kn[h].iter().filter(|&&c| c == 0).count() as u64; });
        println!("M5 forward under the frozen player: win {:.6}, {:.0} s", r.0, el());
        for rn in 0..=rounds {
            let v = solve_f(true, 1, &|h, i| kn[h][i], &|_, _, _| 15, (1.0, 0.0, 0.0), dl, Some((&mut kb, 0)));
            println!("M5 round {}: known set {:11} states ({:8.5}%)  value at the start {:.6}  loss {:.6}, {:.0} s", rn, sz, pct(sz), v[0], head[1] - v[0], el());
            if rn == rounds { break; }
            let mut e: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let (mut ne, mut nn) = (0u64, 0u64);
            let r = forward(&|h, i| if kn[h][i] == 0 { kb[h][i] & 15 } else { 15 }, None, &mut |h, m| { e[h] = m.par_iter().map(|&x| if x > t { 0u8 } else { 255 }).collect();
                for i in 0..e[h].len() { if e[h][i] == 0 { ne += 1; if kn[h][i] != 0 { nn += 1; } } } });
            println!("M5    envelope of round {}: {} states with mass above t ({:.5}%), {} of them outside the known set; the split player wins {:.6}", rn + 1, ne, pct(ne), nn, r.0);
            if union { for h in 0..=hmax { for i in 0..kn[h].len() { if e[h][i] == 0 { kn[h][i] = 0; } } } sz += nn; } else { kn = e; sz = ne; }
        }
    }
    if task == "m3s" {
        // m3s: M3b and M3c (two rounds) for a list of thresholds --thr, one guide (--sig j, default 1: sigma 0.03) and one
        // delta (--del, default 1: 0.05). Round 1: the envelope E_t of the split player of the guide, solved exactly inside.
        // Round 2: kept moves = within delta of the best of that solution inside E_t, the guide's outside; new envelope at t.
        let thr: Vec<f64> = a.iter().position(|x| x == "--thr").map_or((10..=20).map(|k| 10f64.powf(-(k as f64) / 2.0)).collect(), |i| a[i + 1].split(',').map(|x| x.parse().unwrap()).collect()); let nt = thr.len();
        let j = a.iter().position(|x| x == "--sig").map_or(1, |i| a[i + 1].parse().unwrap());
        let dd: usize = a.iter().position(|x| x == "--del").map_or(1, |i| a[i + 1].parse().unwrap()); let gmj = rd(1 + j);
        let mut cl: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut cnt = vec![0u64; nt + 1];
        let r = forward(&|h, i| gmj[h][i] >> (4 * dd) & 15, None, &mut |h, m| {
            cl[h] = m.par_iter().map(|&x| if x == 0.0 { 255u8 } else { thr.iter().position(|&t| x > t).unwrap_or(nt) as u8 }).collect();
            for &c in &cl[h] { if c != 255 { cnt[c as usize] += 1; } } });
        println!("M3S sigma {} delta {}: the split player of the guide wins {:.6}; states with mass above 0: {}, {:.0} s", SIG[j], DEL[dd], r.0, cnt.iter().sum::<u64>(), el());
        let mut cum = 0u64;
        for tc in 0..nt { cum += cnt[tc]; let mut kb: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3];
            let v = solve(1, &|h, i| if cl[h][i] as usize <= tc { 0 } else { 255 }, &|_, _, _| 15, (1.0, 0.0, 0.0), DEL[dd], Some((&mut kb, 0)));
            println!("M3B t {:8.2e} states {:11} share {:10.6}% value {:.6} loss {:.6}, {:.0} s", thr[tc], cum, pct(cum), v[0], head[1] - v[0], el());
            for h in 0..=hmax { for i in 0..kb[h].len() { kb[h][i] = if cl[h][i] as usize <= tc { kb[h][i] & 15 } else { gmj[h][i] >> (4 * dd) & 15 }; } }
            let mut cl2: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut c2 = 0u64;
            let r2 = forward(&|h, i| kb[h][i], None, &mut |h, m| { cl2[h] = m.par_iter().map(|&x| if x > thr[tc] { 0u8 } else { 255 }).collect(); c2 += cl2[h].iter().filter(|&&c| c == 0).count() as u64; });
            let v2 = solve(1, &|h, i| cl2[h][i], &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, None);
            println!("M3C t {:8.2e} states {:11} share {:10.6}% value {:.6} loss {:.6} | split player wins {:.6}, {:.0} s", thr[tc], c2, pct(c2), v2[0], head[1] - v2[0], r2.0, el()); }
    }
    if task == "sc" {
        // sc: the scaling measurements with the perfect guide. (1) the states reachable from the start (all moves kept),
        // (2) per tile-sum layer under the optimal policy: mass, states with mass above 0, effective number of states
        // exp(entropy of the visit distribution within the layer), states that hold 99% and 99.9% of the layer's mass,
        // (3) the envelope E_t for the thresholds of --thr (default 1e-2 to 1e-12 by half decades), solved --grp at a time.
        let thr: Vec<f64> = a.iter().position(|x| x == "--thr").map_or((4..=24).map(|k| 10f64.powf(-(k as f64) / 2.0)).collect(), |i| a[i + 1].split(',').map(|x| x.parse().unwrap()).collect()); let nt = thr.len();
        let grp: usize = a.iter().position(|x| x == "--grp").map_or(3, |i| a[i + 1].parse().unwrap()); assert!(grp <= NT && nt < 200);
        if !flag("--noreach") { let (mut cnt, mut nl) = (0u64, 0usize);
            let r = forward(&|_, _| 15, None, &mut |_, m| { let c = m.par_iter().filter(|&&x| x > 0.0).count() as u64; cnt += c; if c > 0 { nl += 1; } });
            println!("SC reach: {} states reachable from the start ({:.4}% of all {}), {} layers with a reachable state, win {:.6} dead {:.6}, {:.0} s", cnt, pct(cnt), nm * per, nl, r.0, r.1, el()); }
        let mut cl: Vec<Vec<u8>> = vec![Vec::new(); hmax + 3]; let mut cnt = vec![0u64; nt + 1];
        let mut st: Vec<(usize, f64, u64, f64, u64, u64)> = Vec::new();
        // --nosolve: the best moves are read from the cache one layer at a time (the sink of layer h runs before its moves)
        let lazy = flag("--nosolve"); let cur: std::sync::RwLock<Vec<u8>> = std::sync::RwLock::new(Vec::new());
        let mut off = vec![0u64; hmax + 3]; let mut x = 40u64; for h in (0..=hmax).rev() { off[h] = x; x += (nm * lay[h].len() * if lite { 1 } else { 4 }) as u64; }
        let r = forward(&|h, i| if lazy { 1 << (cur.read().unwrap()[i] & 3) } else { 1 << (polb[h][i] & 3) }, None, &mut |h, m| {
            if lazy { let mut f = std::fs::File::open(&cache).unwrap(); f.seek(std::io::SeekFrom::Start(off[h])).unwrap(); let mut b = vec![0u8; m.len()]; f.read_exact(&mut b).unwrap(); *cur.write().unwrap() = b; }
            let c: Vec<u8> = m.par_iter().map(|&x| if x == 0.0 { 255u8 } else { thr.iter().position(|&t| x > t).unwrap_or(nt) as u8 }).collect();
            for &x in &c { if x != 255 { cnt[x as usize] += 1; } } if !flag("--nosolve") { cl[h] = c; }
            let mut p: Vec<f64> = m.par_iter().cloned().filter(|&x| x > 0.0).collect(); if p.is_empty() { return; }
            let tot: f64 = p.iter().sum(); let ent: f64 = -p.iter().map(|&x| x / tot * (x / tot).ln()).sum::<f64>();
            p.par_sort_unstable_by(|x, y| y.partial_cmp(x).unwrap());
            let (mut c, mut n99, mut n999) = (0f64, 0u64, 0u64);
            for (i, &x) in p.iter().enumerate() { c += x; if n99 == 0 && c >= 0.99 * tot { n99 = i as u64 + 1; } if c >= 0.999 * tot { n999 = i as u64 + 1; break; } }
            if n999 == 0 { n999 = p.len() as u64; } if n99 == 0 { n99 = n999; }
            st.push((h, tot, p.len() as u64, ent.exp(), n99, n999)); });
        let reach: u64 = cnt.iter().sum();
        println!("SC optimal policy: win {:.6} + dead {:.6} = {:.9}; states with a visit probability above 0: {} ({:.4}%), {:.0} s", r.0, r.1, r.0 + r.1, reach, pct(reach), el());
        for s in &st { println!("SCL h {:4} mass {:.3e} pos {:10} neff {:13.1} n99 {:10} n999 {:10}", s.0, s.1, s.2, s.3, s.4, s.5); }
        let nl = st.len() as f64; let sm = |f: &dyn Fn(&(usize, f64, u64, f64, u64, u64)) -> f64| -> (f64, f64) { (st.iter().map(|s| f(s)).sum::<f64>(), st.iter().map(|s| f(s)).fold(0.0, f64::max)) };
        let (e, n9, n99, mw) = (sm(&|s| s.3), sm(&|s| s.4 as f64), sm(&|s| s.5 as f64), sm(&|s| s.1 * s.3));
        println!("SC layers {} | neff sum {:.0} max {:.0} mean {:.1} | n99 sum {:.0} max {:.0} mean {:.1} | n999 sum {:.0} max {:.0} mean {:.1} | sum of mass x neff {:.0}", st.len(), e.0, e.1, e.0 / nl, n9.0, n9.1, n9.0 / nl, n99.0, n99.1, n99.0 / nl, mw.0);
        let mut cum = 0u64; let mut sz = Vec::new(); for t in 0..nt { cum += cnt[t]; sz.push(cum); }
        if flag("--nosolve") { for t in 0..nt { println!("SCN t {:8.2e} states {:11} share {:10.6}%", thr[t], sz[t], pct(sz[t])); } return; } // --nosolve: sizes only, no table kept
        for c0 in (0..nt).step_by(grp) { let n3 = (nt - c0).min(grp);
            let v2 = solve(n3, &|h, i| cl[h][i].saturating_sub(c0 as u8), &|_, _, _| 15, (1.0, 0.0, 0.0), 0.0, None);
            for t in 0..n3 { println!("SCA t {:8.2e} states {:11} share {:10.6}% value {:.6} loss {:.6}, {:.0} s", thr[c0 + t], sz[c0 + t], pct(sz[c0 + t]), v2[t], head[1] - v2[t], el()); } }
    }
    let _ = OUT;
}
