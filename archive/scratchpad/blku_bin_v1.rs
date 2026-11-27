//! blku G POOL[,POOL...] --smin S [--min N] [--ring M T] [--target V] [--hcap H] [--u16] [--probe POOL [OUT]] [--maskout DIR [--eps E]]
//! Exact solve of the real game on a listed set of arrangements, across the stages (src/blku.rs).
//! POOL: real boards (u64). Every board of tile sum S and more gives its arrangement (its tiles of 2^G and more, up to
//! the 8 turns). The arrangements seen at least N times are listed. --ring M T: add the arrangements one move away
//! from the M most seen ones in which at most T chain tiles change cell and no chain tile merges.
//! --dup V: a board with two tiles of the same value 2^V or more counts as won (two 1024s: 99.96% of real games win).
//! --outv V: value of a move that leaves the list (default 0). With 1 the solve gives an upper bound of the game with
//! every arrangement allowed, so the two solves bracket what any longer list can reach.
//! --vmin V: no advice on a state whose best value is under V.
//! --scap S: no state above the total tile sum S (default 2^V + 80).
//! --target V: the tile 2^V is the win (default 15). --hcap H: contents of half-sum above H are worth 0.
//! --probe: exact value and move values of real boards (board, value, left, right, up, down on the turned board, turn).
use g2048::{blkl::{ge_mask, Val}, blkt::fsym, blku::*};
use rayon::prelude::*;
fn show(a: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (a >> (4 * (4 * r + c))) & 15; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g: usize = a[1].parse().unwrap();
    let opt = |n: &str| a.iter().position(|s| s == n).map(|i| a[i + 1].clone());
    let read = |f: &str| -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect() };
    let smin: u64 = opt("--smin").expect("--smin S").parse().unwrap(); let minc: usize = opt("--min").map_or(1, |v| v.parse().unwrap());
    let target: u64 = opt("--target").map_or(15, |v| v.parse().unwrap()); let hcap: usize = opt("--hcap").map_or(usize::MAX, |v| v.parse().unwrap());
    let dup: u64 = opt("--dup").map_or(0, |v| v.parse().unwrap());
    let mut cnt: std::collections::HashMap<u64, usize> = std::collections::HashMap::new(); let mut nb = 0usize;
    for f in a[2].split(',') { for b in read(f) { if tile_sum(b) < smin || (0..16).any(|i| (b >> (4 * i)) & 15 >= target) || (dup > 0 && doubled(b, dup)) { continue; } nb += 1; *cnt.entry(canon_arr(b & ge_mask(b, g))).or_insert(0) += 1; } }
    // --mink K N: an arrangement with K chain tiles or fewer (many free cells, costly) must be seen N times
    let mink: Option<(usize, usize)> = a.iter().position(|s| s == "--mink").map(|i| (a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap()));
    let nkc = |c: u64| (0..16).filter(|&i| (c >> (4 * i)) & 15 != 0).count();
    let mut list: Vec<(usize, u64)> = cnt.iter().filter(|x| *x.1 >= minc && mink.map_or(true, |(k, n)| nkc(*x.0) > k || *x.1 >= n)).map(|(&c, &n)| (n, c)).collect(); list.sort_by(|p, q| q.cmp(p));
    let kept: usize = list.iter().map(|x| x.0).sum();
    println!("{} arrangements seen on {} boards of tile sum {} and more, {} listed (seen at least {} times), they hold {:.3}% of the boards", cnt.len(), nb, smin, list.len(), minc, 100.0 * kept as f64 / nb as f64);
    let mut arrs: Vec<u64> = list.iter().map(|x| x.1).collect();
    if let Some(i) = a.iter().position(|s| s == "--ring") { let (m, tmax): (usize, u32) = (a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap());
        // --ringk K: the ring is grown only from arrangements with at least K chain tiles (the families with few free cells are cheap)
        let kmin: usize = opt("--ringk").map_or(0, |v| v.parse().unwrap()); let nk = |c: u64| (0..16).filter(|&i| (c >> (4 * i)) & 15 != 0).count();
        let top: Vec<u64> = list.iter().filter(|x| nk(x.1) >= kmin).take(m).map(|x| x.1).collect(); let t = Uni::new(g, target, hcap, &top);
        let found: Vec<u64> = t.fams.par_iter().flat_map_iter(|fam| { let mut set = std::collections::HashSet::new(); let n = fam.x.n; let codes = 3usize.pow(n as u32);
            for l in 0..fam.nl { let a0 = fam.arr[l];
                for code in 0..codes { let (mut c, mut q) = (0u64, code); for j in 0..n { c |= ((q % 3) as u64) << (4 * j); q /= 3; }
                    let b = unsafe { std::arch::x86_64::_pdep_u64(c, fam.x.fm[l]) } | a0;
                    for d in 0..4 { let (b2, _) = unsafe { fam.x.mv(b, d) }; if b2 == b { continue; }
                        let a2 = b2 & ge_mask(b2, g); let same = (0..16).filter(|&i| (a2 >> (4 * i)) & 15 != 0).count() == fam.k;      // no chain merge
                        let moved = (0..16).filter(|&i| (a0 >> (4 * i)) & 15 != 0 && (a2 >> (4 * i)) & 15 != (a0 >> (4 * i)) & 15).count() as u32;
                        if same && moved >= 1 && moved <= tmax { set.insert(canon_arr(a2)); } } } }
            set.into_iter() }).collect();
        let before = arrs.len(); arrs.extend(found); arrs.sort(); arrs.dedup(); println!("--ring {m} {tmax}: {} arrangements -> {}", before, arrs.len()); }
    let t0 = std::time::Instant::now(); let mut t = Uni::new(g, target, hcap, &arrs); let nf = t.fams.len(); if let Some(v) = opt("--scap") { t.scap = v.parse().unwrap(); } t.dup = dup; if let Some(v) = opt("--vmin") { t.vmin = v.parse().unwrap(); } if let Some(v) = opt("--outv") { t.outv = v.parse().unwrap(); }
    let smax = t.fams.iter().map(|f| f.cs + 2 * hcap.min(f.x.hmax) as u64).max().unwrap().min(t.scap);
    let states: u64 = (smin..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>()).sum();
    let wide = !a.iter().any(|s| s == "--u16");
    println!("G = {g}, {} arrangements in {nf} families, tile sums {smin} to {smax}, {states} states ({} bits)", arrs.len(), if wide { 32 } else { 16 });
    for f in &t.fams { let vals: Vec<String> = { let mut v: Vec<u64> = (0..16).map(|i| (f.arr[0] >> (4 * i)) & 15).filter(|&e| e != 0).collect(); v.sort(); v.iter().rev().map(|e| e.to_string()).collect() };
        println!("   family {} : {} chain tiles, chain sum {}, {} arrangements, first {}", vals.join(" "), f.k, f.cs, f.nl, show(f.arr[0])); }
    if a.iter().any(|s| s == "--size") { for f in 0..nf { let mx = (smin..=smax).step_by(2).filter_map(|s| t.layer(f, s).map(|h| t.fams[f].x.len(h) * t.fams[f].nl)).max().unwrap_or(0); println!("   family {f}: largest layer {:.2} GB", mx as f64 * if wide { 4e-9 } else { 2e-9 }); } return; }
    let pool: Vec<u64> = opt("--probe").map_or(Vec::new(), |f| read(&f));
    let probes: Vec<(u64, usize, usize, usize, u64, usize, u64)> = pool.iter().filter_map(|&b| t.locate(b).map(|(s, f, h, j, c, tn)| (s, f, h, j, c, tn, b))).collect();
    if opt("--probe").is_some() { println!("probe: {} of {} boards are in the table", probes.len(), pool.len()); }
    let maskout = opt("--maskout"); let meps: f32 = opt("--eps").map_or(2e-4, |v| v.parse().unwrap());
    if let Some(dir) = &maskout { t.save_meta(dir, meps); }
    let (pv, pm, advised) = if wide { solve::<f32>(&t, smin, smax, &probes, maskout.as_deref(), meps, states, t0) } else { solve::<u16>(&t, smin, smax, &probes, maskout.as_deref(), meps, states, t0) };
    let el = t0.elapsed().as_secs_f64(); println!("solved in {:.0} s, {:.2e} states per second", el, states as f64 / el);
    if maskout.is_some() { println!("mask table: {advised} states with advice ({:.2}% of all), eps {meps}", 100.0 * advised as f64 / states as f64); }
    if !probes.is_empty() { let mut sv = pv.clone(); sv.sort_by(|p, q| p.partial_cmp(q).unwrap()); let n = sv.len();
        println!("probe: mean value {:.5} over {} boards (all {} boards, the others at 0: {:.5}) | lowest {:.4}, tenth {:.4}, median {:.4}, highest {:.4}", sv.iter().map(|&v| v as f64).sum::<f64>() / n as f64, n, pool.len(),
            sv.iter().map(|&v| v as f64).sum::<f64>() / pool.len() as f64, sv[0], sv[n / 10], sv[n / 2], sv[n - 1]);
        if let Some(f) = a.iter().position(|s| s == "--probe").and_then(|i| a.get(i + 2)).filter(|f| !f.starts_with("--")) { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
            for ((p, v), m) in probes.iter().zip(&pv).zip(&pm) { writeln!(o, "{:016x} {:.6} {:.6} {:.6} {:.6} {:.6} {}", p.6, v, m[0], m[1], m[2], m[3], p.5).unwrap(); } } }
    let _ = fsym;
}
fn solve<T: Val>(t: &Uni, smin: u64, smax: u64, probes: &[(u64, usize, usize, usize, u64, usize, u64)], maskout: Option<&str>, meps: f32, states: u64, t0: std::time::Instant) -> (Vec<f32>, Vec<[f32; 4]>, u64) {
    let nf = t.fams.len(); let mut pv = vec![0f32; probes.len()]; let mut pm = vec![[-1f32; 4]; probes.len()]; let mut advised = 0u64;
    let (mut v1, mut v2): (Vec<Vec<T>>, Vec<Vec<T>>) = ((0..nf).map(|_| Vec::new()).collect(), (0..nf).map(|_| Vec::new()).collect()); let (mut done, mut last) = (0u64, 0u64);
    let mut s = smax;
    while s >= smin {
        // afterstate values of every family at this tile sum, then the state values
        let av: Vec<Vec<T>> = (0..nf).map(|f| match t.layer(f, s) { Some(h) if t.fams[f].x.len(h) > 0 => t.pass_a(f, h, &v1[f], &v2[f]), _ => Vec::new() }).collect();
        for f in 0..nf { let lay = t.layer(f, s); v2[f] = std::mem::take(&mut v1[f]);
            if let Some(h) = lay { if t.fams[f].x.len(h) > 0 {
                let (v0, mk) = t.pass_v(f, h, s, &av, maskout.map(|_| meps));
                if let Some(dir) = maskout { advised += write_layer(dir, f, h, &mk); }
                for (i, p) in probes.iter().enumerate() { if p.0 == s && p.1 == f { pv[i] = v0[t.fams[f].x.rank(h, p.4) * t.fams[f].nl + p.3].f(); pm[i] = t.moves(s, &av, f, p.3, p.4); } }
                done += v0.len() as u64; v1[f] = v0; } } }
        let el = t0.elapsed().as_secs(); if el >= last + 60 { last = el; println!("  tile sum {s}, {:.1}% of the states, {el} s", 100.0 * done as f64 / states as f64); }
        if s < 2 { break; } s -= 2;
    }
    (pv, pm, advised)
}
