//! treestrap NET ARCH OUT --tables T,T --lo S --hi S [--eta E] [--passes K] [--depth D] [--boards N] TRACE... (networks agent
//! 2026-11-23, STRATEGY.md round 2 idea 1, after Veness, Silver, Uther, Blair, "Bootstrapping from Game Tree Search", NIPS 2009).
//! Trajectory TD trains only the played afterstate, and the search's leaves keep untrained values (blk0, cls1). Here the nodes
//! of the search tree itself are trained: from each root board B (a board to move of TRACE with lo <= tile sum < hi), every
//! legal afterstate x of B moves toward its expectimax value with D chance layers (Search::after_v), and from each x one random
//! spawn gives a depth-2 board whose legal afterstates move toward their value with D - 1 chance layers (at least 1). Only
//! afterstates whose table is in --tables are moved (eta x error / 64 on each of the 64 weights, lock-free as in tdtrace).
//! Every 20th root board is held out and reports the rms of (search value - network value) on the root afterstates before
//! and after each pass. Targets are recomputed with the current weights in every pass (the cache is cleared per chunk).
//! Run with G2048_FASTSEARCH=0 (the plain search with its per-thread cache) and the table rule of the network.
use g2048::{board::*, net::{syms, tile_sum, Net, W}, search::Search};
use rayon::prelude::*;

fn opt(a: &[String], k: &str) -> Option<String> { a.iter().position(|x| x == k).map(|i| a[i + 1].clone()) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, arch, out) = (&a[1], &a[2], &a[3]);
    let list = |s: String| -> Vec<usize> { s.split(',').map(|x| x.parse().unwrap()).collect() };
    let train_t: Vec<usize> = list(opt(&a, "--tables").expect("--tables"));
    let lo: u64 = opt(&a, "--lo").expect("--lo").parse().unwrap();
    let hi: u64 = opt(&a, "--hi").expect("--hi").parse().unwrap();
    let eta: f32 = opt(&a, "--eta").map_or(0.01, |x| x.parse().unwrap());
    let passes: usize = opt(&a, "--passes").map_or(2, |x| x.parse().unwrap());
    let depth: u32 = opt(&a, "--depth").map_or(2, |x| x.parse().unwrap());
    let nb: usize = opt(&a, "--boards").map_or(200_000, |x| x.parse().unwrap());
    let flags = ["--tables", "--lo", "--hi", "--eta", "--passes", "--depth", "--boards"];
    let mut traces = Vec::new(); let mut i = 4;
    while i < a.len() { if flags.contains(&a[i].as_str()) { i += 2; } else { traces.push(a[i].clone()); i += 1; } }
    assert!(std::env::var("G2048_FASTSEARCH").map_or(false, |v| v == "0"), "run with G2048_FASTSEARCH=0 (the fast path keeps values across weight changes)");
    let t0 = std::time::Instant::now();
    let net = Net::from_weights(W::load(path), arch);
    let t = Tables::new();
    // root boards: boards to move in the window, a spread sample of nb of them
    let mut roots: Vec<u64> = Vec::new();
    for f in &traces {
        let w: Vec<u64> = g2048::repr_trace::read_any(f);
        let mut s = 0usize;
        while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } if e == w.len() { break; }
            for k in (s..e).step_by(2) { let b = w[k]; let ts = tile_sum(b); if ts >= lo && ts < hi && max_exp(b) < 15 { roots.push(b); } }
            s = e + 1; }
    }
    let total = roots.len();
    let mut h = 0x9E3779B97F4A7C15u64;
    for i in (1..roots.len()).rev() { h ^= h << 13; h ^= h >> 7; h ^= h << 17; roots.swap(i, (h % (i as u64 + 1)) as usize); }
    roots.truncate(nb);
    let (held, train): (Vec<u64>, Vec<u64>) = roots.iter().enumerate().fold((Vec::new(), Vec::new()), |(mut hv, mut tv), (i, &b)| { if i % 20 == 0 { hv.push(b) } else { tv.push(b) } (hv, tv) });
    println!("treestrap | {path}: trained tables {train_t:?} | roots {lo} to {hi}: {} of {total} boards ({} held out) | depth {depth} | eta {eta} | {passes} passes | read in {:.0} s",
        roots.len(), held.len(), t0.elapsed().as_secs_f64());
    let np = net.pats.len(); let sh = net.sh; let wp = net.w.as_ptr() as usize;
    let upd = |x: u64, step: f32| { let w = wp as *mut f32; let base = net.stage_base(x);
        for s in syms(x) { for p in 0..np { unsafe { *w.add(base + ((p << sh) | net.index(s, p))) += step; } } } };
    let report = |tag: &str| {
        let r = held.par_chunks(256).map(|ch| { Search::clear_cache(); let se = Search::new(&net, &t); let mut acc = vec![[0f64; 3]; 16];
            for &b in ch { for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } let tb = net.table_of(x).min(15);
                let e = (se.after_v(x, depth + 1, depth) - net.v(x)) as f64; acc[tb][0] += 1.0; acc[tb][1] += e; acc[tb][2] += e * e; } }
            acc }).reduce(|| vec![[0f64; 3]; 16], |mut x, y| { for i in 0..16 { for j in 0..3 { x[i][j] += y[i][j]; } } x });
        let tot = r.iter().fold([0f64; 3], |mut s, e| { for j in 0..3 { s[j] += e[j]; } s });
        println!("treestrap | {tag}: held-out root afterstates {} | search minus net: mean {:+8.1} rms {:8.1} | {:.0} s", tot[0] as u64, tot[1] / tot[0].max(1.0), (tot[2] / tot[0].max(1.0)).sqrt(), t0.elapsed().as_secs_f64());
        for k in 0..16 { let e = r[k]; if e[0] > 0.0 { println!("treestrap |   table {k:2}: {:9} afterstates, mean {:+8.1} rms {:8.1}{}", e[0] as u64, e[1] / e[0], (e[2] / e[0]).sqrt(), if train_t.contains(&k) { "  (trained)" } else { "" }); } }
    };
    let tsrel = std::env::var("G2048_TSREL").map_or(false, |v| v == "1"); if tsrel { println!("treestrap | G2048_TSREL=1: errors centred per board"); }
    report("before");
    for ps in 1..=passes {
        let (n1, n2) = train.par_chunks(64).enumerate().map(|(ci, ch)| {
            Search::clear_cache(); let se = Search::new(&net, &t); let mut rng = Rng(0xD1B54A32D192ED03 ^ ((ps as u64) << 40) ^ (ci as u64 + 1));
            let (mut n1, mut n2) = (0u64, 0u64);
            for &b in ch {
                // G2048_TSREL=1 (networks agent 2026-11-23): the errors of the legal afterstates of one board are centred on their mean
                // before the step, so the net learns the search's order of the moves and not its level (expectimax over noisy leaves is biased up)
                let mut e1: Vec<(u64, f32)> = Vec::new();
                for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; }
                    if train_t.contains(&net.table_of(x)) { let y = se.after_v(x, depth + 1, depth); e1.push((x, y - net.v(x))); }
                    let b2 = spawn(x, &mut rng); let mut e2: Vec<(u64, f32)> = Vec::new();
                    for d2 in 0..4 { let (x2, _) = t.mv(b2, d2); if x2 == b2 || !train_t.contains(&net.table_of(x2)) { continue; }
                        let dd = depth.saturating_sub(1).max(1); let y = se.after_v(x2, dd + 1, dd); e2.push((x2, y - net.v(x2))); }
                    let m2 = if tsrel && !e2.is_empty() { e2.iter().map(|z| z.1).sum::<f32>() / e2.len() as f32 } else { 0.0 };
                    for &(x2, e) in &e2 { upd(x2, eta * (e - m2) / (8 * np) as f32); n2 += 1; }
                }
                let m1 = if tsrel && !e1.is_empty() { e1.iter().map(|z| z.1).sum::<f32>() / e1.len() as f32 } else { 0.0 };
                for &(x, e) in &e1 { upd(x, eta * (e - m1) / (8 * np) as f32); n1 += 1; }
            }
            (n1, n2) }).reduce(|| (0, 0), |p, q| (p.0 + q.0, p.1 + q.1));
        println!("treestrap | pass {ps}: {n1} root afterstates and {n2} depth-2 afterstates moved");
        report(&format!("pass {ps}"));
    }
    // OUT: the whole weight array (only the trained tables changed), in 64 MiB chunks
    let w: &[f32] = unsafe { std::slice::from_raw_parts(wp as *const f32, std::fs::metadata(path).unwrap().len() as usize / 4) };
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).expect("out"));
    use std::io::Write;
    for ch in w.chunks(16 << 20) { let bytes = unsafe { std::slice::from_raw_parts(ch.as_ptr() as *const u8, 4 * ch.len()) }; f.write_all(bytes).unwrap(); }
    f.flush().unwrap();
    println!("treestrap | wrote {out} | {:.0} s", t0.elapsed().as_secs_f64());
}
