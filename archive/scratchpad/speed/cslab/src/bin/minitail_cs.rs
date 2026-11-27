//! minitail_cs (architecture agent, 2026-11-24): Lean's minitail with two hooks for the chain store test (src/chainstore.rs):
//!   MINI_CSOUT=PREFIX (MINI_PLAY=0, MINI_GAPFB=prune): writes the cut as chain-store inputs (PREFIX_L{s}.bin keep, PREFIX_bag_L{s}.bin bags),
//!   builds the f32 and u12 stores in this process (PREFIX_f32.cs, PREFIX_u12.cs), checks the store leaf against this program's leaf on every
//!   state of the stage, and stops. MINI_CSREAD=STORE: no exact solve; every leaf of the search is read from the store (MINI_PLAY=0, no MINI_GAPFB).
//!   hof is dropped after the layers are built.
//! minitail (Lean agent, 2026-11-23): a copy of mini that keeps every layer and answers query boards.
//!   MINI_GOALCELL=c, MINI_WFAR=x: a pair next to the fixed 2^G counts 1 only when one of the two is on cell c, else x.
//!   MINI_Q=FILE (hex boards, cell i = nibble i) prints 'board value_to_move v_L v_R v_U v_D' per board in the family.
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
    // MINI_GOALCELL=c (2026-11-24): the pair counts 1 only when the fixed 2^g or the new one is on cell c (the cascade
    // into the row needs the merged tile there); other adjacent pairs are worth MINI_WFAR (default 0)
    let gcell: Option<usize> = std::env::var("MINI_GOALCELL").ok().map(|s| s.parse().unwrap());
    let wfar: f64 = std::env::var("MINI_WFAR").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    // value of an afterstate outside the family: a second 2^g next to the fixed 2^g (fixed tiles in place) = 1, a second 2^g elsewhere = w, else 0
    let exit = |b: &[u8; 16]| -> f64 {
        for pl in &pls { if pl.iter().any(|&(c, e)| b[c] != e) { continue; }
            let big: Vec<usize> = (0..nc).filter(|&c| b[c] as usize >= g && !pl.iter().any(|x| x.0 == c)).collect();
            if big.len() != 1 || b[big[0]] as usize != g { return 0.0; }
            return match pl.iter().find(|x| x.1 as usize == g) { Some(&(tc, _)) => if adj(tc, big[0]) { match gcell { Some(gc) if tc != gc && big[0] != gc => wfar, _ => 1.0 } } else { w }, None => w }; }
        0.0 };
    // layers: states by half-sum of the free cells
    let hmax = n * hv(g - 1); let mut lay: Vec<Vec<u32>> = vec![Vec::new(); hmax + 3];
    let hof: Vec<u16> = (0..per).into_par_iter().map(|x| { let (mut y, mut h) = (x, 0); for _ in 0..n { h += hv(y % g); y /= g; } h as u16 }).collect();
    for x in 0..per { lay[hof[x] as usize].push(x as u32); } drop(hof);
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
    let mut pos = vec![0u32; per]; for l in &lay { for (i, &x) in l.iter().enumerate() { pos[x as usize] = i as u32; } }
    let board = |p: usize, x: usize| -> [u8; 16] { let mut b = [0u8; 16]; for &(c, e) in &pls[p] { b[c] = e; } let mut y = x; for &c in &free[p] { b[c] = (y % g) as u8; y /= g; } b };
    let csread: Option<g2048::chainstore::ChainStore> = std::env::var("MINI_CSREAD").ok().map(|f| g2048::chainstore::ChainStore::load(&f).unwrap());
    let u64b = |b: &[u8; 16]| -> u64 { (0..16).fold(0u64, |a, c| a | (b[c] as u64) << (4 * c)) };
    let t0 = std::time::Instant::now();
    for h in (0..=hmax).rev() { if csread.is_some() { break; }
        let l = &lay[h]; if l.is_empty() { continue; }
        let (v1, v2) = (&val[h + 1], &val[h + 2]); let (l1, l2) = (lay[h + 1].len(), lay[h + 2].len());
        let v0: Vec<f32> = (0..np * l.len()).into_par_iter().map(|i| { let (p, x) = (i / l.len(), l[i % l.len()] as usize); let b = board(p, x); let mut best = 0f64;
            for d in 0..4 { let a2 = mv(&b, d); if a2 == b { continue; }
                let v = match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0);
                    let mut bb = a2;
                    for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                        bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * v1[p2 * l1 + pos[x1] as usize] as f64;
                        if g > 2 { bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * v2[p2 * l2 + pos[x2] as usize] as f64; }
                        bb[c] = 0; }
                    if ne == 0 { 0.0 } else { s / ne as f64 } } };
                if v > best { best = v; } }
            best as f32 }).collect();
        val[h] = v0;
    }
    println!("{} rows, G = {}, {} fixed tiles, {} free cells, {} placements: {} states, {:.0} s", rows, g, k, n, np, np * per, t0.elapsed().as_secs_f64());
    // value from the empty region with one spawn, per placement
    if csread.is_none() { for p in 0..np { let (mut s, mut ne) = (0f64, 0); for (j, _) in free[p].iter().enumerate() { ne += 1;
        s += 0.9 * val[1][p * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * val[2][p * lay[2].len() + pos[2 * pw[j]] as usize] as f64; }
        println!("  placement {:<34} value from the empty region with one spawn: {:.5}", a[4 + p], s / ne as f64); } }
    let mvq = |b: &[u8; 16], d: usize| -> f64 { let a2 = mv(b, d); if a2 == *b { return -1.0; }
            match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
                let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>();
                for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                    bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * val[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] as f64;
                    bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * val[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] as f64; bb[c] = 0; }
                if ne == 0 { 0.0 } else { s / ne as f64 } } } };
    if let Ok(qf) = std::env::var("MINI_Q") {
        for l in std::fs::read_to_string(&qf).unwrap().lines() { let x = u64::from_str_radix(l.split_whitespace().next().unwrap(), 16).unwrap();
            let mut b = [0u8; 16]; for i in 0..nc { b[i] = ((x >> (4 * i)) & 15) as u8; }
            if code(&b).is_none() { println!("{:016x} outside", x); continue; }
            let vs: Vec<f64> = (0..4).map(|d| mvq(&b, d)).collect(); let best = vs.iter().cloned().fold(0.0, f64::max);
            println!("{:016x} {:.6} {:.6} {:.6} {:.6} {:.6}", x, best, vs[0], vs[1], vs[2], vs[3]); }
    }

    // MINI_DUMP=FILE (2026-11-24): every state of every layer with its exact value, the four move values (-1 illegal)
    // and its visit probability under the exact policy (argmax, ties to the lowest move index) from the empty region
    // of placement MINI_START (default 0) with one spawn. Record: u8 placement, u16 layer, u32 code, f32 v, 4 f32 q, f32 reach.
    if let Ok(df) = std::env::var("MINI_DUMP") {
        let p0: usize = std::env::var("MINI_START").ok().map_or(0, |s| s.parse().unwrap());
        let mut reach: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
        { let ne = free[p0].len(); for j in 0..ne { reach[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / ne as f32; reach[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / ne as f32; } }
        // MINI_SHIFTREF=DUMP (2026-11-24): partial exponent shift. DUMP is the dump of the stage one exponent lower (G-1, the same
        // placements with every fixed tile one lower). A state here maps there with every free tile at or above 2^k one exponent
        // lower and the tiles below 2^k kept, for k = 1 .. G-1. Counts, per k, whether the lower stage's exact move is exact here.
        let sref: Option<(Vec<u8>, Vec<f32>)> = std::env::var("MINI_SHIFTREF").ok().map(|f| { let d = std::fs::read(&f).unwrap(); let m = (g - 1).pow(n as u32);
            let (mut dm, mut vm) = (vec![255u8; np * m], vec![0f32; np * m]);
            for r in d.chunks(31) { let p = r[0] as usize; let x = u32::from_le_bytes(r[3..7].try_into().unwrap()) as usize; let v = f32::from_le_bytes(r[7..11].try_into().unwrap());
                let mut bd = 255u8; let mut bq = -0.5f32; for k in 0..4 { let q = f32::from_le_bytes(r[11 + 4 * k..15 + 4 * k].try_into().unwrap()); if q > bq + 1e-7 { bq = q; bd = k as u8; } }
                dm[p * m + x] = bd; vm[p * m + x] = v; }
            (dm, vm) });
        let mut sst = vec![[0f64; 8]; g]; // per k: states, agree, reach, reach agree, relevant, relevant agree, sum |dv|, reach sum |dv|
        let (mut exits, mut deaths) = (0f64, 0f64); let shiftonly = std::env::var("MINI_SHIFTONLY").is_ok(); let (mut tot_r, mut kept_r, mut kept_n) = (0f64, 0f64, 0usize);
        let mut out = std::io::BufWriter::new(std::fs::File::create(&df).unwrap()); use std::io::Write;
        for h in 0..=hmax { let ln = lay[h].len(); if ln == 0 { continue; }
            let qs: Vec<[f32; 4]> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); let mut q = [-1f32; 4]; for d in 0..4 { q[d] = mvq(&b, d) as f32; } q }).collect();
            for i in 0..np * ln { let (p, x) = (i / ln, lay[h][i % ln] as usize); let r = reach[h][i]; let q = qs[i];
                let v = val[h][i];
                if let Some((dm, vm)) = &sref { let best = q.iter().cloned().fold(-1f32, f32::max);
                    if best >= 0.0 { let nl = q.iter().filter(|&&z| z >= 0.0).count(); let rel = nl >= 2 && q.iter().any(|&z| z >= 0.0 && z < best - 1e-6); let m = (g - 1).pow(n as u32);
                        for k in 1..g { let mut y = x; let mut xs = 0usize; let mut mm = 1usize; for _ in 0..n { let e = y % g; y /= g; let e2 = if e >= k { e - 1 } else { e }; xs += e2 * mm; mm *= g - 1; }
                            let d4 = dm[p * m + xs]; let ag = d4 < 4 && q[d4 as usize] >= best - 1e-6; let dv = (vm[p * m + xs] - v).abs() as f64; let a = ag as u8 as f64;
                            let t = &mut sst[k]; t[0] += 1.0; t[1] += a; t[2] += r as f64; t[3] += r as f64 * a; if rel { t[4] += 1.0; t[5] += a; } t[6] += dv; t[7] += r as f64 * dv; } } }
                // MINI_SHIFTONLY=1 (2026-11-24): keep only states with no free 2, coded as the state one exponent lower (base g-1)
                let (keep, xw) = if shiftonly { let mut y = x; let mut xs = 0usize; let mut m = 1usize; let mut ok = true;
                    for _ in 0..n { let e = y % g; y /= g; if e == 1 { ok = false; break; } xs += if e == 0 { 0 } else { (e - 1) * m }; m *= g - 1; } (ok, xs) } else { (true, x) };
                tot_r += r as f64; if keep { kept_r += r as f64; kept_n += 1;
                out.write_all(&[p as u8]).unwrap(); out.write_all(&(h as u16).to_le_bytes()).unwrap(); out.write_all(&(xw as u32).to_le_bytes()).unwrap();
                out.write_all(&v.to_le_bytes()).unwrap(); for d in 0..4 { out.write_all(&q[d].to_le_bytes()).unwrap(); } out.write_all(&r.to_le_bytes()).unwrap(); }
                if r == 0.0 { continue; }
                let mut bd = 4; let mut bq = -0.5f32; for d in 0..4 { if q[d] > bq + 1e-7 { bq = q[d]; bd = d; } }
                if bd == 4 { deaths += r as f64; continue; }
                let b = board(p, x); let a2 = mv(&b, bd);
                match code(&a2) { None => { exits += r as f64; }
                    Some((p2, _)) => { let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>(); let mut bb = a2;
                        let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count(); if ne == 0 { continue; }
                        for &c in &free[p2] { if a2[c] != 0 { continue; }
                            bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] += r * 0.9 / ne as f32;
                            bb[c] = 2; if let Some((_, x2)) = code(&bb) { reach[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] += r * 0.1 / ne as f32; } else { exits += (r * 0.1 / ne as f32) as f64; }
                            bb[c] = 0; } } } } }
        if sref.is_some() { for k in 1..g { let t = sst[k]; println!("shift k={} (free tiles of {} and up one exponent lower): lower stage's move exact here on {:.2}% of states, {:.2}% of decision-relevant, {:.2}% reach-weighted; |dv| mean {:.5}, reach-weighted {:.5}",
            k, 1u32 << k, 100.0 * t[1] / t[0], 100.0 * t[5] / t[4], 100.0 * t[3] / t[2], t[6] / t[0], t[7] / t[2]); } }
        println!("dump: {} written; mass that leaves the family by the exact move {:.6}, dies {:.6}; records {}, visits {:.4} of {:.4} on them", df, exits, deaths, kept_n, kept_r, tot_r);
    }
    // MINI_ENTROPY=1 (2026-11-24): the 8-bit value histogram of the states without a gap (every free level 1..g-1 present):
    // entropy per value, and the same given the layer (the half-sum) as context
    if std::env::var("MINI_ENTROPY").is_ok() {
        let ent = |hst: &[u64]| -> (f64, u64) { let t: u64 = hst.iter().sum(); if t == 0 { return (0.0, 0); } (hst.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / t as f64; -p * p.log2() }).sum::<f64>(), t) };
        for (name, ng_only) in [("no-gap states", true), ("all states", false)] {
            let mut all = vec![0u64; 256]; let mut hsum = 0f64; let mut tot = 0u64;
            for h in 0..=hmax { let ln = lay[h].len(); let mut hl = vec![0u64; 256];
                for i in 0..np * ln { let x = lay[h][i % ln] as usize; if ng_only { let mut y = x; let mut pres = 0u32; for _ in 0..n { pres |= 1 << (y % g); y /= g; } if (1..g).any(|j| pres & (1 << j) == 0) { continue; } }
                    let q = (val[h][i].clamp(0.0, 1.0) * 255.0).round() as usize; all[q] += 1; hl[q] += 1; }
                let (e, t) = ent(&hl); hsum += e * t as f64; tot += t; }
            let (e, t) = ent(&all);
            println!("entropy, {}: {} states, 8-bit value entropy {:.3} bits ({:.3} given the layer); value 0 on {:.2}%, 255 on {:.2}%; {:.2} GB per 1e10 states at that rate",
                name, t, e, hsum / tot.max(1) as f64, 100.0 * all[0] as f64 / t as f64, 100.0 * all[255] as f64 / t as f64, e * 1e10 / 8e9); }
        return;
    }
    // MINI_PLAY=k (2026-11-24): play this stage with a search whose leaves are the exact values of the stage one exponent lower
    // (MINI_SHIFTREF dump), read through the partial shift k (free tiles at or above 2^k one exponent lower). MINI_PLY = 1:
    // one move and the spawn, then the leaf. 2: two moves and spawns. Exits keep their exact value. Prints the exact value
    // of that player from the start, against the exact value.
    if let Ok(ps) = std::env::var("MINI_PLAY") {
        let ks: usize = ps.parse().unwrap(); let ply: usize = std::env::var("MINI_PLY").ok().map_or(1, |s| s.parse().unwrap());
        let p0: usize = std::env::var("MINI_START").ok().map_or(0, |s| s.parse().unwrap());
        let m = (g - 1).pow(n as u32); let mut vm = vec![0f32; np * m]; let mut dmv = vec![255u8; np * m];
        { let d = std::fs::read(std::env::var("MINI_SHIFTREF").unwrap()).unwrap();
          for r in d.chunks(31) { let p = r[0] as usize; let x = u32::from_le_bytes(r[3..7].try_into().unwrap()) as usize; vm[p * m + x] = f32::from_le_bytes(r[7..11].try_into().unwrap());
            let mut bd = 255u8; let mut bq = -0.5f32; for k in 0..4 { let q = f32::from_le_bytes(r[11 + 4 * k..15 + 4 * k].try_into().unwrap()); if q > bq + 1e-7 { bq = q; bd = k as u8; } } dmv[p * m + x] = bd; } }
        // MINI_PLAY=0 (2026-11-24): the gap shift. Per board, j = the lowest level 1..g-1 with no free tile; every tile above j goes one
        // exponent lower, the tiles below j stay. No two levels merge, so the image has the same merges and blocks. None when every level is present.
        // MINI_GAPRULE=c (2026-11-24): the shift level is the lowest missing level j whose level j - 1 holds at most c free tiles
        // (j = 1 always qualifies); a board with no qualifying level is stored like a board without a gap
        let grule: Option<usize> = std::env::var("MINI_GAPRULE").ok().map(|s| s.parse().unwrap());
        // MINI_GAPK=k (2026-11-24): shift only when the lowest missing level j is at most k (k - 1 at the stage one lower: the same distance
        // from the chain); a board with its gap closer to the chain is stored like a board without a gap
        let gk: usize = std::env::var("MINI_GAPK").ok().map_or(99, |s| s.parse().unwrap());
        let gapimg = |x: usize| -> Option<(usize, usize)> { let mut y = x; let mut pres = 0u32; let mut cnt = [0usize; 16]; for _ in 0..n { pres |= 1 << (y % g); cnt[y % g] += 1; y /= g; }
            let j = (1..g).find(|&j| pres & (1 << j) == 0 && grule.map_or(true, |c| j == 1 || cnt[j - 1] <= c))?; if j > gk { return None; } let mut y = x; let mut xs = 0usize; let mut mm = 1usize;
            for _ in 0..n { let e = y % g; y /= g; let e2 = if e > j { e - 1 } else { e }; xs += e2 * mm; mm *= g - 1; } Some((xs, j)) };
        let gfb = std::env::var("MINI_GAPFB").unwrap_or("exact".into());
        if ks == 0 && (grule.is_some() || gk < 99) { let (mut a0, mut a1) = (0usize, 0usize); for h in 0..=hmax { for &x in &lay[h] { if gapimg(x as usize).is_none() { a0 += 1; } else { a1 += 1; } } }
            println!("gaprule {:?} k {}: {} states stored at this stage, {} read through the shift", grule, gk, a0 * np, a1 * np); }
        // MINI_GAPTAB=1 (2026-11-24): over every state of this stage with a gap, the image value (lowest missing level j) minus the exact value,
        // by j and by the number of free tiles at level j - 1 (for j = 1, the empty free cells), capped at 3
        if ks == 0 && std::env::var("MINI_GAPTAB").is_ok() { let mut t = vec![[0f64; 3]; 64];
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let x = lay[h][i % ln] as usize; let mut y = x; let mut cnt = [0usize; 16]; let mut pres = 0u32;
                for _ in 0..n { cnt[y % g] += 1; pres |= 1 << (y % g); y /= g; }
                let Some(j) = (1..g).find(|&j| pres & (1 << j) == 0) else { continue };
                let mut y = x; let mut xs = 0usize; let mut mm = 1usize; for _ in 0..n { let e = y % g; y /= g; let e2 = if e > j { e - 1 } else { e }; xs += e2 * mm; mm *= g - 1; }
                let dv = vm[(i / ln) * m + xs] as f64 - val[h][i] as f64; let sl = j * 4 + cnt[j - 1].min(3); t[sl][0] += 1.0; t[sl][1] += dv; t[sl][2] += dv.abs(); } }
            for sl in 4..64 { if t[sl][0] > 0.0 { println!("gaptab: gap level {}, {}{} at level {}: {} states, image minus exact: mean {:+.6}, mean abs {:.6}", sl / 4, sl % 4, if sl % 4 == 3 { "+" } else { "" }, sl / 4 - 1, t[sl][0], t[sl][1] / t[sl][0], t[sl][2] / t[sl][0]); } } }
        let bagv: std::collections::HashMap<u64, f32> = if ks == 0 && (gfb == "bag" || gfb == "prune") { let mut mm: std::collections::HashMap<u64, (f64, u64)> = std::collections::HashMap::new();
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let b = board(i / ln, lay[h][i % ln] as usize); let mut cnt = [0u64; 16]; let mut k: u64 = (i / ln) as u64;
                for c in 4..8 { k = k * 17 + b[c] as u64; } for c in 8..nc { cnt[b[c] as usize] += 1; } for v in 0..g { k = k * 17 + cnt[v]; }
                let e = mm.entry(k).or_insert((0.0, 0)); e.0 += val[h][i] as f64; e.1 += 1; } }
            mm.into_iter().map(|(k, (s, c))| (k, (s / c as f64) as f32)).collect() } else { std::collections::HashMap::new() };
        let bagkey = |p: usize, b: &[u8; 16]| -> u64 { let mut cnt = [0u64; 16]; let mut k: u64 = p as u64; for c in 4..8 { k = k * 17 + b[c] as u64; } for c in 8..nc { cnt[b[c] as usize] += 1; } for v in 0..g { k = k * 17 + cnt[v]; } k };
        let leaf = |p: usize, x: usize| -> f64 { let mut y = x; let mut xs = 0usize; let mut mm = 1usize;
            for _ in 0..n { let e = y % g; y /= g; let e2 = if e >= ks { e - 1 } else { e }; xs += e2 * mm; mm *= g - 1; } vm[p * m + xs] as f64 };
        // value of move d from b, with lf(placement, child layer, child code) for the children after the spawn
        let qx = |b: &[u8; 16], d: usize, lf: &dyn Fn(usize, usize, usize) -> f64| -> f64 { let a2 = mv(b, d); if a2 == *b { return -1.0; }
            match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
                let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>();
                for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                    bb[c] = 1; s += 0.9 * lf(p2, h2 + 1, code(&bb).unwrap().1); bb[c] = 2; s += 0.1 * lf(p2, h2 + 2, code(&bb).unwrap().1); bb[c] = 0; }
                if ne == 0 { 0.0 } else { s / ne as f64 } } } };
        // MINI_DEADZERO=1: a leaf with no legal move is worth 0 (the shifted image can have merges the real board lacks)
        let dz = std::env::var("MINI_DEADZERO").is_ok();
        // MINI_REF2=DUMP (2026-11-24): the stage two exponents lower; a lower-stage image with a gap is shifted again (chained gap shift)
        let m3 = (g - 2).pow(n as u32); let v3: Vec<f32> = std::env::var("MINI_REF2").ok().map_or(Vec::new(), |f| { let d = std::fs::read(&f).unwrap(); let mut v = vec![0f32; np * m3];
            for r in d.chunks(31) { let p = r[0] as usize; let x = u32::from_le_bytes(r[3..7].try_into().unwrap()) as usize; v[p * m3 + x] = f32::from_le_bytes(r[7..11].try_into().unwrap()); } v });
        let gap4 = |xs: usize| -> Option<usize> { let g1 = g - 1; let mut y = xs; let mut pres = 0u32; let mut cnt = [0usize; 16]; for _ in 0..n { pres |= 1 << (y % g1); cnt[y % g1] += 1; y /= g1; }
            let j = (1..g1).find(|&j| pres & (1 << j) == 0 && grule.map_or(true, |c| j == 1 || cnt[j - 1] <= c))?; if j + 1 > gk { return None; } let mut y = xs; let mut x3 = 0usize; let mut mm = 1usize;
            for _ in 0..n { let e = y % g1; y /= g1; let e2 = if e > j { e - 1 } else { e }; x3 += e2 * mm; mm *= g1 - 1; } Some(x3) };
        let (mut n4s, mut n4c) = (0usize, 0usize); if !v3.is_empty() { for xs in 0..m { if gap4(xs).is_none() { n4s += 1; } else { n4c += 1; } } }
        // MINI_GAPFB=prune with MINI_MASS=f: the no-gap states are stored only while they carry the top fraction f of the no-gap visit mass
        // of exact play; below the cut the bag value is read
        let mut m4: Vec<f32> = Vec::new(); let mut m3v: Vec<f32> = Vec::new();
        let kept: Vec<Vec<bool>> = if ks == 0 && gfb == "prune" { let f: f64 = std::env::var("MINI_MASS").unwrap().parse().unwrap();
            let mut reach: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
            { let ne = free[p0].len(); for j in 0..ne { reach[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / ne as f32; reach[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / ne as f32; } }
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let r = reach[h][i]; if r == 0.0 { continue; } let (p, x) = (i / ln, lay[h][i % ln] as usize); let b = board(p, x);
                let mut bd = 4; let mut bq = -0.5f64; for d in 0..4 { let q = mvq(&b, d); if q > bq + 1e-7 { bq = q; bd = d; } } if bd == 4 { continue; }
                let a2 = mv(&b, bd); if let Some((p2, _)) = code(&a2) { let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>(); let mut bb = a2;
                    let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count(); if ne == 0 { continue; }
                    for &c in &free[p2] { if a2[c] != 0 { continue; } bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] += r * 0.9 / ne as f32;
                        bb[c] = 2; let x2 = code(&bb).unwrap().1; reach[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] += r * 0.1 / ne as f32; bb[c] = 0; } } } }
            // the mass that exact play sends into the lower stage: each reached state with a gap adds its reach to its image
            m4 = vec![0f32; np * m]; for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let r = reach[h][i]; if r == 0.0 { continue; }
                if let Some((xs, _)) = gapimg(lay[h][i % ln] as usize) { m4[(i / ln) * m + xs] += r;
                    if !v3.is_empty() { if let Some(x3) = gap4(xs) { if m3v.is_empty() { m3v = vec![0f32; np * m3]; } m3v[(i / ln) * m3 + x3] += r; } } } } }
            let mut rs: Vec<f32> = Vec::new(); for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { if reach[h][i] > 0.0 && gapimg(lay[h][i % ln] as usize).is_none() { rs.push(reach[h][i]); } } }
            rs.sort_by(|a, b| b.partial_cmp(a).unwrap()); let tot: f64 = rs.iter().map(|&r| r as f64).sum(); let mut acc = 0f64; let mut thr = 0f32; let mut nk = 0usize;
            for &r in &rs { if acc >= f * tot { break; } acc += r as f64; thr = r; nk += 1; }
            println!("prune: {} no-gap states reached by exact play (mass {:.4}); keep {} with reach >= {:e} for {:.4} of that mass", rs.len(), tot, nk, thr, acc / tot);
            (0..hmax + 3).map(|h| { let ln = lay[h].len(); (0..np * ln).map(|i| reach[h][i] >= thr && reach[h][i] > 0.0).collect() }).collect() } else { Vec::new() };
        // MINI_MASS4=f (2026-11-24): prune the lower stage too. Its no-gap images (with MINI_REF2, the images without a gap of their own) are
        // kept while they carry the top fraction f of the mass that exact play here sends into it; below the cut the lower stage's bag
        // (key-2 class means over its stored no-gap values) is read.
        let board4 = |p: usize, xs: usize| -> [u8; 16] { let mut b = [0u8; 16]; for &(c, e) in &pls[p] { b[c] = e - 1; } let mut y = xs; for &c in &free[p] { b[c] = (y % (g - 1)) as u8; y /= g - 1; } b };
        let stored4 = |xs: usize| -> bool { v3.is_empty() || gap4(xs).is_none() };
        let kept4: Vec<bool> = match std::env::var("MINI_MASS4") { Ok(fs) if !m4.is_empty() => { let f: f64 = fs.parse().unwrap();
            let mut rs: Vec<f32> = (0..np * m).filter(|&i| m4[i] > 0.0 && stored4(i % m)).map(|i| m4[i]).collect(); rs.sort_by(|a, b| b.partial_cmp(a).unwrap());
            let tot: f64 = rs.iter().map(|&r| r as f64).sum(); let (mut acc, mut thr, mut nk) = (0f64, 0f32, 0usize); for &r in &rs { if acc >= f * tot { break; } acc += r as f64; thr = r; nk += 1; }
            let ns = (0..m).filter(|&xs| stored4(xs)).count() * np;
            println!("prune4: {} lower-stage images reached (mass {:.4}) of {} stored there; keep {} with mass >= {:e} for {:.4}", rs.len(), tot, ns, nk, thr, acc / tot.max(1e-30));
            (0..np * m).map(|i| m4[i] >= thr && m4[i] > 0.0).collect() }, _ => Vec::new() };
        let bag4: std::collections::HashMap<u64, f32> = if kept4.is_empty() { Default::default() } else { let mut mm: std::collections::HashMap<u64, (f64, u64)> = Default::default();
            for i in 0..np * m { let (p, xs) = (i / m, i % m); if !stored4(xs) { continue; } let e = mm.entry(bagkey(p, &board4(p, xs))).or_insert((0.0, 0)); e.0 += vm[i] as f64; e.1 += 1; }
            mm.into_iter().map(|(k, (s, c))| (k, (s / c as f64) as f32)).collect() };
        // MINI_MASS3=f (2026-11-24): cut the stage two lower too, by the mass that reaches it through two shifts; its own bag below the cut
        let board3 = |p: usize, x3: usize| -> [u8; 16] { let mut b = [0u8; 16]; for &(c, e) in &pls[p] { b[c] = e - 2; } let mut y = x3; for &c in &free[p] { b[c] = (y % (g - 2)) as u8; y /= g - 2; } b };
        let kept3: Vec<bool> = match std::env::var("MINI_MASS3") { Ok(fs) if !m3v.is_empty() => { let f: f64 = fs.parse().unwrap();
            let mut rs: Vec<f32> = m3v.iter().cloned().filter(|&r| r > 0.0).collect(); rs.sort_by(|a, b| b.partial_cmp(a).unwrap());
            let tot: f64 = rs.iter().map(|&r| r as f64).sum(); let (mut acc, mut thr, mut nk) = (0f64, 0f32, 0usize); for &r in &rs { if acc >= f * tot { break; } acc += r as f64; thr = r; nk += 1; }
            println!("prune3: {} stage-two-lower boards reached (mass {:.4}) of {} stored there; keep {} with mass >= {:e} for {:.4}", rs.len(), tot, np * m3, nk, thr, acc / tot.max(1e-30));
            m3v.iter().map(|&r| r >= thr && r > 0.0).collect() }, _ => Vec::new() };
        let bag3: std::collections::HashMap<u64, f32> = if kept3.is_empty() { Default::default() } else { let mut mm: std::collections::HashMap<u64, (f64, u64)> = Default::default();
            for i in 0..np * m3 { let (p, x3) = (i / m3, i % m3); let e = mm.entry(bagkey(p, &board3(p, x3))).or_insert((0.0, 0)); e.0 += v3[i] as f64; e.1 += 1; }
            println!("bags: {} classes at the stage two lower", mm.len()); mm.into_iter().map(|(k, (s, c))| (k, (s / c as f64) as f32)).collect() };
        if !bag4.is_empty() { println!("bags: {} classes at the lower stage", bag4.len()); }
        let w4 = |p: usize, xs: usize| -> f64 { if !v3.is_empty() { if let Some(x3) = gap4(xs) { if !kept3.is_empty() && !kept3[p * m3 + x3] { return bag3[&bagkey(p, &board3(p, x3))] as f64; } return v3[p * m3 + x3] as f64; } }
            if !kept4.is_empty() && !kept4[p * m + xs] { return bag4[&bagkey(p, &board4(p, xs))] as f64; } vm[p * m + xs] as f64 };
        // MINI_SELF=1 (2026-11-24): the multi-scale solve. The no-gap states of this stage are solved again, backward, with every
        // child that has a gap read one stage lower through the gap shift (chained with MINI_REF2), dead children 0. These values,
        // not the exact ones, are then the stored no-gap values of the player.
        let sf = ks == 0 && std::env::var("MINI_SELF").is_ok();
        let mut wself: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
        // MINI_SURV=1: a gap child's shifted value is capped by a 1-ply survival bound of the real board: the best move's chance that the
        // board after the spawn still has a legal move (an exit counts its exit value). The value can never exceed it.
        let surv = std::env::var("MINI_SURV").is_ok();
        let surv1 = |b: &[u8; 16]| -> f64 { let mut best = 0f64; for d in 0..4 { let a2 = mv(b, d); if a2 == *b { continue; }
            let v = match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut sm, mut ne) = (0f64, 0); let mut bb = a2;
                for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1; for (t, pr) in [(1u8, 0.9f64), (2, 0.1)] { bb[c] = t; if (0..4).any(|e| mv(&bb, e) != bb) { sm += pr; } } bb[c] = 0; }
                if ne == 0 { 0.0 } else { sm / ne as f64 } } }; if v > best { best = v; } } best };
        if sf { for h in (0..=hmax).rev() { let l = &lay[h]; if l.is_empty() { continue; }
            let v0: Vec<f32> = { let ws = &wself; let look = |p2: usize, h2: usize, x2: usize| -> f64 { let b2 = board(p2, x2); if (0..4).all(|d| mv(&b2, d) == b2) { return 0.0; }
                    match gapimg(x2) { Some((xs, _)) => { let w = w4(p2, xs); if surv { w.min(surv1(&b2)) } else { w } }, None => ws[h2][p2 * lay[h2].len() + pos[x2] as usize] as f64 } };
                (0..np * l.len()).into_par_iter().map(|i| { let (p, x) = (i / l.len(), l[i % l.len()] as usize); if gapimg(x).is_some() { return 0.0; }
                    let b = board(p, x); let mut best = 0f64; for d in 0..4 { let v = qx(&b, d, &look); if v > best { best = v; } } best as f32 }).collect() };
            wself[h] = v0; }
          let (mut se, mut sm, mut c, mut big) = (0f64, 0f64, 0u64, 0u64); for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { if gapimg(lay[h][i % ln] as usize).is_some() { continue; }
            let e = (wself[h][i] - val[h][i]).abs() as f64; se += e; if e > sm { sm = e; } if e > 0.5 { big += 1; } c += 1; } }
          let st = |vv: &dyn Fn(usize, usize, usize) -> f64| -> f64 { let ne = free[p0].len(); (0..ne).map(|j| 0.9 * vv(p0, 1, pw[j]) + 0.1 * vv(p0, 2, 2 * pw[j])).sum::<f64>() / ne as f64 };
          let ws = &wself; let wv = |p2: usize, h2: usize, x2: usize| -> f64 { match gapimg(x2) { Some((xs, _)) => w4(p2, xs), None => ws[h2][p2 * lay[h2].len() + pos[x2] as usize] as f64 } };
          let ev = |p2: usize, h2: usize, x2: usize| -> f64 { val[h2][p2 * lay[h2].len() + pos[x2] as usize] as f64 };
          // MINI_SELFDUMP=FILE: the no-gap states with W, in the dump record (move values -1), for the next stage's MINI_SHIFTREF
          if let Ok(sd) = std::env::var("MINI_SELFDUMP") { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(&sd).unwrap());
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let x = lay[h][i % ln]; if gapimg(x as usize).is_some() { continue; }
                o.write_all(&[(i / ln) as u8]).unwrap(); o.write_all(&(h as u16).to_le_bytes()).unwrap(); o.write_all(&x.to_le_bytes()).unwrap(); o.write_all(&wself[h][i].to_le_bytes()).unwrap();
                for _ in 0..4 { o.write_all(&(-1f32).to_le_bytes()).unwrap(); } o.write_all(&0f32.to_le_bytes()).unwrap(); } } }
          println!("self: multi-scale solve of the {} no-gap states: mean |W - V| {:.6}, max {:.6}, {} states off by more than 0.5; start value W {:.6} against V {:.6}", c, se / c as f64, sm, big, st(&wv), st(&ev)); }
        // MINI_LEAF=FILE (2026-11-24, for the networks agent): a value per state of this stage, f32 little-endian, index
        // placement * g^n + base-g code of the free cells. It replaces the bag value wherever the bag would be read (MINI_GAPFB=bag:
        // every no-gap leaf; MINI_GAPFB=prune: the no-gap leaves below the reach cut). A NaN entry reads the bag instead (networks
        // agent 2026-11-24: a network leaf only where its error is bounded, the bag elsewhere).
        let extleaf: Vec<f32> = std::env::var("MINI_LEAF").ok().map_or(Vec::new(), |f| { let d = std::fs::read(&f).unwrap(); assert_eq!(d.len(), 4 * np * per, "MINI_LEAF size");
            d.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() });
        // MINI_DROP=t (2026-11-24, after the compressed game solving of chess tablebases): a kept no-gap state is dropped from the store when
        // a 1-ply search over its children (stored, shifted or bag values; a dropped child reads its bag) gives its stored value within t.
        // Layers are decided from the top tile sum down, so every child's flag is final. A dropped leaf is then read by that search.
        let below = |p: usize, b: &[u8; 16]| -> f64 { bagv[&bagkey(p, b)] as f64 };
        let mut dropped: Vec<Vec<bool>> = vec![Vec::new(); hmax + 3];
        let dropt: Option<f64> = std::env::var("MINI_DROP").ok().map(|v| v.parse().unwrap());
        if let (Some(t), true) = (dropt, ks == 0 && gfb == "prune") { let mut nd = 0usize; let mut nk = 0usize;
            for h in (0..=hmax).rev() { let ln = lay[h].len(); if ln == 0 { continue; }
                let dl: Vec<bool> = { let dr = &dropped; let lfa = |p: usize, h2: usize, x: usize| -> f64 { let b = board(p, x); if (0..4).all(|d| mv(&b, d) == b) { return 0.0; }
                        match gapimg(x) { Some((xs, _)) => w4(p, xs), None => { let i = p * lay[h2].len() + pos[x] as usize;
                            if !kept[h2][i] || (!dr[h2].is_empty() && dr[h2][i]) { below(p, &b) } else if sf { wself[h2][i] as f64 } else { val[h2][i] as f64 } } } };
                    (0..np * ln).into_par_iter().map(|i| { if !kept[h][i] { return false; } let (p, x) = (i / ln, lay[h][i % ln] as usize); let b = board(p, x);
                        let sv = if sf { wself[h][i] as f64 } else { val[h][i] as f64 }; let bs = (0..4).map(|d| qx(&b, d, &lfa)).fold(0f64, f64::max); (bs - sv).abs() <= t }).collect() };
                nk += (0..np * ln).filter(|&i| kept[h][i]).count(); nd += dl.iter().filter(|&&z| z).count(); dropped[h] = dl; }
            println!("drop: t = {t}: {nd} of the {nk} kept no-gap states are given by a 1-ply search within t; {} stay stored", nk - nd); }
        let dropped = dropped;
        let lfa = |p: usize, h2: usize, x: usize| -> f64 { let b = board(p, x); if (0..4).all(|d| mv(&b, d) == b) { return 0.0; }
            match gapimg(x) { Some((xs, _)) => w4(p, xs), None => { let i = p * lay[h2].len() + pos[x] as usize;
                if !kept[h2][i] || (!dropped[h2].is_empty() && dropped[h2][i]) { below(p, &b) } else if sf { wself[h2][i] as f64 } else { val[h2][i] as f64 } } } };
        let lf0 = |p: usize, h: usize, x: usize| { if let Some(cs) = &csread { return cs.leaf(u64b(&board(p, x)), 0) as f64; } if dz || ks == 0 { let b = board(p, x); if (0..4).all(|d| mv(&b, d) == b) { return 0.0; }
                if ks == 0 { return match gapimg(x) { Some((xs, _)) => w4(p, xs),
                    None => { let i = p * lay[h].len() + pos[x] as usize;
                      if gfb == "prune" && kept[h][i] && !dropped[h].is_empty() && dropped[h][i] { return (0..4).map(|d| qx(&b, d, &lfa)).fold(0f64, f64::max); }
                      if gfb == "bag" || (gfb == "prune" && !kept[h][i]) { if !extleaf.is_empty() && !extleaf[p * per + x].is_nan() { extleaf[p * per + x] as f64 } else { bagv[&bagkey(p, &b)] as f64 } } else if sf { wself[h][i] as f64 } else { val[h][i] as f64 } } }; } }
            leaf(p, x) };
        // MINI_CSOUT=PREFIX (architecture agent, 2026-11-24): the cut as chain-store inputs, the stores, and the leaf check on every state
        if let Ok(pre) = std::env::var("MINI_CSOUT") { use g2048::chainstore::*;
            assert!(ks == 0 && gfb == "prune" && grule.is_none() && !sf && dropt.is_none() && extleaf.is_empty(), "MINI_CSOUT reads MINI_PLAY=0 MINI_GAPFB=prune without SELF, DROP or LEAF");
            let rec = |v: &mut Vec<u8>, b: u64, x: f32| { v.extend(b.to_le_bytes()); v.extend(x.to_le_bytes()); v.extend(1f32.to_le_bytes()); };
            let (mut r0, mut r1, mut r2) = (Vec::new(), Vec::new(), Vec::new());
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let x = lay[h][i % ln] as usize; if gapimg(x).is_some() || !kept[h][i] { continue; } rec(&mut r0, u64b(&board(i / ln, x)), val[h][i]); } }
            for i in 0..np * m { let (p, xs) = (i / m, i % m); if !stored4(xs) || (!kept4.is_empty() && !kept4[i]) { continue; } rec(&mut r1, u64b(&board4(p, xs)), vm[i]); }
            if !v3.is_empty() { for i in 0..np * m3 { if !kept3.is_empty() && !kept3[i] { continue; } rec(&mut r2, u64b(&board3(i / m3, i % m3)), v3[i]); } }
            let bagrec = |bm: &std::collections::HashMap<u64, f32>| { let mut v: Vec<u8> = Vec::new(); for (&k, &x) in bm { v.extend(k.to_le_bytes()); v.extend(0u64.to_le_bytes()); v.extend(x.to_le_bytes()); v.extend(0u32.to_le_bytes()); } v };
            let ns = if v3.is_empty() { 2 } else { 3 };
            let recs = [r0, r1, r2]; let bags = [bagrec(&bagv), bagrec(&bag4), bagrec(&bag3)];
            for s in 0..ns { std::fs::write(format!("{pre}_L{s}.bin"), &recs[s]).unwrap(); std::fs::write(format!("{pre}_bag_L{s}.bin"), &bags[s]).unwrap();
                println!("csout: scale {s} (G {}): {} kept boards, {} bag classes", g - s, recs[s].len() / 16, bags[s].len() / 24); }
            // code 1 with quant: the f32 store holding the u12-coded values (the value code without the 20-bit fingerprint's false reads)
            let mk = |code: u32, quant: bool| { let qv = |v: f32| if quant { dq12(q12(v)) } else { v }; let ins: Vec<ScaleIn> = (0..ns).map(|s| ScaleIn { present: true,
                    keep: recs[s].chunks_exact(16).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), qv(f32::from_le_bytes(r[8..12].try_into().unwrap())))).collect(),
                    bag: bags[s].chunks_exact(24).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), 0u64, qv(f32::from_le_bytes(r[16..20].try_into().unwrap())))).collect() }).collect();
                let d = if gk < 99 { 4usize.saturating_sub(gk) as u32 } else { 0 };
                let st = ChainStore::build(1, g as u32, d, code, ins); let path = format!("{pre}_{}.cs", if code != 1 { format!("u{}", code_bits(code)) } else if quant { "q12x".into() } else { "f32".into() }); st.save(&path).unwrap();
                let (kb, bb, nb) = st.bytes(); println!("csout: store {path}: {nb} boards, {kb} bytes of keys and values ({:.3} a board), {bb} bytes of bags", kb as f64 / nb as f64);
                ChainStore::load(&path).unwrap() };
            let (sf32, su12, sq12) = (mk(1, false), mk(12, false), mk(1, true)); let (_s14, _s16) = (mk(14, false), mk(16, false)); let t1 = std::time::Instant::now(); let (mut nfr, mut nq) = (0u64, 0u64);
            // every state of the stage as a leaf: this program's leaf against the store's
            let (mut nall, mut nd32, mut nd12, mut sd12, mut md12) = (0u64, 0u64, 0u64, 0f64, 0f64);
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let (p, x) = (i / ln, lay[h][i % ln] as usize); let r = lf0(p, h, x); let b = u64b(&board(p, x));
                let (y32, y12, yq) = (sf32.leaf(b, 0) as f64, su12.leaf(b, 0) as f64, sq12.leaf(b, 0) as f64); nall += 1; if y12.to_bits() != yq.to_bits() { nfr += 1; } if (yq - r).abs() > 0.6 / 4095.0 { nq += 1; }
                if y32.to_bits() != r.to_bits() { nd32 += 1; if nd32 <= 5 { println!("  f32 store differs: {b:016x} minitail {r} store {y32}"); } }
                let e = (y12 - r).abs(); if e > 0.0 { nd12 += 1; } sd12 += e; if e > md12 { md12 = e; } } }
            println!("csout: leaf check on all {nall} states: f32 store differs on {nd32}; u12 store differs on {nd12}, mean |error| {:.3e}, largest {:.3e}; u12 against the f32 store of u12 values: {nfr} differ (false reads of the 20-bit fingerprint), {nq} quantised leaves off by more than 0.6/4095; {:.0} s", sd12 / nall as f64, md12, t1.elapsed().as_secs_f64());
            return;
        }
        if ks == 0 { let ng: usize = (0..=hmax).map(|h| lay[h].iter().filter(|&&x| gapimg(x as usize).is_none()).count() * np).sum();
            println!("store: this stage {} states, {} without a gap; lower stage {} states{}", np * per, ng, np * m,
                if v3.is_empty() { String::new() } else { format!(" ({} without a gap, {} shifted again), stage two lower {} states", n4s * np, n4c * np, np * m3) }); }
        // MINI_GAPSTAT=1: under exact play, how often a reached state has a gap, at which level, and whether the lower stage's move is exact there
        if ks == 0 && std::env::var("MINI_GAPSTAT").is_ok() {
            let mut reach: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
            { let ne = free[p0].len(); for j in 0..ne { reach[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / ne as f32; reach[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / ne as f32; } }
            let mut st = vec![[0f64; 6]; g + 1]; // per j (0 = no gap): states, agree, reach, reach agree, |dv| reach-weighted, decision-relevant reach
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let (p, x) = (i / ln, lay[h][i % ln] as usize); let b = board(p, x);
                let q: Vec<f64> = (0..4).map(|d| mvq(&b, d)).collect(); let best = q.iter().cloned().fold(-1f64, f64::max); if best < 0.0 { continue; }
                let r = reach[h][i] as f64; let (j, ag, dv) = match gapimg(x) { Some((xs, j)) => { let d4 = dmv[p * m + xs]; (j, d4 < 4 && q[d4 as usize] >= best - 1e-6, (vm[p * m + xs] as f64 - val[h][i] as f64).abs()) }, None => (0, false, 0.0) };
                let t = &mut st[j]; t[0] += 1.0; t[1] += ag as u8 as f64; t[2] += r; t[3] += r * ag as u8 as f64; t[4] += r * dv;
                if r == 0.0 { continue; }
                let mut bd = 4; let mut bq = -0.5f64; for d in 0..4 { if q[d] > bq + 1e-7 { bq = q[d]; bd = d; } }
                let a2 = mv(&b, bd); if let Some((p2, _)) = code(&a2) { let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>(); let mut bb = a2;
                    let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count(); if ne == 0 { continue; }
                    for &c in &free[p2] { if a2[c] != 0 { continue; } bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] += (r * 0.9 / ne as f64) as f32;
                        bb[c] = 2; let x2 = code(&bb).unwrap().1; reach[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] += (r * 0.1 / ne as f64) as f32; bb[c] = 0; } } } }
            let tr: f64 = st.iter().map(|t| t[2]).sum(); let ts: f64 = st.iter().map(|t| t[0]).sum();
            for j in 0..g { let t = st[j]; if t[0] == 0.0 { continue; } println!("gap j={} ({}): {:.2}% of states, {:.2}% of visits; lower move exact on {:.2}% of these states, {:.2}% of these visits; |dv| on visits {:.6}",
                j, if j == 0 { "no gap".to_string() } else { format!("no free {}", 1u32 << j) }, 100.0 * t[0] / ts, 100.0 * t[2] / tr, 100.0 * t[1] / t[0], 100.0 * t[3] / t[2].max(1e-12), t[4] / t[2].max(1e-12)); }
            let g0: [f64; 2] = [st.iter().skip(1).map(|t| t[2]).sum(), st.iter().skip(1).map(|t| t[3]).sum()];
            println!("gap: visits with a gap {:.2}%, lower move exact on {:.2}% of them", 100.0 * g0[0] / tr, 100.0 * g0[1] / g0[0]);
            return;
        }
        // MINI_BOUND=1 (2026-11-24): certified bound on |V - W| for W = the shifted lower table, from the Bellman residual alone:
        // e(s) = |T W(s) - W(s)| + max over moves of the spawn average of e (exits are exact, so they add 0). Then |V(s) - W(s)| <= e(s).
        if ks > 0 && std::env::var("MINI_BOUND").is_ok() {
            let mut e: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
            for h in (0..=hmax).rev() { let ln = lay[h].len(); if ln == 0 { continue; }
                let a: Vec<f32> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); let w = leaf(i / ln, lay[h][i % ln] as usize);
                    let tw = (0..4).map(|d| qx(&b, d, &lf0)).fold(0f64, f64::max);
                    let le = |p: usize, hh: usize, x: usize| e[hh][p * lay[hh].len() + pos[x] as usize] as f64;
                    let prop = (0..4).map(|d| { let a2 = mv(&b, d); if a2 == b || code(&a2).is_none() { 0.0 } else { qx(&b, d, &le) } }).fold(0f64, f64::max);
                    ((tw - w).abs() + prop) as f32 }).collect();
                e[h] = a; }
            // exact reach of the exact player, for weighting
            let mut reach: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
            { let ne = free[p0].len(); for j in 0..ne { reach[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / ne as f32; reach[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / ne as f32; } }
            let (mut sr, mut se, mut sa, mut su_e, mut su_a, mut nn, mut emax, mut tight) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let (p, x) = (i / ln, lay[h][i % ln] as usize); let b = board(p, x);
                let ev = e[h][i] as f64; let av = (val[h][i] as f64 - leaf(p, x)).abs(); nn += 1.0; su_e += ev; su_a += av; if ev > emax { emax = ev; } if ev <= 2.0 * av + 1e-6 { tight += 1.0; }
                let r = reach[h][i]; if r == 0.0 { continue; } sr += r as f64; se += r as f64 * ev; sa += r as f64 * av;
                let mut bd = 4; let mut bq = -0.5f64; for d in 0..4 { let q = mvq(&b, d); if q > bq + 1e-7 { bq = q; bd = d; } } if bd == 4 { continue; }
                let a2 = mv(&b, bd); if let Some((p2, _)) = code(&a2) { let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>(); let mut bb = a2;
                    let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count(); if ne == 0 { continue; }
                    for &c in &free[p2] { if a2[c] != 0 { continue; } bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] += r * 0.9 / ne as f32;
                        bb[c] = 2; let x2 = code(&bb).unwrap().1; reach[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] += r * 0.1 / ne as f32; bb[c] = 0; } } } }
            let start = |vv: &dyn Fn(usize, usize) -> f64| { let (mut s, ne) = (0f64, free[p0].len()); for j in 0..ne { s += 0.9 * vv(1, pw[j]) + 0.1 * vv(2, 2 * pw[j]); } s / ne as f64 };
            let eb = start(&|h, x| e[h][p0 * lay[h].len() + pos[x] as usize] as f64); let ea = start(&|h, x| (val[h][p0 * lay[h].len() + pos[x] as usize] as f64 - leaf(p0, x)).abs());
            println!("bound k={}: from the start, certified |V - W| <= {:.6}, actual {:.6}; reach-weighted bound {:.6}, actual {:.6}; uniform bound {:.6}, actual {:.6}; worst bound {:.4}; bound within twice the actual on {:.2}% of states",
                ks, eb, ea, se / sr, sa / sr, su_e / nn, su_a / nn, emax, 100.0 * tight / nn);
            return;
        }
        // MINI_CSREAD with MINI_PLY=2 (architecture agent, 2026-11-24): the same player value over a window of three layers (a child sits one
        // or two layers above its parent), so the play pass holds a few layers instead of two arrays over every state. Same arithmetic.
        if csread.is_some() && ply == 2 {
            let mut w1: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3]; let mut wp: Vec<Vec<f32>> = vec![Vec::new(); hmax + 3];
            for h in (0..=hmax).rev() { if h + 3 <= hmax + 2 { w1[h + 3] = Vec::new(); wp[h + 3] = Vec::new(); } let ln = lay[h].len(); if ln == 0 { continue; }
                w1[h] = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); (0..4).map(|d| qx(&b, d, &lf0)).fold(0f64, f64::max) as f32 }).collect();
                let (r1, rp) = (&w1, &wp);
                let l1 = |p: usize, hh: usize, x: usize| r1[hh][p * lay[hh].len() + pos[x] as usize] as f64;
                let lv = |p: usize, hh: usize, x: usize| rp[hh][p * lay[hh].len() + pos[x] as usize] as f64;
                let a: Vec<f32> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize);
                    let mut bd = None; let mut bq = -0.5f64; for d in 0..4 { let v = qx(&b, d, &l1); if v > bq + 1e-12 { bq = v; bd = Some(d); } }
                    match bd { None => 0.0, Some(d) => qx(&b, d, &lv) as f32 } }).collect();
                wp[h] = a; }
            let (mut s, ne) = (0f64, free[p0].len()); for j in 0..ne { s += 0.9 * wp[1][p0 * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * wp[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] as f64; }
            println!("play9: exact NaN, player {:.9} (three-layer window)", s / ne as f64); return;
        }
        let v1: Vec<Vec<f32>> = if ply >= 2 { (0..hmax + 3).map(|h| { let ln = lay[h].len(); (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize);
            (0..4).map(|d| qx(&b, d, &lf0)).fold(0f64, f64::max) as f32 }).collect() }).collect() } else { Vec::new() };
        let lf1 = |p: usize, h: usize, x: usize| v1[h][p * lay[h].len() + pos[x] as usize] as f64;
        let pick = |b: &[u8; 16]| -> Option<usize> { let mut bd = None; let mut bq = -0.5f64;
            for d in 0..4 { let v = if ply >= 2 { qx(b, d, &lf1) } else { qx(b, d, &lf0) }; if v > bq + 1e-12 { bq = v; bd = Some(d); } } bd };
        let mut vp: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect(); let mut agree = vec![0usize; 2];
        for h in (0..=hmax).rev() { let ln = lay[h].len(); if ln == 0 { continue; }
            let a: Vec<(f32, bool)> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); match pick(&b) { None => (0.0, true),
                Some(d) => { let lv = |p: usize, hh: usize, x: usize| vp[hh][p * lay[hh].len() + pos[x] as usize] as f64; let v = qx(&b, d, &lv);
                    if csread.is_some() { return (v as f32, true); } let best = (0..4).map(|e| mvq(&b, e)).fold(-1f64, f64::max); (v as f32, mvq(&b, d) >= best - 1e-6) } } }).collect();
            for x in &a { agree[x.1 as usize] += 1; } vp[h] = a.into_iter().map(|x| x.0).collect(); }
        let start = |vv: &Vec<Vec<f32>>| { let (mut s, ne) = (0f64, free[p0].len()); for j in 0..ne {
            s += 0.9 * vv[1][p0 * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * vv[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] as f64; } s / ne as f64 };
        let ex = if csread.is_some() { f64::NAN } else { start(&val) }; println!("play9: exact {:.9}, player {:.9}", ex, start(&vp));
        println!("play k={} ply {}: exact {:.6}, player with shifted leaves {:.6}; its move is exact on {:.2}% of all states", ks, ply, ex, start(&vp), 100.0 * agree[1] as f64 / (agree[0] + agree[1]) as f64);
    }
    // MINI_RULE=k (2026-11-24): rule plus exceptions. The rule sees only the afterstates: a move that makes the goal
    // pair (exit worth more than 0) first, else among the moves that stay in the family the best score
    // (k = 0: none, 1: empty cells, 2: empty cells then adjacent equal pairs), ties by the order Up, Right, Left, Down.
    // Prints the value of the rule alone, and the exception table of the player 'rule when its move is exact, else
    // the exact move': its reachable states, its exceptions, and its value (equal to the exact value when it works).
    if let Ok(rs) = std::env::var("MINI_RULE") {
        let rk: usize = rs.parse().unwrap(); let tol: f64 = std::env::var("MINI_TOL").ok().map_or(1e-6, |s| s.parse().unwrap()); let p0: usize = std::env::var("MINI_START").ok().map_or(0, |s| s.parse().unwrap());
        let pairs = |b: &[u8; 16]| -> i64 { let mut s = 0; for c in 0..nc { if b[c] == 0 { continue; }
            if c % 4 < 3 && b[c + 1] == b[c] { s += 1; } if c + 4 < nc && b[c + 4] == b[c] { s += 1; } } s };
        let tq = |b: &[u8; 16], d: usize, vv: &Vec<Vec<f32>>| -> f64 { let a2 = mv(b, d);
            match code(&a2) { None => exit(&a2), Some((p2, _)) => { let (mut s, mut ne) = (0f64, 0); let mut bb = a2;
                let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>();
                for &c in &free[p2] { if a2[c] != 0 { continue; } ne += 1;
                    bb[c] = 1; let x1 = code(&bb).unwrap().1; s += 0.9 * vv[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] as f64;
                    bb[c] = 2; let x2 = code(&bb).unwrap().1; s += 0.1 * vv[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] as f64; bb[c] = 0; }
                if ne == 0 { 0.0 } else { s / ne as f64 } } } };
        // rk >= 10: one-ply play on a compact value. The value of a state is the mean exact value of its class under a
        // projection (10: placement and the counts of each free value; 11: placement, row 1 exact, counts below it;
        // 12: placement, rows 1 and 2 exact, counts in row 3). The table is one number per class.
        let qb: u32 = std::env::var("MINI_QUANT").ok().map_or(0, |s| s.parse().unwrap());
        let bits: u32 = std::env::var("MINI_BITS").ok().map_or(0, |s| s.parse().unwrap());
        let xin: std::collections::HashSet<u64> = std::env::var("MINI_XIN").ok().map_or(std::collections::HashSet::new(), |f| {
            let d = std::fs::read(&f).unwrap(); d.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() });
        let key = |p: usize, b: &[u8; 16]| -> u64 { let mut cnt = [0u64; 16];
            let exact_to = match rk % 10 { 1 => 8, 2 => 12, _ => 4 };
            let mut k: u64 = p as u64; for c in 4..exact_to { k = k * 17 + b[c] as u64; }
            for c in exact_to..nc { if free[p].contains(&c) { cnt[b[c] as usize] += 1; } }
            for v in 0..g { k = k * 17 + cnt[v]; }
            // CEGAR refinement (2026-11-24): MINI_BITS adds relations the bag forgets, MINI_XIN limits them to the listed base classes
            if bits == 0 || (xin.len() > 0 && !xin.contains(&k)) { return k; }
            let sc = pls[p].iter().find(|x| x.1 as usize == g).map_or(7, |x| x.0); let mut f: Vec<u64> = Vec::new();
            if bits & 1 != 0 { let mut n = 0; for c in 8..nc { if b[c] == 0 { continue; } if c % 4 < 3 && c + 1 < nc && b[c + 1] == b[c] { n += 1; } if c + 4 < nc && b[c + 4] == b[c] { n += 1; } } f.push(n); }
            if bits & 2 != 0 { let mut bc = 8; for c in 8..nc { if b[c] > b[bc] { bc = c; } } f.push(if b[bc] == 0 { 99 } else { bc as u64 }); }
            if bits & 4 != 0 { let mut m = 0; for c in 0..4 { if b[4 + c] != 0 && b[4 + c] as usize != g && 8 + c < nc && b[8 + c] == b[4 + c] { m |= 1 << c; } } f.push(m); }
            if bits & 8 != 0 { let mut m = 0; for c in 0..4 { if 8 + c < nc && b[8 + c] == 0 { m |= 1 << c; } } f.push(m); }
            if bits & 16 != 0 { f.push(if sc + 4 < nc { b[sc + 4] as u64 } else { 99 }); }
            if bits & 32 != 0 { let mut n = 0; for c in 8..12 { if c + 4 < nc && b[c] != 0 && b[c + 4] == b[c] { n += 1; } } f.push(n); }
            if bits & 64 != 0 { let mut bc = 8; for c in 8..12 { if b[c] > b[bc] { bc = c; } } f.push(bc as u64); }
            if bits & 128 != 0 { let mut m = 0; for c in 12..nc { if b[c] == 0 { m |= 1 << (c - 12); } } f.push(m); }
            let mut h = k ^ 0xcbf29ce484222325; for x in f { h = (h ^ (x + 1)).wrapping_mul(0x100000001b3); h ^= h >> 29; } h | (1u64 << 63) };
        let vh: Vec<Vec<f32>> = if rk >= 10 { let mut m: std::collections::HashMap<u64, (f64, u64)> = std::collections::HashMap::new();
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let b = board(i / ln, lay[h][i % ln] as usize);
                let e = m.entry(key(i / ln, &b)).or_insert((0.0, 0)); e.0 += val[h][i] as f64; e.1 += 1; } }
            println!("rule {}: compact value table {} classes", rk, m.len());
            (0..hmax + 3).map(|h| { let ln = lay[h].len(); (0..np * ln).map(|i| { let b = board(i / ln, lay[h][i % ln] as usize);
                let e = m[&key(i / ln, &b)]; let v = e.0 / e.1 as f64; (if qb > 0 { let l = ((1u64 << qb) - 1) as f64; (v * l).round() / l } else { v }) as f32 }).collect() }).collect() } else { Vec::new() };
        // MINI_RULE2=ET (2026-11-24): exceptions of exceptions. Where the class rule misses, a second class rule on a finer key
        // (row cells 4..ET exact, counts below, plus MINI_BITS2 relations) plays; only its misses are stored.
        let et2: usize = std::env::var("MINI_RULE2").ok().map_or(0, |s| s.parse().unwrap()); let bits2: u32 = std::env::var("MINI_BITS2").ok().map_or(0, |s| s.parse().unwrap());
        let key2 = |p: usize, b: &[u8; 16]| -> u64 { let mut cnt = [0u64; 16]; let mut k: u64 = p as u64 + 1000; for c in 4..et2 { k = k * 17 + b[c] as u64; }
            for c in et2..nc { if free[p].contains(&c) { cnt[b[c] as usize] += 1; } } for v in 0..g { k = k * 17 + cnt[v]; }
            if bits2 == 0 { return k; } let mut f: Vec<u64> = Vec::new();
            if bits2 & 2 != 0 { let mut bc = 8; for c in 8..nc { if b[c] > b[bc] { bc = c; } } f.push(if b[bc] == 0 { 99 } else { bc as u64 }); }
            if bits2 & 4 != 0 { let mut m = 0; for c in 0..4 { if b[4 + c] != 0 && b[4 + c] as usize != g && 8 + c < nc && b[8 + c] == b[4 + c] { m |= 1 << c; } } f.push(m); }
            if bits2 & 64 != 0 { let mut bc = 8; for c in 8..12 { if b[c] > b[bc] { bc = c; } } f.push(bc as u64); }
            let mut h = k ^ 0xcbf29ce484222325; for x in f { h = (h ^ (x + 1)).wrapping_mul(0x100000001b3); h ^= h >> 29; } h | (1u64 << 62) };
        let vh2: Vec<Vec<f32>> = if et2 > 0 { let mut m: std::collections::HashMap<u64, (f64, u64)> = std::collections::HashMap::new();
            for h in 0..=hmax { let ln = lay[h].len(); for i in 0..np * ln { let b = board(i / ln, lay[h][i % ln] as usize);
                let e = m.entry(key2(i / ln, &b)).or_insert((0.0, 0)); e.0 += val[h][i] as f64; e.1 += 1; } }
            println!("rule2 {} bits {}: {} classes", et2, bits2, m.len());
            (0..hmax + 3).map(|h| { let ln = lay[h].len(); (0..np * ln).map(|i| { let b = board(i / ln, lay[h][i % ln] as usize);
                let e = m[&key2(i / ln, &b)]; (e.0 / e.1 as f64) as f32 }).collect() }).collect() } else { Vec::new() };
        let rule2 = |b: &[u8; 16]| -> Option<usize> { let mut bq = -0.5f64; let mut bd = None;
            for &d in &[2usize, 1, 0, 3] { if mv(b, d) == *b { continue; } let v = tq(b, d, &vh2); if v > bq + 1e-12 { bq = v; bd = Some(d); } } bd };
        let rule = |b: &[u8; 16]| -> Option<usize> { let (mut bd, mut bs) = (None, i64::MIN);
            if rk >= 10 { let dl: f64 = std::env::var("MINI_DELTA").ok().map_or(0.0, |s| s.parse().unwrap());
                // rk 1x: best one-ply value on the classes; 2x: among moves within MINI_DELTA of it, most empty cells, then the order;
                // 3x: among them the first in the order Up, Right, Left, Down
                let mut qv = [-1f64; 4]; let mut bq = -0.5f64;
                for d in 0..4 { if mv(b, d) == *b { continue; } qv[d] = tq(b, d, &vh); if qv[d] > bq { bq = qv[d]; } }
                if bq < 0.0 { return None; }
                let (mut bs2, mut pick) = (i64::MIN, None);
                for &d in &[2usize, 1, 0, 3] { if qv[d] < 0.0 { continue; }
                    let sc: i64 = match rk / 10 { 1 => (qv[d] * 1e9) as i64, 2 => if qv[d] >= bq - dl - 1e-12 { let a2 = mv(b, d); (0..nc).filter(|&c| a2[c] == 0).count() as i64 } else { continue },
                        _ => if qv[d] >= bq - dl - 1e-12 { 0 } else { continue } };
                    if sc > bs2 { bs2 = sc; pick = Some(d); } }
                return pick; }
            for &d in &[2usize, 1, 0, 3] { let a2 = mv(b, d); if a2 == *b { continue; }
                let sc = match code(&a2) { Some(_) => { let e = (0..nc).filter(|&c| a2[c] == 0).count() as i64; match rk { 0 => 0, 1 => e, _ => e * 64 + pairs(&a2) } },
                    None => if exit(&a2) > 0.0 { 1i64 << 40 } else { continue } };
                if sc > bs { bs = sc; bd = Some(d); } }
            bd };
        // the player's move: the rule's move when it is within 1e-6 of the best, else the exact argmax
        let star = |b: &[u8; 16]| -> (Option<usize>, bool) { let q: Vec<f64> = (0..4).map(|d| mvq(b, d)).collect();
            let best = q.iter().cloned().fold(-1.0, f64::max); if best < 0.0 { return (None, false); }
            if let Some(d) = rule(b) { if q[d] >= best - tol { return (Some(d), false); } }
            if et2 > 0 { if let Some(d) = rule2(b) { if q[d] >= best - tol { return (Some(d), false); } } }
            let mut bd = 0; for d in 0..4 { if q[d] > q[bd] + 1e-9 { bd = d; } } (Some(bd), true) };
        let miss1 = |b: &[u8; 16]| -> bool { if et2 == 0 { return false; } let q: Vec<f64> = (0..4).map(|d| mvq(b, d)).collect();
            let best = q.iter().cloned().fold(-1.0, f64::max); if best < 0.0 { return false; } match rule(b) { Some(d) => q[d] < best - tol, None => true } };
        let mut vr: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect(); let mut vs = vr.clone();
        for h in (0..=hmax).rev() { let ln = lay[h].len(); if ln == 0 { continue; }
            let a: Vec<f32> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); match rule(&b) { None => 0.0, Some(d) => tq(&b, d, &vr) as f32 } }).collect();
            let s: Vec<f32> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize); match star(&b).0 { None => 0.0, Some(d) => tq(&b, d, &vs) as f32 } }).collect();
            vr[h] = a; vs[h] = s; }
        let start = |vv: &Vec<Vec<f32>>| { let (mut s, ne) = (0f64, free[p0].len()); for j in 0..ne {
            s += 0.9 * vv[1][p0 * lay[1].len() + pos[pw[j]] as usize] as f64 + 0.1 * vv[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] as f64; } s / ne as f64 };
        println!("rule {} tol {:e}: exact {:.6}, rule alone {:.6}, rule plus exceptions {:.6}", rk, tol, start(&val), start(&vr), start(&vs));
        // forward reach of the player, and its exceptions
        let mut reach: Vec<Vec<f32>> = (0..hmax + 3).map(|h| vec![0f32; np * lay[h].len()]).collect();
        { let ne = free[p0].len(); for j in 0..ne { reach[1][p0 * lay[1].len() + pos[pw[j]] as usize] += 0.9 / ne as f32; reach[2][p0 * lay[2].len() + pos[2 * pw[j]] as usize] += 0.1 / ne as f32; } }
        let (mut nall, mut nreach, mut nexc, mut mexc, mut nrel) = (0usize, 0usize, 0usize, 0f64, 0usize);
        let base = |p: usize, b: &[u8; 16]| -> u64 { let mut cnt = [0u64; 16]; let exact_to = match rk % 10 { 1 => 8, 2 => 12, _ => 4 };
            let mut k: u64 = p as u64; for c in 4..exact_to { k = k * 17 + b[c] as u64; }
            for c in exact_to..nc { if free[p].contains(&c) { cnt[b[c] as usize] += 1; } } for v in 0..g { k = k * 17 + cnt[v]; } k };
        let mut xout: std::collections::HashSet<u64> = std::collections::HashSet::new();
        let mut excl: Vec<usize> = vec![0; hmax + 3]; let mut looked: std::collections::HashSet<u64> = std::collections::HashSet::new(); let mut looked2: std::collections::HashSet<u64> = std::collections::HashSet::new(); let mut nmiss1 = 0usize;
        for h in 0..=hmax { let ln = lay[h].len(); if ln == 0 { continue; }
            let st: Vec<(Option<usize>, bool, bool, bool)> = (0..np * ln).into_par_iter().map(|i| { let b = board(i / ln, lay[h][i % ln] as usize);
                let q: Vec<f64> = (0..4).map(|d| mvq(&b, d)).collect(); let best = q.iter().cloned().fold(-1.0, f64::max);
                let rel = q.iter().filter(|&&v| v >= 0.0).count() >= 2 && q.iter().any(|&v| v >= 0.0 && v < best - 1e-6);
                let (d, e) = star(&b); (d, e, rel, miss1(&b)) }).collect();
            for i in 0..np * ln { let (d, e, rel, m1) = st[i]; if d.is_some() { nall += 1; } let r = reach[h][i]; if r == 0.0 { continue; }
                nreach += 1; if rel { nrel += 1; } if e { nexc += 1; mexc += r as f64; excl[h] += 1; }
                let d = match d { None => continue, Some(d) => d }; let b = board(i / ln, lay[h][i % ln] as usize); let a2 = mv(&b, d);
                if rk >= 10 { for d2 in 0..4 { let a3 = mv(&b, d2); if a3 == b { continue; } if let Some((p3, _)) = code(&a3) { let mut b3 = a3;
                    for &c in &free[p3] { if a3[c] != 0 { continue; } for t in [1u8, 2] { b3[c] = t; looked.insert(key(p3, &b3)); if e { xout.insert(base(p3, &b3)); } if m1 { looked2.insert(key2(p3, &b3)); } } b3[c] = 0; } } } }
                if m1 { nmiss1 += 1; }
                if let Some((p2, _)) = code(&a2) { let h2 = free[p2].iter().map(|&c| hv(a2[c] as usize)).sum::<usize>(); let mut bb = a2;
                    let ne = free[p2].iter().filter(|&&c| a2[c] == 0).count(); if ne == 0 { continue; }
                    for &c in &free[p2] { if a2[c] != 0 { continue; }
                        bb[c] = 1; let x1 = code(&bb).unwrap().1; reach[h2 + 1][p2 * lay[h2 + 1].len() + pos[x1] as usize] += r * 0.9 / ne as f32;
                        bb[c] = 2; let x2 = code(&bb).unwrap().1; reach[h2 + 2][p2 * lay[h2 + 2].len() + pos[x2] as usize] += r * 0.1 / ne as f32; bb[c] = 0; } } } }
        println!("rule {}: states with a move {}, reached by the player {}, decision-relevant among them {}, exceptions {} (reach mass {:.6}); \
compression of the full table {:.1}x, of the reached table {:.1}x", rk, nall, nreach, nrel, nexc, mexc, nall as f64 / nexc.max(1) as f64, nreach as f64 / nexc.max(1) as f64);
        if let Ok(f) = std::env::var("MINI_XOUT") { let mut o: Vec<u8> = Vec::new(); for k in &xout { o.extend_from_slice(&k.to_le_bytes()); } std::fs::write(&f, o).unwrap();
            println!("rule {}: {} base classes looked up at exceptions written to {}", rk, xout.len(), f); }
        if rk >= 10 { println!("rule {}: classes the player looks up {}; table = looked-up classes + exceptions = {}, compression of the full table {:.1}x, of the reached table {:.1}x",
            rk, looked.len(), looked.len() + nexc, nall as f64 / (looked.len() + nexc) as f64, nreach as f64 / (looked.len() + nexc) as f64); }
        if et2 > 0 { println!("rule {} then rule2 {} bits {}: first-level misses {}, second-level classes looked up {}, stored exceptions {}; table = {} + {} + {} = {}, compression of the full table {:.1}x",
            rk, et2, bits2, nmiss1, looked2.len(), nexc, looked.len(), looked2.len(), nexc, looked.len() + looked2.len() + nexc, nall as f64 / (looked.len() + looked2.len() + nexc) as f64); }
        let el: Vec<String> = (0..=hmax).filter(|&h| excl[h] > 0).map(|h| format!("{}:{}", h, excl[h])).collect(); println!("rule {}: exceptions by layer (half-sum:count) {}", rk, el.join(" "));
    }
}
