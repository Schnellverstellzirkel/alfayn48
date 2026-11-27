//! blkud (Lean agent, 2026-11-24): blku with --stream DIR. In one regime a family's afterstate pass reads only its own
//! layers s+2 and s+4, so those layers are written to DIR per family and read back one family at a time; memory holds
//! the afterstates of every family at the current tile sum plus one family's neighbours. --size2 prints the peak
//! estimate of both designs. Otherwise the same as blku.
//! --bagout FILE: per no-gap class (canonical arrangement, count of each free level) the mean value and the state count (24-byte
//! records); with --bagmm FILE2 also FILE2 with 32-byte records: the same plus f32 min and f32 max of the class (bounds for a border).
//! blku G POOL[,POOL...] --smin S [--min N] [--ring M T] [--target V] [--hcap H] [--u16] [--probe POOL [OUT]] [--maskout DIR [--eps E]]
//! Exact solve of the real game on a listed set of arrangements, across the stages (src/blku.rs).
//! POOL: real boards (u64). Every board of tile sum S and more gives its arrangement (its tiles of 2^G and more, up to
//! the 8 turns). The arrangements seen at least N times are listed. --ring M T: add the arrangements one move away
//! from the M most seen ones in which at most T chain tiles change cell and no chain tile merges.
//! --ringd D: grow the ring D times, each round from the arrangements the last round added (excursions of D moves).
//! --winlin c0,c1,c2,c3,c4 (Lean agent 2026-11-27): a terminal afterstate (the target made or the --dup shortcut) is worth
//! clamp(c0 + c1 empty + c2 corner + c3 breaks + c4 surv1, 0, 1) (blku::lin_feats) instead of 1: the next stage's real continuation.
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
//! --exitval MODE (Lean agent, 2026-11-26): per-layer exit values in place of the flat --outv. Before each tile sum s the solver
//! collects the distinct canonical exit afterstates of s (sorted), values them, and every exit move reads its value back by
//! binary search. MODE: flat:C (every exit worth C, through the whole loop: must give the bytes of --outv C);
//! sums:FILE (lines "LO HI V": exits of tile sum LO..=HI worth V, others --outv; no collection needed); sums1:FILE (the same
//! times the exit's exact one-spawn survival, blku::surv1);
//! pipe:CMD (sh -c CMD gets on stdin, per layer, u64 s, u64 n, then n u64 boards, sorted canonical; it answers n f32 on stdout).
//! --probe POOL OUT.bin: (u64 board, f64 value) records of the located boards, as repr_probeu writes them (for exitvis ledger2).
//! --vsum: print an order-free checksum of every state value (for byte checks between two solves).
use g2048::{blkl::{ge_mask, Val}, blkt::fsym, blku::*};
use rayon::prelude::*;
fn show(a: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (a >> (4 * (4 * r + c))) & 15; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "lintest" { let b = std::fs::read(&a[2]).unwrap(); let mut o = String::new();   // lintest BOARDS.u64 > features, one line a board
        for c in b.chunks_exact(8) { let f = g2048::blku::lin_feats(u64::from_le_bytes(c.try_into().unwrap())); o += &format!("{} {} {} {:.6}\n", f[0], f[1], f[2], f[3]); } print!("{o}"); return; }
    if a[1] == "surv1test" { let b = std::fs::read(&a[2]).unwrap(); let v: Vec<f32> = b.chunks_exact(8).map(|c| g2048::blku::surv1(u64::from_le_bytes(c.try_into().unwrap()))).collect();
        println!("surv1: {} boards, mean {:.6}, zero {:.6}, below 1 {:.6}", v.len(), v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64, v.iter().filter(|&&x| x == 0.0).count() as f64 / v.len() as f64, v.iter().filter(|&&x| x < 0.999).count() as f64 / v.len() as f64); return; }
    let g: usize = a[1].parse().unwrap();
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
    // --arrin FILE (Lean agent, 2026-11-24): the listed arrangements are read from FILE (u64 chain boards, as --arrout writes), not from POOL
    if let Some(f) = opt("--arrin") { assert!(gsteps.len() == 1); let mut v: Vec<(usize, u64)> = read(&f).into_iter().map(|x| (0usize, canon_arr(x))).collect(); v.sort(); v.dedup(); arrs = v; println!("--arrin: {} arrangements from {f}", arrs.len()); }
    let t0 = std::time::Instant::now(); let mut t = Uni::new_multi(&gsteps, &hcaps, target, &arrs); let nf = t.fams.len(); if let Some(v) = opt("--scap") { t.scap = v.parse().unwrap(); } t.dup = dup; if let Some(v) = opt("--winlin") { let c: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); assert!(c.len() == 5, "--winlin c0,c1,c2,c3,c4"); t.win_lin = Some([c[0], c[1], c[2], c[3], c[4]]); eprintln!("--winlin: terminals worth clamp({} + {} empty + {} corner + {} breaks + {} surv1, 0, 1)", c[0], c[1], c[2], c[3], c[4]); } if let Some(v) = opt("--homew") { t.home_w = v.split(',').flat_map(|x| pattern8(u64::from_str_radix(x, 16).unwrap())).collect(); } if let Some(v) = opt("--homed") { t.home_d = v.split(',').flat_map(|x| pattern8(u64::from_str_radix(x, 16).unwrap())).collect(); } if let Some(v) = opt("--away") { t.away = v.parse().unwrap(); } if let Some(v) = opt("--vmin") { t.vmin = v.parse().unwrap(); } if let Some(v) = opt("--outv") { t.outv = v.parse().unwrap(); }
    let smax = t.fams.iter().map(|f| f.cs + 2 * hcaps[f.reg].min(f.x.hmax) as u64).max().unwrap().min(t.scap);
    let states: u64 = (smin..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>()).sum();
    let wide = !a.iter().any(|s| s == "--u16");
    println!("G = {}, {} arrangements in {nf} families, tile sums {smin} to {smax}, {states} states ({} bits)", gsteps.iter().map(|x| format!("{} from {}", x.1, x.0)).collect::<Vec<_>>().join(", "), arrs.len(), if wide { 32 } else { 16 });
    for f in &t.fams { let vals: Vec<String> = { let mut v: Vec<u64> = (0..16).map(|i| (f.arr[0] >> (4 * i)) & 15).filter(|&e| e != 0).collect(); v.sort(); v.iter().rev().map(|e| e.to_string()).collect() };
        println!("   family {} (G {}) : {} chain tiles, chain sum {}, {} arrangements, first {}", vals.join(" "), f.g, f.k, f.cs, f.nl, show(f.arr[0])); }
    // --arrout FILE (Lean agent, 2026-11-24): write every listed arrangement (u64 chain board, as listed) and exit
    if let Some(i) = a.iter().position(|s| s == "--arrout") { let mut o: Vec<u8> = Vec::new(); for f in &t.fams { for &x in &f.arr { o.extend_from_slice(&x.to_le_bytes()); } }
        std::fs::write(&a[i + 1], &o).unwrap(); println!("arrout: {} arrangements written to {}", o.len() / 8, a[i + 1]); return; }
    // --gapcount (Lean agent, 2026-11-24): states with a gap (some level 2..2^(g-1) absent among the free tiles) can be read from the stage
    // one exponent lower through the gap shift. Counts them, and the stage one exponent lower (chain halved, free tiles below 2^(g-1)).
    if a.iter().any(|s| s == "--gapcount") {
        // dp over cells: (half-sum, mask of present levels 1..g-1) -> count, for g and n
        let table = |g: usize, n: usize, hmax: usize| -> Vec<Vec<u64>> { let lv = g - 1; let nm = 1usize << lv; let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
            let mut c = vec![vec![0u64; nm]; hmax + 1]; c[0][0] = 1;
            for _ in 0..n { let mut d = vec![vec![0u64; nm]; hmax + 1];
                for h in 0..=hmax { for mk in 0..nm { let v = c[h][mk]; if v == 0 { continue; }
                    for e in 0..g { let h2 = h + hv(e); if h2 > hmax { continue; } let m2 = if e == 0 { mk } else { mk | 1 << (e - 1) }; d[h2][m2] += v; } } }
                c = d; }
            c };
        let hc = hcaps[0]; let mut memo: std::collections::HashMap<(usize, usize), Vec<Vec<u64>>> = std::collections::HashMap::new();
        let (mut tot, mut nogap, mut chk, mut tot_lo, mut nogap_lo) = (0u64, 0u64, 0u64, 0u64, 0u64);
        for f in 0..nf { let fam = &t.fams[f]; let g = fam.g; let n = fam.x.n;
            let tb = memo.entry((g, n)).or_insert_with(|| table(g, n, hc)).clone(); let full = (1usize << (g - 1)) - 1;
            for s in (smin..=smax).step_by(2) { if let Some(h) = t.layer(f, s) { let all: u64 = tb[h].iter().sum(); tot += all * fam.nl as u64; nogap += tb[h][full] * fam.nl as u64; chk += (fam.x.len(h) * fam.nl) as u64; } }
            let tl = memo.entry((g - 1, n)).or_insert_with(|| table(g - 1, n, hc)).clone(); let full_lo = (1usize << (g - 2)) - 1; let cs2 = fam.cs / 2;
            for s2 in ((smin / 2)..=(t.scap / 2 + hc as u64)).step_by(2) { if s2 < cs2 { continue; } let h = ((s2 - cs2) / 2) as usize; if h > hc { continue; }
                let all: u64 = tl[h].iter().sum(); tot_lo += all * fam.nl as u64; nogap_lo += tl[h][full_lo] * fam.nl as u64; } }
        // the images themselves: a lower-stage board t with lowest absent level J (J = g-1: every level below 2^(g-1) present) has the
        // canonical preimage s = t with every tile above J one exponent higher. Count the t whose canonical preimage is a union state.
        let (mut img, mut img_ng, mut img_up, mut img_up_ng) = (0u64, 0u64, 0u64, 0u64);
        for f in 0..nf { let fam = &t.fams[f]; let g = fam.g; let n = fam.x.n; let hv = |e: usize| if e == 0 { 0 } else { 1usize << (e - 1) };
            for jj in 1..g { let nm = 1usize << (jj - 1); let (hlm, hhm) = (hc, hc / 2); let idx = |mk: usize, hl: usize, hh: usize| (mk * (hlm + 1) + hl) * (hhm + 1) + hh;
                let mut c = vec![0u64; nm * (hlm + 1) * (hhm + 1)]; c[idx(0, 0, 0)] = 1;
                for _ in 0..n { let mut d = vec![0u64; c.len()];
                    for mk in 0..nm { for hl in 0..=hlm { for hh in 0..=hhm { let v = c[idx(mk, hl, hh)]; if v == 0 { continue; }
                        d[idx(mk, hl, hh)] += v;                                                       // empty
                        for e in 1..jj { let h2 = hl + hv(e); if h2 <= hlm { d[idx(mk | 1 << (e - 1), h2, hh)] += v; } }
                        for e in (jj + 1)..(g - 1) { let h2 = hh + hv(e); if h2 <= hhm { d[idx(mk, hl, h2)] += v; } } } } }
                    c = d; }
                let lo = if smin > fam.cs { ((smin - fam.cs + 1) / 2) as usize } else { 0 }; let hi = (((smax.max(fam.cs) - fam.cs) / 2) as usize).min(hc).min(fam.x.hmax);
                for hl in 0..=hlm { for hh in 0..=hhm { let v = c[idx(nm - 1, hl, hh)]; if v == 0 { continue; }
                    if hl + 2 * hh <= hi && 2 * hl + 2 * hh >= lo { img_up += v * fam.nl as u64; if jj == g - 1 { img_up_ng += v * fam.nl as u64; } }
                    let hs = hl + 2 * hh; if hs > hc { continue; }
                    let ss = fam.cs + 2 * hs as u64; if ss < smin || ss > smax || t.layer(f, ss).is_none() { continue; }
                    img += v * fam.nl as u64; if jj == g - 1 { img_ng += v * fam.nl as u64; } } } } }
        println!("gapcount: images through the canonical gap: {} lower-stage boards (a lower bound on the stage the shift needs), {} of them without a gap at the lower scale", img, img_ng);
        println!("gapcount: images, upper bound (some gap level could give a union preimage by the tile sum): {} lower-stage boards, {} without a gap at the lower scale", img_up, img_up_ng);
        println!("gapcount: {} states ({} by the solver's own count); without a gap {} ({:.3}%), with a gap {} ({:.3}%)", tot, chk, nogap, 100.0 * nogap as f64 / tot as f64, tot - nogap, 100.0 * (tot - nogap) as f64 / tot as f64);
        println!("gapcount: the stage one exponent lower (chain halved, free tiles below 2^{}, tile sums {} to {}): {} states, {} without a gap ({:.3}%)", t.fams[0].g - 1, smin / 2, t.scap / 2 + hc as u64, tot_lo, nogap_lo, 100.0 * nogap_lo as f64 / tot_lo.max(1) as f64);
        println!("gapcount: store this stage's no-gap states plus the lower stage: {} states, {:.3} of the full {}; with the lower stage cut to its no-gap states as well: {} states, plus the stage two exponents lower for the rest (not counted)", nogap + tot_lo, (nogap + tot_lo) as f64 / tot as f64, tot, nogap + nogap_lo);
        return; }
    if a.iter().any(|s| s == "--size2") { let bw = if wide { 4.0 } else { 2.0 } * 1e-9; let (mut best_all, mut best_one) = (0f64, 0f64); let mut peak = (0f64, 0u64, 0f64);
        let mut s = smax; while s >= smin { let l = |f: usize, s: u64| t.layer(f, s).map_or(0, |h| t.fams[f].x.len(h) * t.fams[f].nl) as f64 * bw;
            let sum_s: f64 = (0..nf).map(|f| l(f, s)).sum(); let sum_all: f64 = sum_s + (0..nf).map(|f| l(f, s + 2) + l(f, s + 4)).sum::<f64>();
            let one: f64 = sum_s + (0..nf).map(|f| l(f, s) + l(f, s + 2) + l(f, s + 4)).fold(0.0, f64::max);
            if sum_all > best_all { best_all = sum_all; } if one > best_one { best_one = one; }
            // the profile (Lean agent, 2026-11-24): live GB at this tile sum and the share of the states solved once it is reached (the solve runs down)
            if a.iter().any(|x| x == "--profile") { let above: u64 = (s..=smax).step_by(2).map(|q| (0..nf).filter_map(|f| t.layer(f, q).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>()).sum();
                // what the in-memory solve holds while family f's values at s are made: the afterstates of every family at s, the new values
                // of families 0..=f at s, every family's s+2, and families after f at s+4
                let mut pk = 0f64; for f in 0..nf { let v: f64 = sum_s + (0..=f).map(|q| l(q, s)).sum::<f64>() + (0..nf).map(|q| l(q, s + 2)).sum::<f64>() + ((f + 1)..nf).map(|q| l(q, s + 4)).sum::<f64>(); if v > pk { pk = v; } }
                if pk > peak.0 { peak = (pk, s, 100.0 * above as f64 / states as f64); }
                if (smax - s) % 16 == 0 || a.iter().any(|x| x == "--profileall") { println!("profile: tile sum {s}: {:.2} GB live (afterstates plus layers s+2 and s+4), {:.2} GB at the worst family step, {:.1}% of the states solved", sum_all, pk, 100.0 * above as f64 / states as f64); } }
            if s < 2 { break; } s -= 2; }
        println!("live layers at the worst tile sum: {:.2} GB all in memory (blku), {:.2} GB streamed (afterstates of the layer plus one family)", best_all, best_one);
        if a.iter().any(|x| x == "--profile") { println!("profile: peak {:.2} GB of value arrays at tile sum {}, reached with {:.1}% of the states solved", peak.0, peak.1, peak.2); } return; }
    if a.iter().any(|s| s == "--size") { for f in 0..nf { let mx = (smin..=smax).step_by(2).filter_map(|s| t.layer(f, s).map(|h| t.fams[f].x.len(h) * t.fams[f].nl)).max().unwrap_or(0); println!("   family {f}: largest layer {:.2} GB", mx as f64 * if wide { 4e-9 } else { 2e-9 }); } return; }
    // --ringout FILE [--ringclos CLOS] (Lean agent, 2026-11-26): the ring of the list, every arrangement one move away from a listed
    // state, and exit. 24-byte records sorted by count: u64 canonical arrangement, u64 exit moves over all states, f64 weight over the
    // real-play closure CLOS (16-byte records u64 board, f64 reach: the reach of its boards' exit moves into the arrangement)
    if let Some(fo) = opt("--ringout") { let mut m: std::collections::HashMap<u64, (u64, f64)> = std::collections::HashMap::new(); let (mut tot, mut nst) = (0u64, 0u64);
        for s in (smin..=smax).step_by(2) { for (k, v) in t.exit_arrs(s) { m.entry(k).or_insert((0, 0.0)).0 += v; tot += v; } nst += (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>(); }
        let mut wt = 0f64; let mut win = 0f64;
        if let Some(cf) = opt("--ringclos") { let raw = std::fs::read(&cf).unwrap();
            let recs: Vec<(u64, f64)> = raw.chunks_exact(16).map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), f64::from_le_bytes(c[8..].try_into().unwrap()))).collect();
            let part: Vec<(u64, f64)> = recs.par_iter().flat_map_iter(|&(b, w)| { let e = t.board_exit_arrs(b); let n = e.len(); let _ = n; e.into_iter().map(move |k| (k, w)) }).collect();
            win = recs.par_iter().filter(|x| t.locate(x.0).is_some()).map(|x| x.1).sum(); wt = recs.iter().map(|x| x.1).sum();
            for (k, w) in part { m.entry(k).or_insert((0, 0.0)).1 += w; } }
        let mut v: Vec<(u64, (u64, f64))> = m.into_iter().collect(); v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(&b.0)));
        let mut o: Vec<u8> = Vec::new(); for (k, (c, w)) in &v { o.extend(k.to_le_bytes()); o.extend(c.to_le_bytes()); o.extend(w.to_le_bytes()); } std::fs::write(&fo, &o).unwrap();
        let cover = |q: f64| { let mut c = 0u64; for (i, x) in v.iter().enumerate() { c += x.1 .0; if c as f64 >= q * tot as f64 { return i + 1; } } v.len() };
        let wsum: f64 = v.iter().map(|x| x.1 .1).sum();
        println!("ring: {} arrangements one move away, {} exit moves over {} states ({:.3} a state); 50% of the moves in {}, 90% in {}, 99% in {}", v.len(), tot, nst, tot as f64 / nst.max(1) as f64, cover(0.5), cover(0.9), cover(0.99));
        if wt > 0.0 { println!("ring: closure reach {:.3}, {:.3} of it on listed boards, exit reach {:.5} ({:.4}% of the listed reach) on {} arrangements", wt, win, wsum, 100.0 * wsum / win.max(1e-12), v.iter().filter(|x| x.1 .1 > 0.0).count()); }
        println!("ring written to {fo}"); return; }
    let pool: Vec<u64> = opt("--probe").map_or(Vec::new(), |f| read(&f));
    let probes: Vec<(u64, usize, usize, usize, u64, usize, u64)> = pool.iter().filter_map(|&b| t.locate(b).map(|(s, f, h, j, c, tn)| (s, f, h, j, c, tn, b))).collect();
    if opt("--probe").is_some() { println!("probe: {} of {} boards are in the table", probes.len(), pool.len()); }
    // --keepout IN OUT (Lean agent, 2026-11-24): IN holds 16-byte records (u64 board, f32 value, f32 reach mass), as the chained reach cut
    // writes them. OUT gets the same records with the value set to the exact value of the board (NaN when it is not in the table).
    let keep: Option<(Vec<u8>, String)> = a.iter().position(|s| s == "--keepout").map(|i| (std::fs::read(&a[i + 1]).unwrap(), a[i + 2].clone()));
    let np = probes.len(); let mut probes = probes; let mut kpos: Vec<usize> = Vec::new();
    if let Some((kb, _)) = &keep { for (r, c) in kb.chunks_exact(16).enumerate() { let b = u64::from_le_bytes(c[0..8].try_into().unwrap());
            if let Some((s, f, h, j, cc, tn)) = t.locate(b) { probes.push((s, f, h, j, cc, tn, b)); kpos.push(r); } }
        println!("keep: {} of {} boards are in the table", kpos.len(), kb.len() / 16); }
    let mut bag: Option<std::collections::HashMap<(usize, u64), Vec<(f64, u32, f32, f32)>>> = opt("--bagout").map(|_| Default::default());
    let maskout = opt("--maskout"); let meps: f32 = opt("--eps").map_or(2e-4, |v| v.parse().unwrap());
    if let Some(dir) = &maskout { t.save_meta(dir, meps); }
    let stream = opt("--stream"); if let Some(d) = &stream { assert!(gsteps.len() == 1, "--stream needs one regime"); std::fs::create_dir_all(d).unwrap(); }
    let mut ex = ExitVal::parse(opt("--exitval")); let vsum = a.iter().any(|s| s == "--vsum");
    let (pv, pm, advised) = if wide { solve::<f32>(&mut t, smin, smax, &probes, maskout.as_deref(), meps, states, t0, stream.as_deref(), &mut bag, &mut ex, vsum) } else { solve::<u16>(&mut t, smin, smax, &probes, maskout.as_deref(), meps, states, t0, stream.as_deref(), &mut bag, &mut ex, vsum) };
    ex.report();
    if let Some((kb, out)) = &keep { let mut o = kb.clone(); for r in 0..kb.len() / 16 { o[16 * r + 8..16 * r + 12].copy_from_slice(&f32::NAN.to_le_bytes()); }
        let mut sv = 0f64; for (q, &r) in kpos.iter().enumerate() { let v = pv[np + q]; sv += v as f64; o[16 * r + 8..16 * r + 12].copy_from_slice(&v.to_le_bytes()); }
        std::fs::write(out, &o).unwrap(); println!("keep: {} values written to {out}, mean {:.5}", kpos.len(), sv / kpos.len().max(1) as f64); }
    let (pv, pm) = (pv[..np].to_vec(), pm[..np].to_vec()); let probes = &probes[..np];
    // --bagout FILE (Lean agent, 2026-11-24): the mean value of the states without a gap per class (arrangement, count of each free level);
    // 24-byte records: u64 canonical arrangement, u64 counts (nibble e = the number of free cells holding 2^e, nibble 0 the empty cells), f32 mean, u32 states
    if let (Some(bf), Some(bg)) = (opt("--bagout"), &bag) { let mut o: Vec<u8> = Vec::new(); let (mut nc, mut ns) = (0u64, 0u64);
        let mut keys: Vec<&(usize, u64)> = bg.keys().collect(); keys.sort();
        let mut omm: Vec<u8> = Vec::new(); // --bagmm FILE (Lean agent, 2026-11-25, for data's two-sided border): 32-byte records, the --bagout record plus f32 min and f32 max of the class
        for k in keys { let v = &bg[k]; for (l, &(sm, n, mn, mx)) in v.iter().enumerate() { if n == 0 { continue; } nc += 1; ns += n as u64;
            omm.extend_from_slice(&canon_arr(t.fams[k.0].arr[l]).to_le_bytes()); omm.extend_from_slice(&k.1.to_le_bytes()); omm.extend_from_slice(&((sm / n as f64) as f32).to_le_bytes()); omm.extend_from_slice(&n.to_le_bytes()); omm.extend_from_slice(&mn.to_le_bytes()); omm.extend_from_slice(&mx.to_le_bytes());
            o.extend_from_slice(&canon_arr(t.fams[k.0].arr[l]).to_le_bytes()); o.extend_from_slice(&k.1.to_le_bytes()); o.extend_from_slice(&((sm / n as f64) as f32).to_le_bytes()); o.extend_from_slice(&n.to_le_bytes()); } }
        std::fs::write(&bf, &o).unwrap(); println!("bag: {nc} classes over {ns} states without a gap, written to {bf}");
        if let Some(mf) = opt("--bagmm") { std::fs::write(&mf, &omm).unwrap(); println!("bag: min and max per class written to {mf}"); } }
    let el = t0.elapsed().as_secs_f64(); println!("solved in {:.0} s, {:.2e} states per second", el, states as f64 / el);
    if maskout.is_some() { println!("mask table: {advised} states with advice ({:.2}% of all), eps {meps}", 100.0 * advised as f64 / states as f64); }
    if !probes.is_empty() { let mut sv = pv.clone(); sv.sort_by(|p, q| p.partial_cmp(q).unwrap()); let n = sv.len();
        println!("probe: mean value {:.5} over {} boards (all {} boards, the others at 0: {:.5}) | lowest {:.4}, tenth {:.4}, median {:.4}, highest {:.4}", sv.iter().map(|&v| v as f64).sum::<f64>() / n as f64, n, pool.len(),
            sv.iter().map(|&v| v as f64).sum::<f64>() / pool.len() as f64, sv[0], sv[n / 10], sv[n / 2], sv[n - 1]);
        if let Some(f) = a.iter().position(|s| s == "--probe").and_then(|i| a.get(i + 2)).filter(|f| !f.starts_with("--")) { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
            if f.ends_with(".bin") { for (p, v) in probes.iter().zip(&pv) { o.write_all(&p.6.to_le_bytes()).unwrap(); o.write_all(&(*v as f64).to_le_bytes()).unwrap(); } }
            else { for ((p, v), m) in probes.iter().zip(&pv).zip(&pm) { writeln!(o, "{:016x} {:.6} {:.6} {:.6} {:.6} {:.6} {}", p.6, v, m[0], m[1], m[2], m[3], p.5).unwrap(); } } } }
    let _ = fsym;
}
/// per-layer exit values (--exitval), see the header
enum ExitMode { Off, Flat(f32), Sums(Vec<(u64, u64, f32, Option<[f32; 4]>)>), Pipe(std::process::Child, std::io::BufWriter<std::process::ChildStdin>, std::io::BufReader<std::process::ChildStdout>) }
struct ExitVal { m: ExitMode, s1: bool, base: Option<f32>, layers: u64, total: u64, most: (u64, u64), tc: f64, tv: f64 }
impl ExitVal {
    fn parse(o: Option<String>) -> ExitVal { let o2 = o.clone(); let m = match o { None => ExitMode::Off, Some(v) => { let (k, r) = v.split_once(':').expect("--exitval MODE:ARG");
        match k { "flat" => ExitMode::Flat(r.parse().unwrap()),
            "sums" | "sums1" | "lin" => ExitMode::Sums(std::fs::read_to_string(r).unwrap().lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| { let q: Vec<&str> = l.split_whitespace().collect();
                let c = if q.len() >= 7 { assert_eq!(k, "lin", "--exitval: a band line with coefficients needs lin:"); Some([q[3].parse().unwrap(), q[4].parse().unwrap(), q[5].parse().unwrap(), q[6].parse().unwrap()]) } else { None };
                (q[0].parse().unwrap(), q[1].parse().unwrap(), q[2].parse().unwrap(), c) }).collect()),
            "pipe" => { let mut ch = std::process::Command::new("sh").arg("-c").arg(r).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().expect("--exitval pipe: spawn");
                let (i, o) = (ch.stdin.take().unwrap(), ch.stdout.take().unwrap()); ExitMode::Pipe(ch, std::io::BufWriter::with_capacity(1 << 22, i), std::io::BufReader::with_capacity(1 << 22, o)) }
            _ => panic!("--exitval: flat:C, sums:FILE or pipe:CMD") } } };
        if !matches!(m, ExitMode::Off) { println!("exit values: {}", match &m { ExitMode::Flat(c) => format!("flat {c} through the per-layer tables"), ExitMode::Sums(v) => format!("{} tile-sum bands", v.len()), ExitMode::Pipe(..) => "a valuer process".into(), ExitMode::Off => String::new() }); }
        let s1 = o2.as_deref().map_or(false, |v| v.starts_with("sums1:")); if s1 { println!("exit values: each exit times its exact one-spawn survival"); }
        // lin:FILE (Lean agent, 2026-11-27): band lines "LO HI V" are sums1 bands (V x surv1); band lines "LO HI A C_EMPTY C_CORNER C_BREAKS
        // C_SURV1" make each exit of the band worth clamp(A + C . blku::lin_feats(exit afterstate), 0, 1)
        let s1 = s1 || o2.as_deref().map_or(false, |v| v.starts_with("lin:"));
        if let ExitMode::Sums(v) = &m { for q in v { if let Some(c) = q.3 { println!("exit values: {}-{}: {:.4} {:+.5} x empty {:+.5} x corner {:+.5} x breaks {:+.5} x surv1, clamped to 0..1", q.0, q.1, q.2, c[0], c[1], c[2], c[3]); } } }
        ExitVal { m, s1, base: None, layers: 0, total: 0, most: (0, 0), tc: 0.0, tv: 0.0 } }
    /// set the exit values of tile sum s in t (before its state pass)
    fn layer(&mut self, t: &mut Uni, s: u64) { use std::io::{Read, Write};
        if let ExitMode::Sums(v) = &self.m { let q = v.iter().find(|q| q.0 <= s && s <= q.1); t.exit_lin = q.and_then(|q| q.3); t.exit_s1 = self.s1 && t.exit_lin.is_none(); let b = *self.base.get_or_insert(t.outv); t.exk = Vec::new(); t.exv = Vec::new(); t.outv = q.map_or(b, |q| q.2); return; }
        if matches!(self.m, ExitMode::Off) { return; }
        let t1 = std::time::Instant::now(); let k = t.exits_of(s); self.tc += t1.elapsed().as_secs_f64(); let n = k.len() as u64;
        self.layers += 1; self.total += n; if n > self.most.0 { self.most = (n, s); } if std::env::var("BLKUD_EXITLOG").is_ok() { println!("exits at tile sum {s}: {n} distinct, collected in {:.2} s", t1.elapsed().as_secs_f64()); }
        let t2 = std::time::Instant::now();
        let v: Vec<f32> = match &mut self.m { ExitMode::Flat(c) => vec![*c; k.len()],
            ExitMode::Pipe(_, i, o) => { if k.is_empty() { Vec::new() } else {
                i.write_all(&s.to_le_bytes()).unwrap(); i.write_all(&n.to_le_bytes()).unwrap();
                i.write_all(unsafe { std::slice::from_raw_parts(k.as_ptr() as *const u8, k.len() * 8) }).unwrap(); i.flush().unwrap();
                let mut v = vec![0f32; k.len()]; o.read_exact(unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, v.len() * 4) }).expect("--exitval pipe: short answer");
                assert!(v.iter().all(|x| x.is_finite()), "--exitval pipe: a value is not finite at tile sum {s}"); v } },
            _ => unreachable!() };
        self.tv += t2.elapsed().as_secs_f64(); t.exk = k; t.exv = v; }
    fn report(&mut self) { if let ExitMode::Pipe(mut ch, i, o) = std::mem::replace(&mut self.m, ExitMode::Off) { drop(i); drop(o); let _ = ch.wait(); }
        if self.layers > 0 { println!("exit values: {} distinct exit afterstates over {} layers (most {} at tile sum {}), collected in {:.0} s, valued in {:.0} s", self.total, self.layers, self.most.0, self.most.1, self.tc, self.tv); } }
}
#[inline(always)] fn mix64(mut z: u64) -> u64 { z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); z ^ (z >> 31) }
fn solve<T: Val>(t: &mut Uni, smin: u64, smax: u64, probes: &[(u64, usize, usize, usize, u64, usize, u64)], maskout: Option<&str>, meps: f32, states: u64, t0: std::time::Instant, stream: Option<&str>,
    bag: &mut Option<std::collections::HashMap<(usize, u64), Vec<(f64, u32, f32, f32)>>>, ex: &mut ExitVal, vsum: bool) -> (Vec<f32>, Vec<[f32; 4]>, u64) {
    let mut csum = 0u64;
    // probes indexed by (tile sum, family), as repr_probeu does, so large probe pools cost nothing per layer
    let mut pidx: std::collections::HashMap<(u64, usize), Vec<usize>> = std::collections::HashMap::new(); for (i, p) in probes.iter().enumerate() { pidx.entry((p.0, p.1)).or_default().push(i); }
    let nf = t.fams.len(); let mut pv = vec![0f32; probes.len()]; let mut pm = vec![[-1f32; 4]; probes.len()]; let mut advised = 0u64;
    let (mut v1, mut v2): (Vec<Vec<T>>, Vec<Vec<T>>) = ((0..nf).map(|_| Vec::new()).collect(), (0..nf).map(|_| Vec::new()).collect()); let (mut done, mut last) = (0u64, 0u64);
    // tile sums are even: an odd cap (--scap) would walk odd sums, whose layers alias the even ones below them, and no probe would match
    let mut s = smax & !1; let mut hist = (vec![0u64; 512], [0f64; 2]);
    while s >= smin {
        // afterstate values of every family at this tile sum, then the state values
        let av: Vec<Vec<T>> = if let Some(d) = stream {
            // one family at a time: its layers s+2 and s+4 come from disk, the rest stay empty (pass_a reads only family f)
            (0..nf).map(|f| match t.layer(f, s) { Some(h) if t.fams[f].x.len(h) > 0 => {
                // (Lean 2026-11-27, ring under 14 GB) one regime: pass_a_s is pass_a on family f's own layers. The layer s+2 is read into
                // memory and the layer s+4 (the 4 spawns) is mapped from its file, so it sits in page cache, not in anonymous memory.
                // Same arithmetic in the same order as before, so the values and masks are bit-identical.
                let fam = &t.fams[f];
                if t.reg_of(s + 2) == fam.reg && t.reg_of(s + 4) == fam.reg {
                    let w1 = rd::<T>(d, f, s + 2); let m2 = Map::open(&format!("{d}/F{f}_{}", s + 4)); let e: &[T] = &[];
                    t.pass_a(f, h, &w1, m2.as_ref().map_or(e, |m| m.sl::<T>())) } else {
                let mut w1: Vec<Vec<T>> = (0..nf).map(|_| Vec::new()).collect(); let mut w2: Vec<Vec<T>> = (0..nf).map(|_| Vec::new()).collect();
                w1[f] = rd::<T>(d, f, s + 2); w2[f] = rd::<T>(d, f, s + 4); t.pass_a_s(f, h, s, &w1, &w2) } }, _ => Vec::new() }).collect()
        } else { (0..nf).map(|f| match t.layer(f, s) { Some(h) if t.fams[f].x.len(h) > 0 => t.pass_a_s(f, h, s, &v1, &v2), _ => Vec::new() }).collect() };
        // the state values at s+4 are read only by the afterstate pass, so they go before the new layer is made (data agent, 2026-11-25: peak 4 slices to 3)
        for x in v2.iter_mut() { *x = Vec::new(); }
        ex.layer(t, s);
        for f in 0..nf { let lay = t.layer(f, s); v2[f] = std::mem::take(&mut v1[f]);
            if let Some(h) = lay { if t.fams[f].x.len(h) > 0 {
                let (v0, mk) = t.pass_v(f, h, s, &av, maskout.map(|_| meps));
                if let Some(dir) = maskout { advised += write_layer(dir, f, h, &mk); }
                if vsum { let base = mix64((s << 32) ^ f as u64); csum = csum.wrapping_add(v0.par_iter().enumerate().map(|(i, x)| mix64(mix64(base ^ i as u64).wrapping_add(x.f().to_bits() as u64))).reduce(|| 0u64, |p, q| p.wrapping_add(q))); }
                if let Some(ix) = pidx.get(&(s, f)) { let part: Vec<(usize, f32, [f32; 4])> = ix.par_iter().map(|&i| { let p = &probes[i]; (i, v0[t.fams[f].x.rank(h, p.4) * t.fams[f].nl + p.3].f(), t.moves(s, &av, f, p.3, p.4)) }).collect();
                    for (i, v, m) in part { pv[i] = v; pm[i] = m; } }
                // the 8-bit value histogram, of all states and of the states without a gap (every free level 1..g-1 present), per layer
                { let fam = &t.fams[f]; let (nl, g) = (fam.nl, fam.g); let full = (1u32 << (g - 1)) - 1;
                  let hl = (0..fam.x.len(h)).into_par_iter().fold(|| vec![0u64; 512], |mut a, p| { let c = fam.x.unrank(h, p); let mut q = 0u32;
                        for i in 0..fam.x.n { let e = (c >> (4 * i)) & 15; if e > 0 { q |= 1 << (e - 1); } } let ng = q & full == full;
                        for l in 0..nl { let b = (v0[p * nl + l].f().clamp(0.0, 1.0) * 255.0).round() as usize; a[b] += 1; if ng { a[256 + b] += 1; } } a })
                    .reduce(|| vec![0u64; 512], |mut a, b| { for (x, y) in a.iter_mut().zip(&b) { *x += y; } a });
                  for z in 0..2 { let hz = &hl[256 * z..256 * (z + 1)]; let tt: u64 = hz.iter().sum(); if tt == 0 { continue; }
                      let e: f64 = hz.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / tt as f64; -p * p.log2() }).sum(); hist.1[z] += e * tt as f64;
                      for (x, y) in hist.0[256 * z..256 * (z + 1)].iter_mut().zip(hz) { *x += y; } } }
                // the bag (--bagout): per content without a gap, its count vector of free levels; sums of values per (family, counts, arrangement)
                if let Some(bg) = bag.as_mut() { let fam = &t.fams[f]; let (nl, g) = (fam.nl, fam.g); let full = (1u32 << (g - 1)) - 1;
                    type M = std::collections::HashMap<u64, Vec<(f64, u32, f32, f32)>>;
                    let add = |a: &mut M, k: u64, v: &[(f64, u32, f32, f32)]| { let e = a.entry(k).or_insert_with(|| vec![(0.0, 0, f32::INFINITY, f32::NEG_INFINITY); v.len()]); for (x, y) in e.iter_mut().zip(v) { x.0 += y.0; x.1 += y.1; x.2 = x.2.min(y.2); x.3 = x.3.max(y.3); } };
                    let m: M = (0..fam.x.len(h)).into_par_iter().with_min_len(4096).fold(M::new, |mut a, p| { let c = fam.x.unrank(h, p); let (mut q, mut cv) = (0u32, 0u64);
                            for i in 0..fam.x.n { let e = (c >> (4 * i)) & 15; if e > 0 { q |= 1 << (e - 1); } cv += 1u64 << (4 * e); }
                            if q & full == full { let e = a.entry(cv).or_insert_with(|| vec![(0.0, 0, f32::INFINITY, f32::NEG_INFINITY); nl]); for l in 0..nl { let x = v0[p * nl + l].f(); e[l].0 += x as f64; e[l].1 += 1; e[l].2 = e[l].2.min(x); e[l].3 = e[l].3.max(x); } } a })
                        .reduce(M::new, |mut a, b| { for (k, v) in b { add(&mut a, k, &v); } a });
                    for (k, v) in m { let e = bg.entry((f, k)).or_insert_with(|| vec![(0.0, 0, f32::INFINITY, f32::NEG_INFINITY); nl]); for (x, y) in e.iter_mut().zip(&v) { x.0 += y.0; x.1 += y.1; x.2 = x.2.min(y.2); x.3 = x.3.max(y.3); } } }
                done += v0.len() as u64; if let Some(d) = stream { wr(d, f, s, &v0); } else { v1[f] = v0; } } } }
        t.exk = Vec::new(); t.exv = Vec::new();
        if let Some(d) = stream { for f in 0..nf { let _ = std::fs::remove_file(format!("{d}/F{f}_{}", s + 4)); } v1.iter_mut().chain(v2.iter_mut()).for_each(|v| *v = Vec::new()); }
        let el = t0.elapsed().as_secs(); if el >= last + 60 { last = el; println!("  tile sum {s}, {:.1}% of the states, {el} s", 100.0 * done as f64 / states as f64); }
        if s < 2 { break; } s -= 2;
    }
    for (z, name) in ["all states", "states without a gap"].iter().enumerate() { let hz = &hist.0[256 * z..256 * (z + 1)]; let tt: u64 = hz.iter().sum(); if tt == 0 { continue; }
        let e: f64 = hz.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / tt as f64; -p * p.log2() }).sum();
        let e = e.abs(); let mut cum = 0u64; let med = { let mut m = 0; for (b, &c) in hz.iter().enumerate() { cum += c; if cum * 2 >= tt { m = b; break; } } m };
        println!("value histogram, {name}: {tt} values, 8-bit entropy {e:.3} bits ({:.3} given the family layer); value 0 on {:.2}%, 255 on {:.2}%, median {:.4}; {:.2} GB at that rate",
            hist.1[z] / tt as f64, 100.0 * hz[0] as f64 / tt as f64, 100.0 * hz[255] as f64 / tt as f64, med as f64 / 255.0, e * tt as f64 / 8e9); }
    if vsum { println!("value checksum {csum:016x}"); }
    (pv, pm, advised)
}

fn wr<T: Val>(d: &str, f: usize, s: u64, v: &[T]) { let b = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }; std::fs::write(format!("{d}/F{f}_{s}"), b).unwrap(); }
// (Lean 2026-11-27) read straight into the value array: the old read held the file's bytes and the array at once (twice the layer)
fn rd<T: Val>(d: &str, f: usize, s: u64) -> Vec<T> { use std::io::Read; let Ok(mut fh) = std::fs::File::open(format!("{d}/F{f}_{s}")) else { return Vec::new() };
    let n = fh.metadata().unwrap().len() as usize / std::mem::size_of::<T>(); let mut v = vec![T::default(); n];
    let b = unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, n * std::mem::size_of::<T>()) }; fh.read_exact(b).unwrap(); v }
extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; fn munmap(a: *mut u8, l: usize) -> i32; }
/// a read-only private map of a layer file (page aligned, so any value type lines up); unmapped on drop
struct Map { p: *mut u8, n: usize, _f: std::fs::File }
unsafe impl Sync for Map {} unsafe impl Send for Map {}
impl Map {
    fn open(path: &str) -> Option<Map> { let f = std::fs::File::open(path).ok()?; let n = f.metadata().unwrap().len() as usize;
        if n == 0 { return Some(Map { p: std::ptr::null_mut(), n: 0, _f: f }); }
        let p = unsafe { mmap(std::ptr::null_mut(), n, 1, 2, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) }; assert!(p as isize != -1, "blkud --stream: mmap failed");
        Some(Map { p, n, _f: f }) }
    fn sl<T>(&self) -> &[T] { if self.n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(self.p as *const T, self.n / std::mem::size_of::<T>()) } } }
}
impl Drop for Map { fn drop(&mut self) { if self.n > 0 { unsafe { munmap(self.p, self.n); } } } }
