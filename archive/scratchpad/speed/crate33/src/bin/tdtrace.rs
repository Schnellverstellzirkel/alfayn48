//! tdtrace NET ARCH OUT --tables T,T --lo S --hi S [--eta E] [--epochs K] [--hold H] [--seed S] TRACE... : TD(0) of a
//! network over the afterstates of played games (networks agent, 2026-11-21, after the Lean agent's tunnel, THEORY
//! 9.43). TRACE files are `luck --trace F --tracex` output: per game b0 x0 b1 x1 ... bT, then a zero word. A record is
//! an afterstate x_t with lo <= tile sum < hi whose table (Net::table_of) is in --tables. Its target is r_(t+1) +
//! v(x_(t+1)) with the move the player made, 0 when b_(t+1) has no legal move, and no record when the game ends with a
//! 32768 (a won game stops, so its last value is not 0). One epoch visits the records in a shuffled order and moves
//! v(x_t) toward its target with the current weights (semi-gradient TD(0), lock-free on all cores as in distill: the
//! 64 weights the board reads each move by eta x error / 64). Every H-th game is held out and reports the rms and the
//! mean TD error before and after each epoch. Only the tables of --tables plus the ones the targets read are loaded
//! (G2048_TDLOAD, default 1,4,6,7,8,9,10,11 with the tables of --tables), and OUT is a copy of NET in which only the tables of
//! --tables are rewritten: every other byte of OUT is the byte of NET. The table rule comes from the environment as
//! for every reader of the network. The table use of all afterstates of the traces (inside and outside the window) is
//! printed first, to show that the trained tables are read inside the window only.
use g2048::{board::*, net::{syms, tile_sum, Net, W}};
use rayon::prelude::*;

fn opt(a: &[String], k: &str) -> Option<String> { a.iter().position(|x| x == k).map(|i| a[i + 1].clone()) }

/// G2048_TDWIN=C (networks agent 2026-11-22, the user: only reaching the 32768 counts): the win target. Rewards are dropped, a
/// won game's last afterstate gets the target C, a dead one 0, so a trained table learns C times the probability of reaching
/// the 32768 from its afterstate (in point units, so the search and the other tables need no change). 0 or unset: points.
fn winc() -> f32 { static W: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *W.get_or_init(|| std::env::var("G2048_TDWIN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0)) }
/// G2048_TDWINMC=1 with G2048_TDWIN=C: the Monte Carlo form, every record of a won game gets the target C and every record of
/// a lost game 0 (cut games left out), so one pass fits C times the share of wins from each afterstate under the trace players.
fn winmc() -> bool { std::env::var("G2048_TDWINMC").map(|v| v == "1").unwrap_or(false) && winc() > 0.0 }
fn wintot() -> bool { std::env::var("G2048_TDWINTOT").map_or(false, |v| v == "1") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, arch, out) = (&a[1], &a[2], &a[3]);
    let list = |s: String| -> Vec<usize> { s.split(',').map(|x| x.parse().unwrap()).collect() };
    let train_t: Vec<usize> = list(opt(&a, "--tables").expect("--tables"));
    let lo: u64 = opt(&a, "--lo").expect("--lo").parse().unwrap();
    let hi: u64 = opt(&a, "--hi").expect("--hi").parse().unwrap();
    let eta: f32 = opt(&a, "--eta").map_or(0.01, |x| x.parse().unwrap());
    let epochs: usize = opt(&a, "--epochs").map_or(1, |x| x.parse().unwrap());
    let hold: usize = opt(&a, "--hold").map_or(20, |x| x.parse().unwrap());
    let seed: u64 = opt(&a, "--seed").map_or(1, |x| x.parse().unwrap());
    let flags = ["--tables", "--lo", "--hi", "--eta", "--epochs", "--hold", "--seed", "--h1", "--h2"];
    let mut traces: Vec<String> = Vec::new();
    let mut i = 4; while i < a.len() { if a[i] == "--pairs" || a[i] == "--mcbias" { i += 1; } else if flags.contains(&a[i].as_str()) { i += 2; } else { traces.push(a[i].clone()); i += 1; } }
    let mcbias = a.iter().any(|x| x == "--mcbias");
    let t0 = std::time::Instant::now();
    let pats = g2048::net::patterns(arch); let tl = pats.len() << (4 * pats[0].len());
    let nt = std::fs::metadata(path).expect("weights").len() as usize / 4 / tl;
    let mut load_t: Vec<usize> = std::env::var("G2048_TDLOAD").ok().filter(|v| v != "all").map_or(vec![1, 4, 6, 7, 8, 9, 10, 11], |s| list(s));
    load_t.extend(&train_t); load_t.retain(|&t| t < nt); load_t.sort(); load_t.dedup();
    // --epochs 0 (a reading only): the whole network through W::load (the shared copy when there is one)
    // data agent, 2026-11-21: G2048_TDCOMPACT=1 keeps the trained slots in a compact array (src/repr_tdw.rs) over the shared
    // mapping; G2048_TDCOW=1 trains the shared mapping (MAP_PRIVATE) in place, so only the pages that updates write become
    // private. Both give the bytes of the dense run (one thread: same OUT md5).
    let compact = std::env::var("G2048_TDCOMPACT").map_or(false, |v| v == "1");
    let cow = std::env::var("G2048_TDCOW").map_or(false, |v| v == "1");
    let mut net = if compact || cow { Net::from_weights(W::load_tables(path, tl, &load_t), arch) } else if epochs == 0 && std::env::var("G2048_TDLOAD").map_or(false, |v| v == "all") { load_t = (0..nt).collect(); Net::from_weights(W::load(path), arch) } else { Net::from_weights(W::from(g2048::net::load_f32_tables(path, tl, &load_t)), arch) };
    let t = Tables::new();
    println!("tdtrace | {path}: {nt} tables, loaded {load_t:?}, trained {train_t:?} | window {lo} to {hi} | eta {eta} | {epochs} epochs | {} traces", traces.len());
    // G2048_TDMARGIN=M (networks agent 2026-11-23, after blk0: trajectory TD trains only the played afterstate, so the unplayed
    // ones keep arbitrary values and the search picks them; the offline-RL extrapolation error, Fujimoto et al. 1812.02900).
    // Each trained board to move b_k also gives a margin record (b_k, x_k): after every TD pass, each unplayed legal afterstate
    // x' of b_k with r' + v(x') > r_k + v(x_k) - M moves down and x_k up, each by eta e / 2 with e = min(M, r' + v(x') - (r_k + v(x_k) - M))
    // (a pairwise hinge, the large-margin loss of learning from demonstrations). 0 or unset: off.
    let margin: f32 = std::env::var("G2048_TDMARGIN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    assert!(margin == 0.0 || !compact, "G2048_TDMARGIN needs the dense or copy-on-write weights (not G2048_TDCOMPACT)");
    let mrec_all: std::sync::Mutex<Vec<(u64, u64)>> = std::sync::Mutex::new(Vec::new());
    // records: (afterstate, next afterstate or 0, reward of the next move, held out)
    let per_file: Vec<(Vec<(u64, u64, u32, bool)>, Vec<(f32, u8, bool)>, Vec<[u64; 2]>, u64, u64, u64)> = traces.iter().enumerate().map(|(fi, f)| {   // one file at a time: the memory peak is one trace
        // a path "b:FILE" holds boards to move only (the record player's traces): every afterstate is rebuilt as the move
        // whose result plus one new 2 or 4 is the next board; a game whose next board no move explains is cut there
        // a path "m:FILE" (or "m:b:FILE") is measured only: all its games are held out and none trains (--mcbias)
        let (monly, f) = match f.strip_prefix("m:") { Some(x) => (true, x), None => (false, f.as_str()) };
        let (bonly, f) = match f.strip_prefix("b:") { Some(x) => (true, x), None => (false, f) };
        let w: Vec<u64> = g2048::repr_trace::read_any(f);   // raw words, or a coded copy (G2048RT1/RT2) word for word (data agent)
        let w: Vec<u64> = if !bonly { w } else {
            let mut o = Vec::with_capacity(2 * w.len()); let mut s = 0usize;
            while s < w.len() {
                let mut e = s; while e < w.len() && w[e] != 0 { e += 1; }
                let g = &w[s..e]; s = e + 1;
                for k in 0..g.len() {
                    o.push(g[k]);
                    if k + 1 == g.len() { break; }
                    let nx = (0..4).find_map(|d| { let (m, _) = t.mv(g[k], d); if m == g[k] { return None; }
                        let df = m ^ g[k + 1]; let mut cells = 0; let mut ok = true;
                        for i in 0..16 { if (df >> (4 * i)) & 15 != 0 { cells += 1; let (a0, a1) = ((m >> (4 * i)) & 15, (g[k + 1] >> (4 * i)) & 15); if a0 != 0 || (a1 != 1 && a1 != 2) { ok = false; } } }
                        if ok && cells == 1 { Some(m) } else { None } });
                    match nx { Some(m) => o.push(m), None => break }   // the game ends on b_k: no record for x_(k-1) (a cut game)
                }
                o.push(0);
            }
            o };
        let mut recs = Vec::new(); let mut mc: Vec<(f32, u8, bool)> = Vec::new(); let mut use_t = vec![[0u64; 2]; 16];
        let (mut games, mut won_skip, mut cut) = (0u64, 0u64, 0u64);
        let mut s = 0usize;
        while s < w.len() {
            let mut e = s; while e < w.len() && w[e] != 0 { e += 1; }
            // a file that a filler is still writing ends inside a game: that game is left out (counted as cut)
            if e == w.len() { if e > s { cut += 1; } break; }
            let g = &w[s..e]; s = e + 1;
            if g.is_empty() { continue; }
            if g.len() % 2 == 0 { cut += 1; continue; }
            games += 1;
            let held = monly || ((fi as u64 * 1_000_003 + games) % hold as u64) == 0;
            assert!(g.len() % 2 == 1, "{f}: a game of {} words (a --tracex trace has an odd count)", g.len());
            let last = g[g.len() - 1];
            let won = max_exp(last) >= 15;
            let dead = (0..4).all(|d| t.mv(last, d).0 == last);
            let oc: u8 = if won { 1 } else if dead { 0 } else { 2 };
            // the points still to come after afterstate x_k (k odd): the rewards of the later moves of the game
            let mut ret = vec![0f32; g.len()];
            if mcbias { let mut acc = 0f64; let mut k = g.len() as isize - 2;
                while k >= 1 { let ku = k as usize; ret[ku] = acc as f32;
                    let r = (0..4).find_map(|d| { let (m, r) = t.mv(g[ku - 1], d); if m == g[ku] { Some(r) } else { None } }).unwrap_or(0); acc += r as f64; k -= 2; } }
            let mut mloc: Vec<(u64, u64)> = Vec::new();
            for k in (1..g.len()).step_by(2) {
                let x = g[k];
                let ts = tile_sum(x); let inw = ts >= lo && ts < hi;
                let tx = net.table_of(x); use_t[tx.min(15)][inw as usize] += 1;
                if !inw || !train_t.contains(&tx) { continue; }
                if margin > 0.0 && !held { mloc.push((g[k - 1], x)); }
                if k + 2 < g.len() {
                    let (b1, x1) = (g[k + 1], g[k + 2]);
                    let r = if winmc() { 0 } else { (0..4).find_map(|d| { let (m, r) = t.mv(b1, d); if m == x1 { Some(r) } else { None } }).expect("a trace move that no direction makes") };   // the Monte Carlo win target needs no reward (and no move that explains a recoded trace, networks agent 2026-11-23)
                    if winmc() { if oc == 2 { cut += 1; continue; } recs.push((x, if oc == 1 { u64::MAX } else { 0 }, 0, held)); mc.push((ret[k], oc, monly)); continue; }
                    let x1 = if winc() > 0.0 && max_exp(x1) >= 15 { u64::MAX } else { x1 }; recs.push((x, x1, r, held)); mc.push((ret[k], oc, monly));
                } else if winmc() && !won && !dead { cut += 1; } else if won { if winc() > 0.0 { recs.push((x, u64::MAX, 0, held)); mc.push((ret[k], oc, monly)); } else { won_skip += 1; } } else if dead { recs.push((x, 0, 0, held)); mc.push((0.0, oc, monly)); } else { cut += 1; }
            }
            if !mloc.is_empty() { mrec_all.lock().unwrap().extend(mloc); }
        }
        (recs, mc, use_t, games, won_skip, cut)
    }).collect();
    let mrec: Vec<(u64, u64)> = mrec_all.into_inner().unwrap();
    if margin > 0.0 { println!("tdtrace | margin {margin}: {} margin records (boards to move of the trained afterstates)", mrec.len()); }
    let mut mc: Vec<(f32, u8, bool)> = Vec::new();
    let mut recs: Vec<(u64, u64, u32, bool)> = Vec::new(); let mut use_t = vec![[0u64; 2]; 16]; let (mut games, mut won_skip, mut cut) = (0, 0, 0);
    for (r, m, u, g, ws, c) in per_file { recs.extend(r); mc.extend(m); for k in 0..16 { use_t[k][0] += u[k][0]; use_t[k][1] += u[k][1]; } games += g; won_skip += ws; cut += c; }
    println!("tdtrace | {games} games, {} records ({} held out), {won_skip} last moves of won games and {cut} of cut games left out | read in {:.0} s", recs.len(), recs.iter().filter(|r| r.3).count(), t0.elapsed().as_secs_f64());
    for k in 0..16 { if use_t[k] != [0, 0] { println!("tdtrace | table {k:2}: {:11} afterstates outside the window, {:11} inside{}", use_t[k][0], use_t[k][1], if train_t.contains(&k) { "  (trained)" } else { "" }); } }
    for &k in &train_t { if use_t[k][0] > 0 { println!("tdtrace | WARNING: trained table {k} is read by {} afterstates outside the window", use_t[k][0]); } }
    let missing = recs.iter().filter(|r| r.1 != 0 && !load_t.contains(&net.table_of(r.1))).count();
    assert!(missing == 0, "{missing} targets read a table that is not loaded (G2048_TDLOAD)");
    let (held, train): (Vec<usize>, Vec<usize>) = (0..recs.len()).partition(|&i| recs[i].3);
    let wp = net.w.as_mut_ptr() as usize;
    // G2048_TDWINAFF=1 with the Monte Carlo win target (networks agent 2026-11-23, Jaskowski's promotion): before the passes, each trained
    // table is mapped onto the win scale by the least-squares line of target on value over its training records (V -> a + b V, every
    // weight w -> b w + a/64), so weights that no record visits keep the base's order on the new scale instead of points
    if winmc() && std::env::var("G2048_TDWINAFF").map_or(false, |v| v == "1") {
        let tl = net.pats.len() << net.sh; let nw = (8 * net.pats.len()) as f64;
        for &k in &train_t {
            // the slope is taken within tile-sum bins of 64 (Lemma 150: a term keyed on the tile sum cannot change a move at fixed
            // depth, and across sums points still to come fall while the win share rises, so the pooled slope is meaningless)
            let nb = 1usize << 11;
            let acc = train.par_iter().filter(|&&i| net.table_of(recs[i].0) == k).fold(|| vec![[0f64; 5]; nb], |mut acc, &i| {
                // G2048_TDWINTOT=1: the regressor is the total points (the banked score of the board, sum over tiles 2^k of (k-1) 2^k, plus
                // its value), which is what f94's search compares (reward + value); the value alone is confounded by points already banked
                let x = net.v(recs[i].0) as f64 + if wintot() { (0..16).map(|c| { let k = (recs[i].0 >> (4 * c)) & 15; if k >= 2 { ((k - 1) << k) as f64 } else { 0.0 } }).sum::<f64>() } else { 0.0 };
                let y = if recs[i].1 == u64::MAX { winc() as f64 } else { 0.0 };
                let e = &mut acc[((tile_sum(recs[i].0) >> 6) as usize).min(nb - 1)]; e[0] += 1.0; e[1] += x; e[2] += y; e[3] += x * x; e[4] += x * y; acc })
                .reduce(|| vec![[0f64; 5]; nb], |mut p, q| { for j in 0..nb { for c in 0..5 { p[j][c] += q[j][c]; } } p });
            let (mut n, mut sx, mut sy, mut vw, mut cw2) = (0f64, 0f64, 0f64, 0f64, 0f64);
            for e in &acc { if e[0] < 2.0 { continue; } n += e[0]; sx += e[1]; sy += e[2]; vw += e[3] - e[1] * e[1] / e[0]; cw2 += e[4] - e[1] * e[2] / e[0]; }
            if n < 1000.0 { println!("tdtrace | winaff table {k:2}: {n} records, left as it is"); continue; }
            let (mx, my) = (sx / n, sy / n); let b0 = cw2 / vw;
            // a slope at or below zero: the base orders the boards of one tile sum against the win, so its order is dropped (b = 0)
            let b = b0.max(0.0); let a = my - b * mx;
            if !(b0 > 0.0) { println!("tdtrace | winaff table {k:2}: slope within sums {b0:.4}, set to 0 (the table starts flat at the win share)"); }
            let w = wp as *mut f32; let (bf, cf) = (b as f32, (a / nw) as f32);
            for j in k * tl..(k + 1) * tl { unsafe { *w.add(j) = bf * *w.add(j) + cf; } }
            println!("tdtrace | winaff table {k:2}: {n} records, mean value {mx:.0}, win share {:.4}, V -> {a:.0} + {b:.4} V (slope within tile-sum bins)", my / winc() as f64);
        }
    }
    let cw = if compact { let c = g2048::repr_tdw::TdW::build(&net, &train_t, train.iter().map(|&i| recs[i].0));
        println!("tdtrace | compact weights: {} slots updated, {:.0} MB | {:.0} s", c.len(), c.bytes() as f64 / 1e6, t0.elapsed().as_secs_f64()); Some(c) } else { None };
    let vv = |x: u64| -> f32 { match &cw { Some(c) => c.v(x), None => net.v(x) } };
    let h1: Vec<(u64, f32, u32)> = opt(&a, "--h1").map_or(Vec::new(), |f| std::fs::read(f).expect("h1").chunks_exact(16).map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), f32::from_le_bytes(c[8..12].try_into().unwrap()), u32::from_le_bytes(c[12..16].try_into().unwrap()))).collect());
    let h2: Vec<(u64, usize, usize)> = opt(&a, "--h2").map_or(Vec::new(), |f| std::fs::read_to_string(f).expect("h2").lines().filter_map(|l| { let v: Vec<&str> = l.split_whitespace().collect(); if v.len() < 3 { None } else { Some((u64::from_str_radix(v[0], 16).unwrap(), v[1].parse().unwrap(), v[2].parse().unwrap())) } }).collect());
    let tb = &t;
    let report = |net: &Net, tag: &str| {
        let (se, e, v): (f64, f64, f64) = held.par_iter().map(|&i| { let (x, x1, r, _) = recs[i]; let y = if x1 == 0 { 0.0 } else if x1 == u64::MAX { winc() } else { (if winc() > 0.0 { 0.0 } else { r as f32 }) + vv(x1) }; let vx = vv(x); let d = (y - vx) as f64; (d * d, d, vx as f64) }).reduce(|| (0.0, 0.0, 0.0), |p, q| (p.0 + q.0, p.1 + q.1, p.2 + q.2));
        let n = held.len().max(1) as f64;
        println!("tdtrace | {tag}: held-out TD error rms {:.1}, mean {:+.1} (target minus value), mean value {:.1} | {:.0} s", (se / n).sqrt(), e / n, v / n, t0.elapsed().as_secs_f64());
        for &k in &train_t {
            let (se, e, v, c): (f64, f64, f64, f64) = held.par_iter().filter(|&&i| net.table_of(recs[i].0) == k).map(|&i| { let (x, x1, r, _) = recs[i]; let y = if x1 == 0 { 0.0 } else if x1 == u64::MAX { winc() } else { (if winc() > 0.0 { 0.0 } else { r as f32 }) + vv(x1) }; let vx = vv(x); let d = (y - vx) as f64; (d * d, d, vx as f64, 1.0) }).reduce(|| (0.0, 0.0, 0.0, 0.0), |p, q| (p.0 + q.0, p.1 + q.1, p.2 + q.2, p.3 + q.3));
            let c1 = c.max(1.0);
            println!("tdtrace |   table {k:2}: {c:8} held-out records, rms {:.1}, mean {:+.1}, mean value {:.1}", (se / c1).sqrt(), e / c1, v / c1);
        }
        // --mcbias: mean of v(x) minus the points the game really scored after x, on the held-out records, by table, by the
        // outcome of the game (lost, won: until the 32768, which stops the game) and by source (m: files apart)
        if mcbias {
            for src in [false, true] { for oc in [0u8, 1u8] { for &k in &train_t {
                let (sb, sq, c): (f64, f64, f64) = held.par_iter().filter(|&&i| mc[i].2 == src && mc[i].1 == oc && net.table_of(recs[i].0) == k).map(|&i| { let d = (vv(recs[i].0) - mc[i].0) as f64; (d, d * d, 1.0) }).reduce(|| (0.0, 0.0, 0.0), |p, q| (p.0 + q.0, p.1 + q.1, p.2 + q.2));
                if c >= 50.0 { let sd = ((sq / c - (sb / c).powi(2)).max(0.0) / c).sqrt();
                    println!("tdtrace |   mcbias {} {} table {k:2}: {c:8} records, value minus the real points {:+9.1} +- {:7.1}", if src { "m-files " } else { "held-out" }, if oc == 0 { "lost" } else { "won " }, sb / c, sd); } } } }
        }
        // --h1 F: label groups (distill format, bit 31 of the reward on the first record of a board); the share of boards
        // where the 1-ply move (reward + value) is the labels' move (reward + label)
        if !h1.is_empty() {
            let mut gs: Vec<(usize, usize)> = Vec::new();
            for (i, r) in h1.iter().enumerate() { if r.2 >> 31 == 1 || gs.is_empty() { gs.push((i, 0)); } gs.last_mut().unwrap().1 += 1; }
            let (mut agree, mut nb, mut unl, mut tieok) = (0usize, 0usize, 0usize, 0usize);
            for &(s0, k) in &gs { if k < 2 { continue; }
                let g = &h1[s0..s0 + k];
                if g.iter().any(|r| !load_t.contains(&net.table_of(r.0))) { unl += 1; continue; }
                let rw = |r: &(u64, f32, u32)| (r.2 & 0x7fff_ffff) as f32;
                let bl = (0..k).max_by(|&p, &q| (rw(&g[p]) + g[p].1).partial_cmp(&(rw(&g[q]) + g[q].1)).unwrap()).unwrap();
                let bn = (0..k).max_by(|&p, &q| (rw(&g[p]) + vv(g[p].0)).partial_cmp(&(rw(&g[q]) + vv(g[q].0))).unwrap()).unwrap();
                let lmax = g.iter().map(|r| r.1).fold(f32::MIN, f32::max);
                nb += 1; if bl == bn { agree += 1; } if g[bn].1 >= lmax - 1.0 { tieok += 1; } }
            println!("tdtrace |   h1: the labels' move on {:.2}% of {nb} boards, a move of the best win rate on {:.2}% ({unl} boards read a table not loaded)", 100.0 * agree as f64 / nb.max(1) as f64, 100.0 * tieok as f64 / nb.max(1) as f64);
        }
        // --h2 F: lines "board a b band"; the share where the 1-ply score prefers move b (the corner-breaking move)
        if !h2.is_empty() {
            let (mut pb, mut n) = (0usize, 0usize);
            for &(b, ma, mb) in &h2 { let (xa, ra) = tb.mv(b, ma); let (xb, rb) = tb.mv(b, mb);
                if !load_t.contains(&net.table_of(xa)) || !load_t.contains(&net.table_of(xb)) { continue; }
                n += 1; if rb as f32 + vv(xb) > ra as f32 + vv(xa) { pb += 1; } }
            println!("tdtrace |   h2: 1-ply prefers move b on {:.2}% of {n} decisions", 100.0 * pb as f64 / n.max(1) as f64);
            // G2048_H2DUMP=F: per decision the board, then move, reward and value of every legal move (for comparisons of nets)
            if let Ok(fname) = std::env::var("G2048_H2DUMP") { if tag == "before" {
                let mut o = String::new();
                for &(b, ma, mb) in &h2 { o += &format!("{b:016x} {ma} {mb}"); for d in 0..4 { let (x, r) = tb.mv(b, d); if x != b { o += &format!(" {d}:{r}:{:.1}", vv(x)); } } o += "\n"; }
                std::fs::write(&fname, o).expect("h2dump"); } }
        }
    };
    report(&net, "before");
    // --pairs: mean TD error over all records by (table of the afterstate, table of the next afterstate); a pair of two
    // tables is a transition that crosses a stage boundary (or a tightness switch)
    if a.iter().any(|x| x == "--pairs") {
        let m = nt.max(12);
        let acc = recs.par_iter().fold(|| vec![(0f64, 0f64, 0u64); m * (m + 1)], |mut acc, &(x, x1, r, _)| {
            let (t0, t1) = (net.table_of(x), if x1 == 0 || x1 == u64::MAX { m } else { net.table_of(x1) });
            let y = if x1 == 0 { 0.0 } else if x1 == u64::MAX { winc() } else { (if winc() > 0.0 { 0.0 } else { r as f32 }) + vv(x1) }; let d = (y - vv(x)) as f64;
            let e = &mut acc[t0 * (m + 1) + t1]; e.0 += d; e.1 += d * d; e.2 += 1; acc
        }).reduce(|| vec![(0f64, 0f64, 0u64); m * (m + 1)], |mut p, q| { for i in 0..p.len() { p[i].0 += q[i].0; p[i].1 += q[i].1; p[i].2 += q[i].2; } p });
        for t0 in 0..m { for t1 in 0..=m { let e = acc[t0 * (m + 1) + t1]; if e.2 >= 200 {
            let n = e.2 as f64; let sd = ((e.1 / n - (e.0 / n).powi(2)).max(0.0) / n).sqrt();
            println!("tdtrace | pair {t0:2} -> {}: {:10} transitions, mean TD error {:+9.1} +- {:7.1}, rms {:8.1}", if t1 == m { "dead".to_string() } else { format!("{t1:4}") }, e.2, e.0 / n, sd, (e.1 / n).sqrt()); } } }
    }
    let np = net.pats.len(); let sh = net.sh;
    let mut order = train.clone();
    let mut rng = seed ^ 0x9E3779B97F4A7C15;
    for ep in 1..=epochs {
        for i in (1..order.len()).rev() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let j = (rng % (i as u64 + 1)) as usize; order.swap(i, j); }
        let nr = &net;
        order.par_chunks(4096).for_each(|ch| {
            let w = wp as *mut f32;
            for &i in ch {
                let (x, x1, r, _) = recs[i];
                let y = if x1 == 0 { 0.0 } else if x1 == u64::MAX { winc() } else { (if winc() > 0.0 { 0.0 } else { r as f32 }) + vv(x1) };
                let step = eta * (y - vv(x)) / (8 * np) as f32;
                if let Some(c) = &cw { c.update(x, step); continue; }
                let base = nr.stage_base(x);
                for s in syms(x) { for p in 0..np { unsafe { *w.add(base + ((p << sh) | nr.index(s, p))) += step; } } }
            }
        });
        if margin > 0.0 {
            // the margin pass (G2048_TDMARGIN): unplayed afterstates of trained boards held at least M below the played one
            let mut mo: Vec<usize> = (0..mrec.len()).collect();
            for i in (1..mo.len()).rev() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let j = (rng % (i as u64 + 1)) as usize; mo.swap(i, j); }
            let (hits, tot) = (std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0));
            mo.par_chunks(4096).for_each(|ch| {
                let w = wp as *mut f32; let (mut h, mut n) = (0u64, 0u64);
                for &i in ch {
                    let (b, xp) = mrec[i];
                    let Some(rp) = (0..4).find_map(|d| { let (m, r) = tb.mv(b, d); if m == xp { Some(r) } else { None } }) else { continue };
                    let qp = rp as f32 + vv(xp);
                    for d in 0..4 {
                        let (m, r) = tb.mv(b, d); if m == b || m == xp { continue; }
                        let tm = nr.table_of(m); let ts = tile_sum(m);
                        if !train_t.contains(&tm) || ts < lo || ts >= hi { continue; }
                        n += 1; let ex = r as f32 + vv(m) - (qp - margin);
                        if ex <= 0.0 { continue; }
                        // 08:45: a pairwise step, half down on the unplayed afterstate and half up on the played one, with the excess clipped at M
                        // (the first form moved only the unplayed ones down: a common downward shift leaves every hinge active, so the values
                        // drifted down without bound and reached NaN in 3 passes)
                        h += 1; let step = eta * ex.min(margin) / (2 * 8 * np) as f32; let (base, bp) = (nr.stage_base(m), nr.stage_base(xp));
                        for s in syms(m) { for p in 0..np { unsafe { *w.add(base + ((p << sh) | nr.index(s, p))) -= step; } } }
                        if train_t.contains(&nr.table_of(xp)) { for s in syms(xp) { for p in 0..np { unsafe { *w.add(bp + ((p << sh) | nr.index(s, p))) += step; } } } }
                    }
                }
                hits.fetch_add(h, std::sync::atomic::Ordering::Relaxed); tot.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
            });
            println!("tdtrace | margin pass {ep}: {} of {} unplayed afterstates were within {margin} of the played one (or above) and moved down", hits.into_inner(), tot.into_inner());
        }
        report(&net, &format!("epoch {ep}"));
    }
    // OUT in chunks of 64 MiB with a sync after each, so the dirty page cache stays small (std::fs::copy of 6 GB
    // filled the job's memory cap with dirty pages on 2026-11-21 19:22)
    drop(recs);
    if epochs == 0 || out == "/dev/null" { println!("tdtrace | 0 epochs: no file written | {:.0} s", t0.elapsed().as_secs_f64()); return; }
    if let Some(c) = &cw { c.write_out(path, out); println!("tdtrace | wrote {out} (tables {train_t:?}: the updated slots rewritten, the rest copied) | {:.0} s", t0.elapsed().as_secs_f64()); return; }
    use std::os::unix::fs::FileExt;
    let src = std::fs::File::open(path).expect("net");
    let f = std::fs::File::create(out).expect("out");
    let total = std::fs::metadata(path).unwrap().len() as usize; let ch = 64 << 20; let mut buf = vec![0u8; ch];
    let mut off = 0usize;
    while off < total {
        let n = ch.min(total - off); let k = off / (4 * tl);
        if train_t.contains(&k) {
            let s = &net.w[off / 4..(off + n) / 4];
            f.write_all_at(unsafe { std::slice::from_raw_parts(s.as_ptr() as *const u8, n) }, off as u64).expect("write");
        } else { src.read_exact_at(&mut buf[..n], off as u64).expect("read"); f.write_all_at(&buf[..n], off as u64).expect("write"); }
        f.sync_data().expect("sync"); off += n;
    }
    println!("tdtrace | wrote {out} (tables {train_t:?} rewritten, the rest copied) | {:.0} s", t0.elapsed().as_secs_f64());
}
