//! repr_freeclos POOL N (data agent 2026-11-25): reach of the record's free12_2048 stage from given roots, for a reach-restricted solve.
//! free12_2048: the 4 largest tiles are walls (here they must be 16384 8192 4096 2048: other roots are skipped). Walls slide but never
//! merge; the stage is won when a small tile becomes a 2048 anywhere; no legal move is a loss. Every legal move is allowed.
//! FREE_RULE = all (default): every legal move, the visit weight split evenly; net: the f94 network's greedy move only (CLOS_NET and
//! the f94 layout env); neteps:D: every move within D (network units) of the greedy one, split evenly.
//! States are merged on the masked board (walls -> 15) up to the 8 turns, as the record's full canonical mode stores them; the board kept
//! for a merged state is the first one seen (wall values only matter to the network).
//! Weights per root 1/N: visit (split over the moves played) and need (each played move's children get the parent's full visit weight).
//! Prints the decision states for 90 ... 99.999% of the visit mass and the need states (decisions plus the children a solve reads) for the
//! same shares of the need mass, the largest three-layer window of decision states (the RAM of a layer-by-layer solve) and the outcome mass.
//! CLOS_FLOOR = x: states under visit 2^-x are not expanded. CLOS_SAMPLE / CLOS_OFFSET as in repr_closurep.
//! CLOS_DUMP=file: writes the key (u64) of every expanded decision state, in layer order (unsorted across layers).
use g2048::{blkt::fsym, board::Tables};
use rayon::prelude::*;
use std::collections::BTreeMap;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn mask(b: u64) -> u64 { let mut m = b; for i in 0..16 { if (b >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m }
fn key(b: u64) -> u64 { let m = mask(b); (0..8).map(|s| fsym(m, s)).min().unwrap() }
fn lbin(w: f64, n: usize) -> usize { ((-w.log2()) * 16.0).floor().max(0.0).min((n - 1) as f64) as usize }
fn cuts(name: &str, hist: &[(u64, f64)]) {
    let mass: f64 = hist.iter().map(|x| x.1).sum(); let mut acc = (0u64, 0f64); let mut c = vec![0.9, 0.99, 0.999, 0.9999, 0.99999].into_iter().peekable();
    print!("{name}: mass {mass:.4} per root;");
    for (i, &(n, w)) in hist.iter().enumerate() { acc.0 += n; acc.1 += w; while let Some(&f) = c.peek() { if acc.1 >= f * mass { print!(" {:.3}%: {} (p >= 2^-{:.2})", 100.0 * f, acc.0, (i + 1) as f64 / 16.0); c.next(); } else { break; } } }
    println!(" | all {}", acc.0);
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let pool: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect();
    let rule = std::env::var("FREE_RULE").unwrap_or("all".into());
    let net = std::env::var("CLOS_NET").ok().map(|p| g2048::net::Net::load_from_sum(&p, "8x6", 30720).0); // 30720: the free12 boards start there (31744 read zeros under it, fixed 2026-11-25)
    let neps: Option<f32> = rule.strip_prefix("neteps:").map(|x| x.parse().unwrap()); if rule != "all" { assert!(net.is_some(), "FREE_RULE {rule} needs CLOS_NET"); }
    let floor: f64 = std::env::var("CLOS_FLOOR").ok().map_or(0.0, |v| 2f64.powf(-v.parse::<f64>().unwrap()));
    let pool: Vec<u64> = { let k: usize = std::env::var("CLOS_SAMPLE").ok().map_or(1, |v| v.parse().unwrap()); let off: usize = std::env::var("CLOS_OFFSET").ok().map_or(0, |v| v.parse().unwrap()); pool.into_iter().skip(off).step_by(k).collect() };
    let walls = |b: u64| { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 };
    let n0: usize = a[2].parse().unwrap(); let roots: Vec<u64> = pool.iter().copied().filter(|&b| walls(b)).take(n0).collect();
    println!("{} roots of {} have the walls 16384 8192 4096 2048 (rule {rule}); small sum of the roots: mean {:.1}", roots.len(), pool.len().min(n0), roots.iter().map(|&b| (tsum(b) - 30720) as f64).sum::<f64>() / roots.len() as f64);
    let mut dump = std::env::var("CLOS_DUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let t0 = std::time::Instant::now(); let n = roots.len(); let w0 = 1.0 / n as f64;
    // layer entries: (key, real board, visit, need)
    let mut lay: BTreeMap<u64, Vec<(u64, u64, f64, f64)>> = BTreeMap::new(); for &b in &roots { lay.entry(tsum(b)).or_default().push((key(b), b, w0, w0)); }
    let mut hv = vec![(0u64, 0f64); 16 * 200]; let mut hn = vec![(0u64, 0f64); 16 * 200]; let (mut won, mut dead, mut fl) = (0f64, 0f64, (0u64, 0f64)); let mut nd = 0u64; let mut perlayer: Vec<(u64, u64)> = Vec::new(); let mut peak = 0usize;
    let merge = |mut v: Vec<(u64, u64, f64, f64)>| { v.par_sort_unstable_by_key(|x| x.0); let mut m: Vec<(u64, u64, f64, f64)> = Vec::with_capacity(v.len()); for x in v { if let Some(l) = m.last_mut() { if l.0 == x.0 { l.2 += x.2; l.3 += x.3; continue; } } m.push(x); } m };
    while let Some((&s, _)) = lay.iter().next() {
        let m = merge(lay.remove(&s).unwrap());
        for x in &m { if x.3 >= floor { let l = lbin(x.3, hn.len()); hn[l].0 += 1; hn[l].1 += x.3; } }
        let (v, low): (Vec<_>, Vec<_>) = m.into_iter().partition(|x| x.2 >= floor); fl.0 += low.len() as u64; fl.1 += low.iter().map(|x| x.2).sum::<f64>();
        peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
        // per state: the afterstates of the moves played (0 = none: dead)
        let res: Vec<([u64; 4], usize)> = v.par_iter().map(|&(_, b, _, _)| { let mut af = [0u64; 4]; let legal: Vec<(u64, f32)> = (0..4).filter_map(|d| { let (x, r) = t.mv(b, d); if x == b { None } else { Some((x, r as f32)) } }).collect();
            if legal.is_empty() { return (af, 0); }
            match (&net, neps) { (Some(nt), e) if rule != "all" => { let vals: Vec<f32> = legal.iter().map(|&(x, r)| r + nt.v(x)).collect(); let best = vals.iter().cloned().fold(f32::MIN, f32::max);
                    let mut k = 0; for (i, &(x, _)) in legal.iter().enumerate() { let ok = match e { Some(d) => vals[i] >= best - d, None => vals[i] == best && k == 0 }; if ok { af[k] = x; k += 1; } } (af, k) }
                _ => { for (i, &(x, _)) in legal.iter().enumerate() { af[i] = x; } (af, legal.len()) } } }).collect();
        let mut kids: Vec<(u64, u64, u64, f64, f64)> = Vec::new(); let mut ndec = 0u64;
        for (i, (afs, na)) in res.iter().enumerate() { let (_, _, w, _) = v[i]; if *na == 0 { dead += w; continue; } ndec += 1; nd += 1; if let Some(o) = dump.as_mut() { use std::io::Write; o.write_all(&v[i].0.to_le_bytes()).unwrap(); } let l = lbin(w, hv.len()); hv[l].0 += 1; hv[l].1 += w;
            for &af in &afs[..*na] { let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                // a move that makes a small 2048 (a second 2048) wins the stage
                if (0..16).filter(|&c| (af >> (4 * c)) & 15 == 11).count() >= 2 { won += w / *na as f64; continue; }
                for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { let q = w * pp / ne; let ch = af | tile << (4 * c); kids.push((s + 2 * tile, key(ch), ch, q / *na as f64, q)); } } } }
        perlayer.push((s, ndec));
        for (s2, k, b, w, q) in kids { lay.entry(s2).or_default().push((k, b, w, q)); }
        for x in lay.values_mut() { if x.len() > 1 << 22 { *x = merge(std::mem::take(x)); } }
        if t0.elapsed().as_secs() % 600 == 0 && ndec > 0 { }
    }
    cuts("decision states (visit weight)", &hv); cuts("need states (need weight: decisions and the children a solve reads)", &hn);
    let win3 = perlayer.windows(3).map(|w| w[0].1 + w[1].1 + w[2].1).max().unwrap_or(0); let big = perlayer.iter().max_by_key(|x| x.1).copied().unwrap_or((0, 0));
    println!("largest layer of decision states: {} at tile sum {}; largest three-layer window {}; {} layers", big.1, big.0, win3, perlayer.len());
    if floor > 0.0 { println!("floor 2^-{:.2}: {} states not expanded, visit mass {:.6} per root", -floor.log2(), fl.0, fl.1); }
    println!("outcome per root: won {won:.5}, dead {dead:.5}; {nd} decision states expanded, peak {peak} held, {:.0} s", t0.elapsed().as_secs_f64());
}
