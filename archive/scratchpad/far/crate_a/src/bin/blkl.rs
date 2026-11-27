//! blkl G K ARRPOOL[,ARRPOOL...] [--min N] [--arrin FILE] [--expand D] [--arrout FILE] [--outv V] [--far F]
//!      [--hcap H] [--u16] [--probe POOL [VALUES_OUT]] [--maskout DIR [--eps E] [--dense]]
//! Exact solve of the blocks game with labelled chain tiles on a listed set of arrangements (src/blkl.rs).
//! ARRPOOL: real boards (u64). Every board whose tiles of 2^G and more are K pairwise distinct tiles gives one
//! arrangement; the arrangements seen at least N times (default 1) are listed, up to the 8 turns.
//! --outv V: value of a move that leaves the list (default 0, a strict lower bound). --far F: value of making the
//! second tile 2^G away from the first one (default 0).
//! --expand D: D times, add every arrangement that one move can reach from a listed one (any small tiles).
//! --ring M T: add the arrangements one move away from the M most seen arrangements in which at most T chain tiles
//! change cell (a selective ring; --expand takes every neighbour of every listed arrangement).
//! --cls a|b: only the arrangements of class a (the smallest chain tile is 2^G) or of class b. The two classes never
//! mix, so they can be solved one after the other with half the memory each.
//! --valout FILE --vkeep H: write the values of the layers of half-sum up to H (the entry values of this table).
//! --next FILE [--miss V]: for class b, the value of a win is the entry value of the next table (written by
//! --valout) on the board after the win; V (default 0) when that board is not in the next table.
//! --home line: the survivors are at home when the largest sits in a corner and the next ones (up to four) follow it
//! along one edge in decreasing order. This is the rule to use.
//! --home M: the M most seen arrangements of every kind (same number of chain tiles consumed by the cascade) are
//! the home arrangements. A win counts only when the survivors of the cascade stand as in a home arrangement and the
//! winning move leaves them in place. Without it a win counts in every arrangement.
//! --ready: when survivors exist, a cascade of pure merges must also exist after the win and end next to them.
//! --arrout FILE: write the final list of arrangements (u64 boards with the chain tiles only).
//! --arrin FILE: arrangements listed whatever their count (u64 boards with the chain tiles only).
//! --hcap H: the layers of half-sum above H are worth 0 (a cap on the tile sum of the small tiles, still a lower bound).
//! --u16: values in 16 bits (half the memory). --dense: mask files of four bits per state. --rawsparse: sparse files
//! without compression. Default: sparse files compressed with zstd in chunks of 16 KiB.
//! --probe: exact value and move values of real boards (as blk --probe; the last column is the turn of the board).
use g2048::{blkl::*, blkt::fsym};
use rayon::prelude::*;
fn show(a: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (a >> (4 * (4 * r + c))) & 15; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (g, k): (usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let opt = |n: &str| a.iter().position(|s| s == n).map(|i| a[i + 1].clone());
    let read = |f: &str| -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect() };
    let minc: usize = opt("--min").map_or(1, |v| v.parse().unwrap());
    let fits = |b: u64| -> Option<u64> { let (rb, _) = Lab::relabel(g, k, b)?; Some(Lab::canon_arr(rb & ge_mask(rb, g))) };
    let mut cnt: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    for f in a[3].split(',') { for b in read(f) { if let Some(c) = fits(b) { *cnt.entry(c).or_insert(0) += 1; } } }
    // --cls a | b | mN: only the arrangements with a tile 2^G (a), without (b), or with exactly N chain tiles consumed (mN)
    let cls = opt("--cls"); let mcnt = |c: u64| { let mut q = 0; while (0..16).any(|i| (c >> (4 * i)) & 15 == (g + q) as u64) { q += 1; } q };
    let keep = |c: u64| match cls.as_deref() { None => true, Some("a") => mcnt(c) >= 1, Some("b") => mcnt(c) == 0, Some(x) => mcnt(c) == x[1..].parse::<usize>().unwrap() };
    let mut list: Vec<(usize, u64)> = cnt.iter().filter(|x| *x.1 >= minc && keep(*x.0)).map(|(&c, &n)| (n, c)).collect(); list.sort_by(|p, q| q.cmp(p));
    let total: usize = cnt.values().sum(); let kept: usize = list.iter().map(|x| x.0).sum();
    println!("{} arrangements seen on {} boards, {} listed (seen at least {} times), they hold {:.3}% of the boards", cnt.len(), total, list.len(), minc, 100.0 * kept as f64 / total as f64);
    for (n, c) in list.iter().take(12) { println!("   {:8} boards  {}", n, show(*c)); }
    let mut arrs: Vec<u64> = list.iter().map(|x| x.1).collect();
    if let Some(f) = opt("--arrin") { let extra: Vec<u64> = read(&f).iter().filter_map(|&b| fits(b)).collect(); let before = arrs.len(); arrs.extend(extra); arrs.sort(); arrs.dedup(); println!("--arrin: {} arrangements -> {}", before, arrs.len()); }
    for step in 0..opt("--expand").map_or(0, |v| v.parse::<usize>().unwrap()) {
        let t = Lab::new(g, k, &arrs, 0.0, 0.0); let n = t.x.n; let codes = 3usize.pow(n as u32);
        let found: Vec<u64> = (0..t.nl).into_par_iter().flat_map_iter(|l| { let mut set = std::collections::HashSet::new();
            for code in 0..codes { let (mut c, mut q) = (0u64, code); for j in 0..n { c |= ((q % 3) as u64) << (4 * j); q /= 3; }
                let b = unsafe { std::arch::x86_64::_pdep_u64(c, t.x.fm[l]) } | t.arr[l];
                for d in 0..4 { let (b2, win) = unsafe { t.x.mv(b, d) }; if b2 != b && !win { set.insert(Lab::canon_arr(b2 & ge_mask(b2, g))); } } }
            set.into_iter() }).collect();
        let before = arrs.len(); arrs.extend(found); arrs = arrs.iter().map(|&a| Lab::canon_arr(a)).collect(); arrs.sort(); arrs.dedup();
        println!("expand step {}: {} arrangements -> {}", step + 1, before, arrs.len()); }
    if let Some(i) = a.iter().position(|s| s == "--ring") { let (m, tmax): (usize, u32) = (a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap());
        let top: Vec<u64> = list.iter().take(m).map(|x| x.1).collect(); let t = Lab::new(g, k, &top, 0.0, 0.0); let n = t.x.n; let codes = 3usize.pow(n as u32);
        let found: Vec<u64> = (0..t.nl).into_par_iter().flat_map_iter(|l| { let mut set = std::collections::HashSet::new(); let a0 = t.arr[l];
            for code in 0..codes { let (mut c, mut q) = (0u64, code); for j in 0..n { c |= ((q % 3) as u64) << (4 * j); q /= 3; }
                let b = unsafe { std::arch::x86_64::_pdep_u64(c, t.x.fm[l]) } | a0;
                for d in 0..4 { let (b2, win) = unsafe { t.x.mv(b, d) }; if b2 == b || win { continue; }
                    let a2 = b2 & ge_mask(b2, g); let moved = (0..16).filter(|&i| (a0 >> (4 * i)) & 15 != 0 && (a2 >> (4 * i)) & 15 != (a0 >> (4 * i)) & 15).count() as u32;
                    if moved >= 1 && moved <= tmax { set.insert(Lab::canon_arr(a2)); } } }
            set.into_iter() }).collect();
        let before = arrs.len(); arrs.extend(found); arrs.sort(); arrs.dedup(); println!("--ring {m} {tmax}: {} arrangements -> {}", before, arrs.len()); }
    if let Some(f) = opt("--arrout") { std::fs::write(f, arrs.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
    let t0 = std::time::Instant::now();
    let mut t = Lab::new(g, k, &arrs, opt("--outv").map_or(0.0, |v| v.parse().unwrap()), opt("--far").map_or(0.0, |v| v.parse().unwrap()));
    if let Some(f) = opt("--next") { let nx = Next::load(&f, opt("--miss").map_or(0.0, |v| v.parse().unwrap())); assert!(nx.t.g == g && nx.t.k == k + 1, "--next: the next table must have the same G and one more chain tile");
        println!("--next: {} arrangements, entry values up to half-sum {}", nx.t.nl, nx.h0); t.next = Some(nx); }
    if a.iter().any(|s| s == "--ready") { t.ready = true; }
    if opt("--home").as_deref() == Some("line") { t.set_home_line(); println!("--home line: a win counts in {} of the {} arrangements", t.home.iter().filter(|&&x| x).count(), t.nl); }
    else if let Some(m) = opt("--home") { let m: usize = m.parse().unwrap();
        // the M most seen arrangements of every m (number of chain tiles the cascade consumes) are the home arrangements
        let mcount = |a: u64| { let mut q = 0; while (0..16).any(|i| (a >> (4 * i)) & 15 == (g + q) as u64) { q += 1; } q };
        let mut taken = vec![0usize; 17]; let mut homes: Vec<u64> = Vec::new();
        for (_, c) in &list { let q = mcount(*c); if taken[q] < m { taken[q] += 1; homes.push(*c); } }
        t.set_home(&homes);
        println!("--home {m}: {} home arrangements, a win counts in {} of the {} arrangements", homes.len(), t.home.iter().filter(|&&x| x).count(), t.nl); }
    let vkeep: usize = opt("--vkeep").map_or(0, |v| v.parse().unwrap());
    let nl = t.nl; let hcap: usize = opt("--hcap").map_or(t.x.hmax, |v| v.parse::<usize>().unwrap().min(t.x.hmax));
    let states: u64 = (0..=hcap).map(|h| t.x.len(h) as u64).sum::<u64>() * nl as u64; let wide = !a.iter().any(|s| s == "--u16");
    println!("G = {g}, {k} chain tiles, {} free cells, {nl} arrangements, half-sum up to {hcap}, {states} states, largest layer {:.2} GB of values ({} bits)", t.x.n,
        (0..=hcap).map(|h| t.x.len(h)).max().unwrap() as f64 * nl as f64 * if wide { 4e-9 } else { 2e-9 }, if wide { 32 } else { 16 });
    let pool: Vec<u64> = opt("--probe").map_or(Vec::new(), |f| read(&f));
    let probes: Vec<(usize, usize, u64, usize, u64)> = pool.iter().filter_map(|&b| t.locate(b).map(|(h, l, c, s, _)| (h, l, c, s, b))).collect();
    if opt("--probe").is_some() { println!("probe: {} of {} boards are in the table", probes.len(), pool.len()); }
    let maskout = opt("--maskout"); let meps: f32 = opt("--eps").map_or(2e-4, |v| v.parse().unwrap());
    if let Some(dir) = &maskout { std::fs::create_dir_all(dir).unwrap(); std::fs::write(format!("{dir}/meta.txt"), format!("{g} {k} {nl} {meps}\n")).unwrap();
        std::fs::write(format!("{dir}/arr.bin"), t.arr.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
    let dense = a.iter().any(|s| s == "--dense");
    let raw = a.iter().any(|s| s == "--rawsparse");
    let (pv, pm, advised) = if wide { solve::<f32>(&t, hcap, &probes, maskout.as_deref(), meps, dense, raw, states, t0, vkeep, opt("--valout")) } else { solve::<u16>(&t, hcap, &probes, maskout.as_deref(), meps, dense, raw, states, t0, vkeep, opt("--valout")) };
    let el = t0.elapsed().as_secs_f64(); println!("solved in {:.0} s, {:.2e} states per second", el, states as f64 / el);
    if maskout.is_some() { println!("mask table: {advised} states with advice ({:.2}% of all), eps {meps}", 100.0 * advised as f64 / states as f64); }
    if !probes.is_empty() { let mut sv = pv.clone(); sv.sort_by(|p, q| p.partial_cmp(q).unwrap()); let n = sv.len();
        println!("probe: mean value {:.5} over {} boards (all {} boards, the others at 0: {:.5}) | lowest {:.4}, tenth {:.4}, median {:.4}, highest {:.4}", sv.iter().map(|&v| v as f64).sum::<f64>() / n as f64, n, pool.len(),
            sv.iter().map(|&v| v as f64).sum::<f64>() / pool.len() as f64, sv[0], sv[n / 10], sv[n / 2], sv[n - 1]);
        if let Some(f) = a.iter().position(|s| s == "--probe").and_then(|i| a.get(i + 2)).filter(|f| !f.starts_with("--")) { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
            for ((p, v), m) in probes.iter().zip(&pv).zip(&pm) { writeln!(o, "{:016x} {:.6} {:.6} {:.6} {:.6} {:.6} {}", p.4, v, m[0], m[1], m[2], m[3], p.3).unwrap(); } } }
    let _ = fsym;
}
fn solve<T: Val>(t: &Lab, hcap: usize, probes: &[(usize, usize, u64, usize, u64)], maskout: Option<&str>, meps: f32, dense: bool, raw: bool, states: u64, t0: std::time::Instant, vkeep: usize, valout: Option<String>) -> (Vec<f32>, Vec<[f32; 4]>, u64) {
    let mut kept: Vec<Vec<u16>> = vec![Vec::new(); vkeep + 1];
    let x = &t.x; let nl = t.nl; let mut pv = vec![0f32; probes.len()]; let mut pm = vec![[-1f32; 4]; probes.len()]; let mut advised = 0u64;
    let (mut v1, mut v2): (Vec<T>, Vec<T>) = (Vec::new(), Vec::new()); let (mut done, mut last) = (0u64, 0u64);
    for h in (1..=hcap).rev() {
        if x.len(h) == 0 { v2 = std::mem::take(&mut v1); continue; }
        let av = t.pass_a(h, &v1, &v2); v2 = Vec::new();
        let (v0, mk) = t.pass_v(h, &av, maskout.map(|_| meps));
        if let Some(dir) = maskout {
            if dense { let mut o = vec![0u8; (mk.len() + 1) / 2]; o.par_iter_mut().enumerate().for_each(|(i, y)| { *y = mk[2 * i] | if 2 * i + 1 < mk.len() { mk[2 * i + 1] << 4 } else { 0 }; });
                advised += mk.par_iter().filter(|&&m| m != 0).count() as u64; std::fs::write(format!("{dir}/L{h}.bin"), &o).unwrap(); }
            else if raw { advised += write_sparse(dir, h, &mk); } else { advised += write_sparse_z(dir, h, &mk); } }
        for (i, &(ph, l, c, _, _)) in probes.iter().enumerate() { if ph == h { pv[i] = v0[x.rank(h, c) * nl + l].f(); pm[i] = t.moves(h, &av, l, c); } }
        if h <= vkeep { kept[h] = v0.iter().map(|y| <u16 as Val>::of(y.f())).collect(); }
        done += (x.len(h) * nl) as u64; drop(av); v2 = std::mem::replace(&mut v1, v0);
        let s = t0.elapsed().as_secs(); if s >= last + 60 { last = s; println!("  half-sum {h}, {:.1}% of the states, {s} s", 100.0 * done as f64 / states as f64); }
    }
    if let Some(f) = valout { Next::save(&f, t, &kept); }
    (pv, pm, advised)
}
