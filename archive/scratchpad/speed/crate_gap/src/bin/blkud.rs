//! blkud (Lean agent, 2026-11-24): blku with --stream DIR. In one regime a family's afterstate pass reads only its own
//! layers s+2 and s+4, so those layers are written to DIR per family and read back one family at a time; memory holds
//! the afterstates of every family at the current tile sum plus one family's neighbours. --size2 prints the peak
//! estimate of both designs. Otherwise the same as blku.
//! blku G POOL[,POOL...] --smin S [--min N] [--ring M T] [--target V] [--hcap H] [--u16] [--probe POOL [OUT]] [--maskout DIR [--eps E]]
//! Exact solve of the real game on a listed set of arrangements, across the stages (src/blku.rs).
//! POOL: real boards (u64). Every board of tile sum S and more gives its arrangement (its tiles of 2^G and more, up to
//! the 8 turns). The arrangements seen at least N times are listed. --ring M T: add the arrangements one move away
//! from the M most seen ones in which at most T chain tiles change cell and no chain tile merges.
//! --ringd D: grow the ring D times, each round from the arrangements the last round added (excursions of D moves).
//! --dup V: a board with two tiles of the same value 2^V or more counts as won (two 1024s: 99.96% of real games win).
//! --outv V: value of a move that leaves the list (default 0). With 1 the solve gives an upper bound of the game with
//! every arrangement allowed, so the two solves bracket what any longer list can reach.
//! --vmin V: no advice on a state whose best value is under V.
//! --scap S: no state above the total tile sum S (default 2^V + 80).
//! --homew HEX / --homed HEX: the win (target made) / the cascade shortcut count only when the board matches the pattern HEX
//! (cells that must hold given values, any turn of the board; several patterns separated by commas); otherwise the move
//! is worth --away V (default 0).
//! --gsteps S0:G0,S1:G1,...: the chain threshold by total tile sum (from S0 use G0, from S1 use G1, ...). The
//! positional G is then ignored. The cap on the content half-sum of a regime is 2^(G-1) + 32 unless --hcaps a,b,...
//! --grow FILE [--topmin V]: lists made by rule (the formation laboratory). Each board of FILE gives a top formation:
//! its tiles of 2^V and more (default 10), which never move. Below them every chain tile of 2^G to 2^(V-1) may stand on
//! any free cell: every set of such values with at most one value doubled, in every placement. POOL is then ignored.
//! --topfree D [--topneed a,b,...]: with --grow, the top tiles may also stand as in any formation that D real moves
//! can make from the home one (whatever the small tiles), but only once the lower chain holds the values a, b, ...
//! (default 9,8,7: the 512, the 256 and the 128 stand, tile sum 32640 and more for a top of five tiles).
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
    let gsteps: Vec<(u64, usize)> = match opt("--gsteps") { Some(x) => x.split(',').map(|y| { let q: Vec<&str> = y.split(':').collect(); (q[0].parse().unwrap(), q[1].parse().unwrap()) }).collect(), None => vec![(0, g)] };
    let hcaps: Vec<usize> = match opt("--hcaps") { Some(x) => x.split(',').map(|y| y.parse().unwrap()).collect(), None => if gsteps.len() == 1 && hcap != usize::MAX { vec![hcap] } else { gsteps.iter().map(|x| (1usize << (x.1 - 1)) + 32).collect() } };
    assert!(hcaps.len() == gsteps.len()); let hcap = hcaps[0];
    let reg_of = |s: u64| { let mut r = 0; while r + 1 < gsteps.len() && s >= gsteps[r + 1].0 { r += 1; } r };
    let mut cnt: std::collections::HashMap<(usize, u64), usize> = std::collections::HashMap::new(); let mut nb = 0usize;
    for f in a[2].split(',') { for b in read(f) { let ts = tile_sum(b); if ts < smin || (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) { continue; } nb += 1;
        let r = reg_of(ts); *cnt.entry((r, canon_arr(b & ge_mask(b, gsteps[r].1)))).or_insert(0) += 1; } }
    // --mink K N: an arrangement with K chain tiles or fewer (many free cells, costly) must be seen N times
    let mink: Option<(usize, usize)> = a.iter().position(|s| s == "--mink").map(|i| (a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap()));
    let nkc = |c: u64| (0..16).filter(|&i| (c >> (4 * i)) & 15 != 0).count();
    let mut list: Vec<(usize, (usize, u64))> = cnt.iter().filter(|x| *x.1 >= minc && mink.map_or(true, |(k, n)| nkc((x.0).1) > k || *x.1 >= n)).map(|(&c, &n)| (n, c)).collect(); list.sort_by(|p, q| q.cmp(p));
    let kept: usize = list.iter().map(|x| x.0).sum();
    println!("{} arrangements seen on {} boards of tile sum {} and more, {} listed (seen at least {} times), they hold {:.3}% of the boards", cnt.len(), nb, smin, list.len(), minc, 100.0 * kept as f64 / nb as f64);
    let mut arrs: Vec<(usize, u64)> = list.iter().map(|x| x.1).collect();
    if let Some(f) = opt("--grow") { let topmin: u64 = opt("--topmin").map_or(10, |v| v.parse().unwrap()); assert!(gsteps.len() == 1);
        let lows: Vec<u64> = (g as u64..topmin).collect(); let mut out: std::collections::HashSet<u64> = std::collections::HashSet::new();
        for b in read(&f) { let top: u64 = (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e >= topmin { e << (4 * i) } else { 0 } }).sum();
            let free: Vec<usize> = (0..16).filter(|&i| (top >> (4 * i)) & 15 == 0).collect();
            // the displaced tops: every formation of the top tiles that `depth` real moves can make from the home one
            let depth: usize = opt("--topfree").map_or(0, |v| v.parse().unwrap()); let need: Vec<u64> = opt("--topneed").map_or(vec![9, 8, 7], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
            let tmoved: usize = opt("--topmoved").map_or(2, |v| v.parse().unwrap());   // at most this many top tiles off their home cell
            let tb = g2048::board::Tables::new(); let topof = |x: u64| -> u64 { (0..16).map(|i| { let e = (x >> (4 * i)) & 15; if e >= topmin { e << (4 * i) } else { 0 } }).sum() };
            let mut tops: Vec<u64> = vec![top]; let mut frontier = vec![top];
            for _ in 0..depth { let found: Vec<u64> = frontier.par_iter().flat_map_iter(|&t| { let fr: Vec<usize> = (0..16).filter(|&i| (t >> (4 * i)) & 15 == 0).collect(); let mut set = std::collections::HashSet::new();
                    for code in 0..3usize.pow(fr.len() as u32) { let (mut bb, mut q) = (t, code); for &c in &fr { bb |= ((q % 3) as u64) << (4 * c); q /= 3; }
                        for d in 0..4 { let (b2, _) = tb.mv(bb, d); let t2 = topof(b2); let moved = (0..16).filter(|&i| (top >> (4 * i)) & 15 != 0 && (t2 >> (4 * i)) & 15 != (top >> (4 * i)) & 15).count(); if b2 != bb && t2 != t && moved <= tmoved { set.insert(t2); } } }
                    set.into_iter() }).collect();
                frontier = found.into_iter().filter(|x| !tops.contains(x)).collect::<std::collections::HashSet<u64>>().into_iter().collect(); tops.extend(frontier.iter().copied()); }
            if depth > 0 { println!("--topfree {depth}: {} formations of the top tiles (the home one included), allowed once the lower chain holds {:?}", tops.len(), need); }
            let growset: Option<Vec<u64>> = opt("--growset").map(|v| { let mut x: Vec<u64> = v.split(',').map(|y| y.parse().unwrap()).collect(); x.sort(); x });
            // every subset of the lower values, with at most one of them doubled
            for sub in 0u32..1 << lows.len() { let vals: Vec<u64> = (0..lows.len()).filter(|&i| sub >> i & 1 == 1).map(|i| lows[i]).collect();
                // --growset a,b,...: only this set of lower values, none doubled (one rung)
                if let Some(gs) = &growset { if vals != *gs { continue; } }
                for dbl in 0..=vals.len() { if growset.is_some() && dbl > 0 { continue; } let mut tiles = vals.clone(); if dbl > 0 { tiles.push(vals[dbl - 1]); }
                    if tiles.len() > free.len() { continue; }
                    let all = need.iter().all(|x| vals.contains(x));
                    // place the tiles one by one on the free cells (the set removes the double count of a doubled value)
                    fn place(tiles: &[u64], k: usize, free: &[usize], used: u32, cur: u64, out: &mut std::collections::HashSet<u64>) {
                        if k == tiles.len() { out.insert(canon_arr(cur)); return; }
                        for (ci, &c) in free.iter().enumerate() { if used >> ci & 1 == 0 { place(tiles, k + 1, free, used | 1 << ci, cur | tiles[k] << (4 * c), out); } } }
                    for &tp in tops.iter().take(if all { tops.len() } else { 1 }) { let fr: Vec<usize> = (0..16).filter(|&i| (tp >> (4 * i)) & 15 == 0).collect(); place(&tiles, 0, &fr, 0, tp, &mut out); } } } }
        // --growplus (blkud): keep the pool's listed arrangements and add the grown ones (union)
        if a.iter().any(|s| s == "--growplus") { let mut set: std::collections::HashSet<(usize, u64)> = arrs.iter().copied().collect(); for x in out { set.insert((0usize, x)); } arrs = set.into_iter().collect(); }
        else { arrs = out.into_iter().map(|a| (0usize, a)).collect(); }
        arrs.sort(); list = arrs.iter().map(|&x| (1usize, x)).collect();
        println!("--grow: {} arrangements made by rule (top tiles of 2^{} and more fixed, lower chain tiles on any free cell)", arrs.len(), topmin); }
    if let Some(i) = a.iter().position(|s| s == "--ring") { let (m, tmax): (usize, u32) = (a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap());
        // --ringk K: the ring is grown only from arrangements with at least K chain tiles (the families with few free cells are cheap)
        let kmin: usize = opt("--ringk").map_or(0, |v| v.parse().unwrap()); let nk = |c: u64| (0..16).filter(|&i| (c >> (4 * i)) & 15 != 0).count();
        // --ringd D: the ring is grown D times, each time from the arrangements the last round added (an excursion of D moves)
        let ringd: usize = opt("--ringd").map_or(1, |v| v.parse().unwrap());
        let mut top: Vec<(usize, u64)> = list.iter().filter(|x| nk((x.1).1) >= kmin).take(m).map(|x| x.1).collect();
        for _round in 0..ringd { if top.is_empty() { break; } let t = Uni::new_multi(&gsteps, &hcaps, target, &top);
        let found: Vec<(usize, u64)> = t.fams.par_iter().flat_map_iter(|fam| { let mut set = std::collections::HashSet::new(); let n = fam.x.n; let codes = 3usize.pow(n as u32); let g = fam.g;
            for l in 0..fam.nl { let a0 = fam.arr[l];
                for code in 0..codes { let (mut c, mut q) = (0u64, code); for j in 0..n { c |= ((q % 3) as u64) << (4 * j); q /= 3; }
                    let b = unsafe { std::arch::x86_64::_pdep_u64(c, fam.x.fm[l]) } | a0;
                    for d in 0..4 { let (b2, _) = unsafe { fam.x.mv(b, d) }; if b2 == b { continue; }
                        let a2 = b2 & ge_mask(b2, g); let same = (0..16).filter(|&i| (a2 >> (4 * i)) & 15 != 0).count() == fam.k;      // no chain merge
                        let moved = (0..16).filter(|&i| (a0 >> (4 * i)) & 15 != 0 && (a2 >> (4 * i)) & 15 != (a0 >> (4 * i)) & 15).count() as u32;
                        if same && moved >= 1 && moved <= tmax { set.insert((fam.reg, canon_arr(a2))); } } } }
            set.into_iter() }).collect();
        let known: std::collections::HashSet<(usize, u64)> = arrs.iter().copied().collect(); top = found.iter().copied().filter(|x| !known.contains(x) && nk(x.1) >= kmin).collect(); top.sort(); top.dedup();
        let before = arrs.len(); arrs.extend(found); arrs.sort(); arrs.dedup(); println!("--ring {m} {tmax}: {} arrangements -> {}", before, arrs.len()); } }
    // --ringmore K:D[,K:D...] [--ringmoret T]: after --ring, further rounds. Each K:D grows D rounds of one-move neighbours
    // (at most T chain tiles moving, default 8), the first round from every arrangement of the list so far with at least K
    // chain tiles, the next rounds from what the last round added. Deep excursions where the families are small.
    if let Some(spec) = opt("--ringmore") { let tmax: u32 = opt("--ringmoret").map_or(8, |v| v.parse().unwrap()); let nk = |c: u64| (0..16).filter(|&i| (c >> (4 * i)) & 15 != 0).count();
        for part in spec.split(',') { let q: Vec<usize> = part.split(':').map(|x| x.parse().unwrap()).collect(); let (kmin, depth) = (q[0], q[1]);
            let mut top: Vec<(usize, u64)> = arrs.iter().copied().filter(|x| nk(x.1) >= kmin).collect();
            for _round in 0..depth { if top.is_empty() { break; } let t = Uni::new_multi(&gsteps, &hcaps, target, &top);
                let found: Vec<(usize, u64)> = t.fams.par_iter().flat_map_iter(|fam| { let mut set = std::collections::HashSet::new(); let n = fam.x.n; let codes = 3usize.pow(n as u32); let g = fam.g;
                    for l in 0..fam.nl { let a0 = fam.arr[l];
                        for code in 0..codes { let (mut c, mut q) = (0u64, code); for j in 0..n { c |= ((q % 3) as u64) << (4 * j); q /= 3; }
                            let b = unsafe { std::arch::x86_64::_pdep_u64(c, fam.x.fm[l]) } | a0;
                            for d in 0..4 { let (b2, _) = unsafe { fam.x.mv(b, d) }; if b2 == b { continue; }
                                let a2 = b2 & ge_mask(b2, g); let same = (0..16).filter(|&i| (a2 >> (4 * i)) & 15 != 0).count() == fam.k;
                                let moved = (0..16).filter(|&i| (a0 >> (4 * i)) & 15 != 0 && (a2 >> (4 * i)) & 15 != (a0 >> (4 * i)) & 15).count() as u32;
                                if same && moved >= 1 && moved <= tmax { set.insert((fam.reg, canon_arr(a2))); } } } }
                    set.into_iter() }).collect();
                let known: std::collections::HashSet<(usize, u64)> = arrs.iter().copied().collect(); top = found.iter().copied().filter(|x| !known.contains(x) && nk(x.1) >= kmin).collect(); top.sort(); top.dedup();
                let before = arrs.len(); arrs.extend(found); arrs.sort(); arrs.dedup(); println!("--ringmore {kmin}:{depth}: {} arrangements -> {}", before, arrs.len()); } } }
    let t0 = std::time::Instant::now(); let mut t = Uni::new_multi(&gsteps, &hcaps, target, &arrs); let nf = t.fams.len(); if let Some(v) = opt("--scap") { t.scap = v.parse().unwrap(); } t.dup = dup; if let Some(v) = opt("--homew") { t.home_w = v.split(',').flat_map(|x| pattern8(u64::from_str_radix(x, 16).unwrap())).collect(); } if let Some(v) = opt("--homed") { t.home_d = v.split(',').flat_map(|x| pattern8(u64::from_str_radix(x, 16).unwrap())).collect(); } if let Some(v) = opt("--away") { t.away = v.parse().unwrap(); } if let Some(v) = opt("--vmin") { t.vmin = v.parse().unwrap(); } if let Some(v) = opt("--outv") { t.outv = v.parse().unwrap(); }
    let smax = t.fams.iter().map(|f| f.cs + 2 * hcaps[f.reg].min(f.x.hmax) as u64).max().unwrap().min(t.scap);
    let states: u64 = (smin..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>()).sum();
    let wide = !a.iter().any(|s| s == "--u16");
    println!("G = {}, {} arrangements in {nf} families, tile sums {smin} to {smax}, {states} states ({} bits)", gsteps.iter().map(|x| format!("{} from {}", x.1, x.0)).collect::<Vec<_>>().join(", "), arrs.len(), if wide { 32 } else { 16 });
    for f in &t.fams { let vals: Vec<String> = { let mut v: Vec<u64> = (0..16).map(|i| (f.arr[0] >> (4 * i)) & 15).filter(|&e| e != 0).collect(); v.sort(); v.iter().rev().map(|e| e.to_string()).collect() };
        println!("   family {} (G {}) : {} chain tiles, chain sum {}, {} arrangements, first {}", vals.join(" "), f.g, f.k, f.cs, f.nl, show(f.arr[0])); }
    if a.iter().any(|s| s == "--size2") { let bw = if wide { 4.0 } else { 2.0 } * 1e-9; let (mut best_all, mut best_one) = (0f64, 0f64);
        let mut s = smax; while s >= smin { let l = |f: usize, s: u64| t.layer(f, s).map_or(0, |h| t.fams[f].x.len(h) * t.fams[f].nl) as f64 * bw;
            let sum_s: f64 = (0..nf).map(|f| l(f, s)).sum(); let sum_all: f64 = sum_s + (0..nf).map(|f| l(f, s + 2) + l(f, s + 4)).sum::<f64>();
            let one: f64 = sum_s + (0..nf).map(|f| l(f, s) + l(f, s + 2) + l(f, s + 4)).fold(0.0, f64::max);
            if sum_all > best_all { best_all = sum_all; } if one > best_one { best_one = one; } if s < 2 { break; } s -= 2; }
        println!("live layers at the worst tile sum: {:.2} GB all in memory (blku), {:.2} GB streamed (afterstates of the layer plus one family)", best_all, best_one); return; }
    if a.iter().any(|s| s == "--size") { for f in 0..nf { let mx = (smin..=smax).step_by(2).filter_map(|s| t.layer(f, s).map(|h| t.fams[f].x.len(h) * t.fams[f].nl)).max().unwrap_or(0); println!("   family {f}: largest layer {:.2} GB", mx as f64 * if wide { 4e-9 } else { 2e-9 }); } return; }
    let pool: Vec<u64> = opt("--probe").map_or(Vec::new(), |f| read(&f));
    let probes: Vec<(u64, usize, usize, usize, u64, usize, u64)> = pool.iter().filter_map(|&b| t.locate(b).map(|(s, f, h, j, c, tn)| (s, f, h, j, c, tn, b))).collect();
    if opt("--probe").is_some() { println!("probe: {} of {} boards are in the table", probes.len(), pool.len()); }
    let maskout = opt("--maskout"); let meps: f32 = opt("--eps").map_or(2e-4, |v| v.parse().unwrap());
    if let Some(dir) = &maskout { t.save_meta(dir, meps); }
    let stream = opt("--stream"); if let Some(d) = &stream { assert!(gsteps.len() == 1, "--stream needs one regime"); std::fs::create_dir_all(d).unwrap(); }
    let (pv, pm, advised) = if wide { solve::<f32>(&t, smin, smax, &probes, maskout.as_deref(), meps, states, t0, stream.as_deref()) } else { solve::<u16>(&t, smin, smax, &probes, maskout.as_deref(), meps, states, t0, stream.as_deref()) };
    let el = t0.elapsed().as_secs_f64(); println!("solved in {:.0} s, {:.2e} states per second", el, states as f64 / el);
    if maskout.is_some() { println!("mask table: {advised} states with advice ({:.2}% of all), eps {meps}", 100.0 * advised as f64 / states as f64); }
    if !probes.is_empty() { let mut sv = pv.clone(); sv.sort_by(|p, q| p.partial_cmp(q).unwrap()); let n = sv.len();
        println!("probe: mean value {:.5} over {} boards (all {} boards, the others at 0: {:.5}) | lowest {:.4}, tenth {:.4}, median {:.4}, highest {:.4}", sv.iter().map(|&v| v as f64).sum::<f64>() / n as f64, n, pool.len(),
            sv.iter().map(|&v| v as f64).sum::<f64>() / pool.len() as f64, sv[0], sv[n / 10], sv[n / 2], sv[n - 1]);
        if let Some(f) = a.iter().position(|s| s == "--probe").and_then(|i| a.get(i + 2)).filter(|f| !f.starts_with("--")) { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
            for ((p, v), m) in probes.iter().zip(&pv).zip(&pm) { writeln!(o, "{:016x} {:.6} {:.6} {:.6} {:.6} {:.6} {}", p.6, v, m[0], m[1], m[2], m[3], p.5).unwrap(); } } }
    let _ = fsym;
}
fn solve<T: Val>(t: &Uni, smin: u64, smax: u64, probes: &[(u64, usize, usize, usize, u64, usize, u64)], maskout: Option<&str>, meps: f32, states: u64, t0: std::time::Instant, stream: Option<&str>) -> (Vec<f32>, Vec<[f32; 4]>, u64) {
    let nf = t.fams.len(); let mut pv = vec![0f32; probes.len()]; let mut pm = vec![[-1f32; 4]; probes.len()]; let mut advised = 0u64;
    let (mut v1, mut v2): (Vec<Vec<T>>, Vec<Vec<T>>) = ((0..nf).map(|_| Vec::new()).collect(), (0..nf).map(|_| Vec::new()).collect()); let (mut done, mut last) = (0u64, 0u64);
    let mut s = smax;
    while s >= smin {
        // afterstate values of every family at this tile sum, then the state values
        let av: Vec<Vec<T>> = if let Some(d) = stream {
            // one family at a time: its layers s+2 and s+4 come from disk, the rest stay empty (pass_a reads only family f)
            (0..nf).map(|f| match t.layer(f, s) { Some(h) if t.fams[f].x.len(h) > 0 => {
                let mut w1: Vec<Vec<T>> = (0..nf).map(|_| Vec::new()).collect(); let mut w2: Vec<Vec<T>> = (0..nf).map(|_| Vec::new()).collect();
                w1[f] = rd::<T>(d, f, s + 2); w2[f] = rd::<T>(d, f, s + 4); t.pass_a_s(f, h, s, &w1, &w2) }, _ => Vec::new() }).collect()
        } else { (0..nf).map(|f| match t.layer(f, s) { Some(h) if t.fams[f].x.len(h) > 0 => t.pass_a_s(f, h, s, &v1, &v2), _ => Vec::new() }).collect() };
        for f in 0..nf { let lay = t.layer(f, s); v2[f] = std::mem::take(&mut v1[f]);
            if let Some(h) = lay { if t.fams[f].x.len(h) > 0 {
                let (v0, mk) = t.pass_v(f, h, s, &av, maskout.map(|_| meps));
                if let Some(dir) = maskout { advised += write_layer(dir, f, h, &mk); }
                for (i, p) in probes.iter().enumerate() { if p.0 == s && p.1 == f { pv[i] = v0[t.fams[f].x.rank(h, p.4) * t.fams[f].nl + p.3].f(); pm[i] = t.moves(s, &av, f, p.3, p.4); } }
                done += v0.len() as u64; if let Some(d) = stream { wr(d, f, s, &v0); } else { v1[f] = v0; } } } }
        if let Some(d) = stream { for f in 0..nf { let _ = std::fs::remove_file(format!("{d}/F{f}_{}", s + 4)); } v1.iter_mut().chain(v2.iter_mut()).for_each(|v| *v = Vec::new()); }
        let el = t0.elapsed().as_secs(); if el >= last + 60 { last = el; println!("  tile sum {s}, {:.1}% of the states, {el} s", 100.0 * done as f64 / states as f64); }
        if s < 2 { break; } s -= 2;
    }
    (pv, pm, advised)
}

fn wr<T: Val>(d: &str, f: usize, s: u64, v: &[T]) { let b = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }; std::fs::write(format!("{d}/F{f}_{s}"), b).unwrap(); }
fn rd<T: Val>(d: &str, f: usize, s: u64) -> Vec<T> { match std::fs::read(format!("{d}/F{f}_{s}")) { Err(_) => Vec::new(), Ok(b) => {
    let n = b.len() / std::mem::size_of::<T>(); let mut v = vec![T::default(); n]; unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), v.as_mut_ptr() as *mut u8, n * std::mem::size_of::<T>()); } v } } }
