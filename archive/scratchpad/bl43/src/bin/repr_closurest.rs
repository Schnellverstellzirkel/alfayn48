//! repr_closurest LISTPOOL ROOTS G TARGET HCAP SMIN MINC K (data agent 2026-11-24, round 4: weighted reach of a stage
//! that has no solved table yet, for Lean's reach cut of the st14 image stage)
//! The list is built as blku builds it: the arrangements (tiles of 2^G and up, canonical) seen at least MINC times on the
//! boards of LISTPOOL with tile sum SMIN and more; the table frame is Uni::new(G, TARGET, HCAP, list) and is never solved.
//! From ROOTS (u64 boards to move, each weight 1/N, injected at its own tile sum) every board plays the network's greedy
//! move (CLOS_NET weights, f94 layout env) and every spawn is followed (2: 0.9/empties, 4: 0.1/empties), merged on the
//! canonical board. Below SMIN boards are pre-stage (played, not counted). From SMIN a board is in the stage when the frame
//! locates it; it is out otherwise. Won: a tile of 2^TARGET. Beam: a layer with more than K boards keeps its K heaviest;
//! the dropped mass is printed (it is the part of the reach this run cannot place).
//! No gap (Lean's shift test, G 6: levels 1..G-1 all present among the tiles below 2^G). Prints the in-stage mass and the
//! no-gap mass, and the boards needed for 90 / 99 / 99.9 / 99.99% of each, from 1/16 log2 bins.
//! CLOS_DUMP = file: write every no-gap in-stage board with its weight (u64, f64).
//! Out-of-list exits are kept by arrangement: the entry band and all bands, with each arrangement's pool count (how wide a
//! list must be to hold it). CLOS_CHAIN = dir:x: every in-stage board is carried down Lean's gap shift (levels 0..G-2,
//! threshold G-L; the last level keeps its gap boards) under two rules, r0 = the base chain, r1 = a gap j >= G-1 stays
//! unshifted (Lean's k = 7); boards with weight 2^-x and up go to dir/r{R}_L{L}_p{P}.bin as (u64 key, f32 weight),
//! 16 hash parts, for repr_chaincut. The mass of lighter boards is printed per rule and level.
use g2048::{blkl::ge_mask, blku::doubled_t, blkt::fsym, blku::*, board::Tables};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
fn gap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } } (1..g).find(|&j| p >> j & 1 == 0) }
fn shift(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
fn chainkey(b0: u64, g0: u64, r1: bool) -> (usize, u64) { let mut b = b0; let nl = (g0 - 1) as usize;
    for l in 0..nl { let g = g0 - l as u64; match gap(b, g) { None => return (l, canon(b)), Some(j) => { if l == nl - 1 || (r1 && j + 1 >= g) { return (l, canon(b)); } b = shift(b, j); } } } unreachable!() }
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn cuts(name: &str, hist: &[(u64, f64)]) {
    let mass: f64 = hist.iter().map(|x| x.1).sum(); let n: u64 = hist.iter().map(|x| x.0).sum(); let mut acc = (0u64, 0f64);
    let mut cs = vec![0.9, 0.99, 0.999, 0.9999].into_iter().peekable();
    print!("{name}: {n} boards, mass {mass:.5} visits per root;");
    for (i, &(c, w)) in hist.iter().enumerate() { acc.0 += c; acc.1 += w; while let Some(&f) = cs.peek() { if acc.1 >= f * mass { print!(" {:.2}%: {} (p >= 2^-{:.2})", 100.0 * f, acc.0, (i + 1) as f64 / 16.0); cs.next(); } else { break; } } }
    println!();
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let rd = |f: &str| -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect() };
    let g: usize = a[3].parse().unwrap(); let target: u64 = a[4].parse().unwrap(); let hcap: usize = a[5].parse().unwrap();
    let smin: u64 = a[6].parse().unwrap(); let minc: usize = a[7].parse().unwrap(); let kbeam: usize = a[8].parse().unwrap();
    let mut cnt: std::collections::HashMap<u64, usize> = std::collections::HashMap::new(); let mut nb = 0usize;
    for b in rd(&a[1]) { if tile_sum(b) < smin || (0..16).any(|i| (b >> (4 * i)) & 15 == target) { continue; } nb += 1; *cnt.entry(canon_arr(b & ge_mask(b, g))).or_insert(0) += 1; }
    let mut list: Vec<(usize, u64)> = cnt.iter().filter(|x| *x.1 >= minc).map(|(&c, &n)| (n, c)).collect(); list.sort_by(|p, q| q.cmp(p));
    let mut arrs: Vec<u64> = list.iter().map(|x| x.1).collect();
    // CLOS_ADDARR = file of u64 arrangements (the closure's own exits of earlier rounds): added to the list
    if let Ok(f) = std::env::var("CLOS_ADDARR") { let have: std::collections::HashSet<u64> = arrs.iter().copied().collect(); let mut n = 0;
        for x in rd(&f) { let c = canon_arr(x); if !have.contains(&c) && !arrs.contains(&c) { arrs.push(c); n += 1; } } println!("added {n} arrangements from {f}"); }
    let mut fr = Uni::new(g, target, hcap, &arrs); if let Ok(v) = std::env::var("CLOS_SCAP") { fr.scap = v.parse().unwrap(); } // blku --scap
    println!("{} arrangements seen on {nb} boards of tile sum {smin} and more, {} listed (seen at least {minc} times), {} families", cnt.len(), arrs.len(), fr.fams.len());
    { let nf = fr.fams.len(); let st = |s0: u64| -> u64 { (s0..=fr.scap).step_by(2).map(|s| (0..nf).filter_map(|f| fr.layer(f, s).map(|h| (fr.fams[f].x.len(h) * fr.fams[f].nl) as u64)).sum::<u64>()).sum() };
      println!("frame: {:.3e} states from tile sum {smin}, {:.3e} from 14336 (to the cap {})", st(smin) as f64, st(14336) as f64, fr.scap); }
    let roots = rd(&a[2]); let w0 = 1.0 / roots.len() as f64;
    { let (mut rin, mut rout, mut rent) = (0usize, 0usize, 0usize);
      for &r in &roots { let c = canon(r); let s = tile_sum(c); if s < smin || (0..16).any(|i| (c >> (4 * i)) & 15 == target) { continue; } rin += 1;
          if fr.locate(c).is_none() { rout += 1; if s < smin + 256 { rent += 1; } } }
      println!("roots: {} of {} start at tile sum {smin} or more; {rout} of these are out of the list at once ({rent} of them in the entry band), {:.4} of the root mass", rin, roots.len(), rout as f64 * w0); }
    let mut oa: HashMap<u64, [f64; 2]> = HashMap::new(); // out of the list by arrangement: entry band, all bands
    let chain = std::env::var("CLOS_CHAIN").ok().map(|v| { let (d, x) = v.split_once(':').unwrap(); (d.to_string(), x.parse::<f64>().unwrap()) });
    let nlv = g - 1; let mut cw: Vec<Vec<std::io::BufWriter<std::fs::File>>> = Vec::new(); let mut clight = vec![vec![0f64; nlv]; 2]; let mut cheavy = vec![vec![0f64; nlv]; 2]; let mut cn = 0u64;
    if let Some((d, _)) = &chain { std::fs::create_dir_all(d).unwrap();
        for r in 0..2 { for l in 0..nlv { cw.push(Vec::new()); let ix = cw.len() - 1; for p in 0..16 { cw[ix].push(std::io::BufWriter::with_capacity(1 << 16, std::fs::File::create(format!("{d}/r{r}_L{l}_p{p}.bin")).unwrap())); } } } }
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", roots.iter().map(|&b| tile_sum(b)).min().unwrap()).0;
    let mut lay: BTreeMap<u64, Vec<(u64, f64)>> = BTreeMap::new(); for &b in &roots { let c = canon(b); lay.entry(tile_sum(c)).or_default().push((c, w0)); }
    let mut dumpf = std::env::var("CLOS_DUMP").ok().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let lowmask = (1u64 << g) - 2; // levels 1..g-1
    let nogap = |b: u64| { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && (e as usize) < g { p |= 1 << e; } } p == lowmask };
    let (mut hin, mut hng) = (vec![(0u64, 0f64); 16 * 200], vec![(0u64, 0f64); 16 * 200]);
    let dup: u64 = std::env::var("CLOS_DUPW").ok().map_or(0, |v| v.parse().unwrap()); // two tiles of 2^dup on the afterstate count as won (blku --dup)
    let band: u64 = 256; let mut bt: BTreeMap<u64, [f64; 8]> = BTreeMap::new(); // per band: mass, dropped, dropped no-gap in stage, dropped gap in stage, out arrangement, out sum or hcap, won, in stage
    let mut tm = [0f64; 7]; let (mut dropped, mut dropmax, mut fullk, mut tot, mut peak) = (0f64, 0f64, 0usize, 0u64, 0usize); let t0 = std::time::Instant::now();
    let bin = |w: f64| ((-w.log2()) * 16.0).floor().max(0.0).min((16 * 200 - 1) as f64) as usize;
    while let Some((&s, _)) = lay.iter().next() {
        let mut v = lay.remove(&s).unwrap(); v.par_sort_unstable_by_key(|x| x.0); let mut m: Vec<(u64, f64)> = Vec::with_capacity(v.len());
        for (b, w) in v { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; continue; } } m.push((b, w)); } let mut v = m;
        let row = bt.entry(s / band).or_insert([0f64; 8]); row[0] += v.iter().map(|x| x.1).sum::<f64>();
        if v.len() > kbeam { v.select_nth_unstable_by(kbeam, |x, y| y.1.partial_cmp(&x.1).unwrap()); let d: f64 = v[kbeam..].iter().map(|x| x.1).sum(); dropped += d; row[1] += d;
            if s >= smin { let (a, b) = v[kbeam..].par_iter().map(|&(x, w)| if fr.locate(x).is_some() { if nogap(x) { (w, 0.0) } else { (0.0, w) } } else { (0.0, 0.0) }).reduce(|| (0.0, 0.0), |p, q| (p.0 + q.0, p.1 + q.1)); row[2] += a; row[3] += b; }
            dropmax = dropmax.max(v[kbeam..].iter().map(|x| x.1).fold(0f64, f64::max)); v.truncate(kbeam); fullk += 1; }
        tot += v.len() as u64; peak = peak.max(v.len() + lay.values().map(|x| x.len()).sum::<usize>());
        // 0 = pre-stage played, 1 = in stage played, 2 = out of the list, 3 = won (tile on the board, or made before the stage), 4 = no legal move, 5 = in stage and its move wins; second: in stage and no gap
        let res: Vec<(u8, bool, u64)> = v.par_iter().map(|&(b, _)| {
            if (0..16).any(|i| (b >> (4 * i)) & 15 == target) { return (3, false, 0); }
            let ins = s >= smin; if ins && fr.locate(b).is_none() { return (if fr.find(b, fr.reg_of(s)).is_none() { 2 } else { 6 }, false, 0); }
            let legal: Vec<usize> = (0..4).filter(|&d| t.mv(b, d).0 != b).collect(); if legal.is_empty() { return (4, ins && nogap(b), 0); }
            let d = *legal.iter().max_by(|&&x, &&y| { let (ax, rx) = t.mv(b, x); let (ay, ry) = t.mv(b, y); (rx as f32 + net.v(ax)).partial_cmp(&(ry as f32 + net.v(ay))).unwrap().then(y.cmp(&x)) }).unwrap();
            let af = t.mv(b, d).0; let ng = ins && nogap(b);
            // the solver counts a move that makes the target tile as won: the board is counted in the stage, its move wins
            if (0..16).any(|i| (af >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(af, dup, target)) { return (if ins { 5 } else { 3 }, ng, 0); }
            (if ins { 1 } else { 0 }, ng, af) }).collect();
        let (mut k2, mut k4): (Vec<(u64, f64)>, Vec<(u64, f64)>) = (lay.remove(&(s + 2)).unwrap_or_default(), lay.remove(&(s + 4)).unwrap_or_default());
        let row = bt.get_mut(&(s / band)).unwrap();
        for (i, &(k, ng, af)) in res.iter().enumerate() { let w = v[i].1; tm[k as usize] += w; match k { 2 => row[4] += w, 6 => row[5] += w, 3 | 5 => row[6] += w, _ => {} } if k == 1 || k == 5 || (k == 4 && s >= smin) { row[7] += w; }
            if k == 2 { let b = v[i].0; let e = oa.entry(canon_arr(b & ge_mask(b, g))).or_insert([0.0; 2]); e[1] += w; if s / band == smin / band { e[0] += w; } }
            if let Some((_, x)) = &chain { if k == 1 || k == 5 || (k == 4 && s >= smin) { let heavy = w >= (-*x).exp2(); if heavy { cn += 1; }
                for r in 0..2 { let (l, key) = chainkey(v[i].0, g as u64, r == 1); if heavy { cheavy[r][l] += w; let p = (key.wrapping_mul(0x9E3779B97F4A7C15) >> 60) as usize; let wr = &mut cw[r * nlv + l][p]; wr.write_all(&key.to_le_bytes()).unwrap(); wr.write_all(&(w as f32).to_le_bytes()).unwrap(); } else { clight[r][l] += w; } } } }
            if k == 1 || k == 5 || (k == 4 && s >= smin) { let lb = bin(w); hin[lb].0 += 1; hin[lb].1 += w; if ng { hng[lb].0 += 1; hng[lb].1 += w;
                if let Some(wr) = dumpf.as_mut() { use std::io::Write; wr.write_all(&v[i].0.to_le_bytes()).unwrap(); wr.write_all(&w.to_le_bytes()).unwrap(); } } }
            if k <= 1 { let ne = (0..16).filter(|&c| (af >> (4 * c)) & 15 == 0).count() as f64;
                for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } for (tile, pp) in [(1u64, 0.9), (2u64, 0.1)] { if tile == 1 { k2.push((canon(af | tile << (4 * c)), w * pp / ne)); } else { k4.push((canon(af | tile << (4 * c)), w * pp / ne)); } } } } }
        // merge the next layers when they grow, so memory stays near the beam
        let merge = |x: &mut Vec<(u64, f64)>| { x.par_sort_unstable_by_key(|y| y.0); let mut m: Vec<(u64, f64)> = Vec::with_capacity(x.len() / 2); for &(b, w) in x.iter() { if let Some(l) = m.last_mut() { if l.0 == b { l.1 += w; continue; } } m.push((b, w)); } *x = m; };
        if k4.len() > 4 * kbeam.max(1 << 20) { merge(&mut k4); }
        if !k2.is_empty() { lay.insert(s + 2, k2); } if !k4.is_empty() { lay.insert(s + 4, k4); }
        if s % 1024 == 0 { eprintln!("s {s}: {} boards, {tot} so far, dropped {dropped:.3e}, {:.0} s", v.len(), t0.elapsed().as_secs_f64()); }
    }
    println!("{tot} boards held, peak {peak}, {:.0} s; beam K {kbeam} filled on {fullk} layers, dropped mass {dropped:.4e} per root (heaviest dropped board {dropmax:.3e})", t0.elapsed().as_secs_f64());
    println!("mass per root: pre-stage played {:.4}, in stage {:.4}, out of the list {:.5} (arrangement not listed {:.5}, sum or hcap past the frame {:.5}), won by the move {:.5} (in stage; {:.5} before it), no legal move {:.5}", tm[0], tm[1] + tm[5], tm[2] + tm[6], tm[2], tm[6], tm[5], tm[3], tm[4]);
    println!("per tile-sum band of {band} (visits per root): mass | dropped (share) | dropped no-gap in stage | dropped gap in stage | out: arrangement | out: sum or hcap | won | in stage");
    for (k, r) in &bt { println!("{:>6} | {:.4} | {:.4} ({:5.1}%) | {:.4} | {:.4} | {:.5} | {:.5} | {:.5} | {:.4}", k * band, r[0], r[1], 100.0 * r[1] / r[0].max(1e-300), r[2], r[3], r[4], r[5], r[6], r[7]); }
    cuts("in stage", &hin); cuts("in stage, no gap", &hng);
    for (ix, name) in [(0usize, format!("entry band {}", smin / band * band)), (1, "all bands".to_string())] {
        let mut l: Vec<(f64, u64)> = oa.iter().filter(|x| x.1[ix] > 0.0).map(|(&k, x)| (x[ix], k)).collect(); l.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
        let tot: f64 = l.iter().map(|x| x.0).sum(); let mut acc = 0f64; let mut ns = Vec::new(); let mut fs = vec![0.5, 0.9, 0.99].into_iter().peekable();
        for (i, x) in l.iter().enumerate() { acc += x.0; while let Some(&f) = fs.peek() { if acc >= f * tot { ns.push(i + 1); fs.next(); } else { break; } } }
        let pc = |k: u64| *cnt.get(&k).unwrap_or(&0); let share = |m: usize| l.iter().filter(|x| pc(x.1) >= m).map(|x| x.0).sum::<f64>().max(0.0) / tot.max(1e-300);
        println!("out of the list by arrangement, {name}: {tot:.5} per root on {} arrangements; 50/90/99% of it on {:?}; share whose pool count is >= 100: {:.3}, >= 30: {:.3}, >= 10: {:.3}, >= 1: {:.3}, never in the pool: {:.3}",
            l.len(), ns, share(100), share(30), share(10), share(1), 1.0 - share(1));
        for x in l.iter().take(12) { println!("    {:.5} ({:4.1}%) pool count {:6} arrangement {:016x}", x.0, 100.0 * x.0 / tot, pc(x.1), x.1); } }
    // CLOS_OUTDUMP = file: every out-of-list arrangement with its exit mass over all bands, (u64, f64), heaviest first
    if let Ok(f) = std::env::var("CLOS_OUTDUMP") { let mut l: Vec<(f64, u64)> = oa.iter().map(|(&k, x)| (x[1], k)).filter(|x| x.0 > 0.0).collect(); l.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
        let mut o = Vec::with_capacity(16 * l.len()); for (m, k) in &l { o.extend_from_slice(&k.to_le_bytes()); o.extend_from_slice(&m.to_le_bytes()); } std::fs::write(&f, o).unwrap(); }
    if let Some((d, x)) = &chain { for v in cw.iter_mut() { for wr in v.iter_mut() { wr.flush().unwrap(); } }
        println!("chain dump in {d}: {cn} in-stage boards of weight 2^-{x} and up");
        for r in 0..2 { println!("  rule r{r}: mass written by level {:?}, lighter (not written) {:?}", cheavy[r].iter().map(|m| format!("{m:.4}")).collect::<Vec<_>>(), clight[r].iter().map(|m| format!("{m:.2e}")).collect::<Vec<_>>()); } }
}
