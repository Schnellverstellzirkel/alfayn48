//! repr_stopcov (data agent 2026-11-26 05:00): what the last-stage exact list misses at the free12 stop, and what covering it costs.
//! repr_stopcov POOL[,POOL...] --smin S --min N --dup V --gsteps S0:G0,... --miss FILE [--cover 0.5,0.9,...]
//! The list is built as in repr_blkuprobe (arrangements of the pool boards of tile sum S and more seen N times). FILE: 24-byte records
//! (board u64, policy reach f64, expansion reach f64) from repr_freesolve11 FREE_STOPMISS. Each missed board is classed: its arrangement
//! is not listed, or it is listed and the board still falls outside (content above the cap of its regime). The unlisted arrangements are
//! then added by policy reach, heaviest first, until each --cover share of the missed reach is listed; for each, the states and largest
//! layer of the widened list (16 bits a state).
use g2048::{blkl::ge_mask, blku::*};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let opt = |n: &str| a.iter().position(|s| s == n).map(|i| a[i + 1].clone());
    let read = |f: &str| -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect() };
    let smin: u64 = opt("--smin").unwrap().parse().unwrap(); let minc: usize = opt("--min").unwrap().parse().unwrap(); let dup: u64 = opt("--dup").map_or(0, |v| v.parse().unwrap()); let target = 15u64;
    let gsteps: Vec<(u64, usize)> = opt("--gsteps").unwrap().split(',').map(|y| { let q: Vec<&str> = y.split(':').collect(); (q[0].parse().unwrap(), q[1].parse().unwrap()) }).collect();
    let hcaps: Vec<usize> = gsteps.iter().map(|x| (1usize << (x.1 - 1)) + 32).collect();
    let reg_of = |s: u64| { let mut r = 0; while r + 1 < gsteps.len() && s >= gsteps[r + 1].0 { r += 1; } r };
    let arr_of = |b: u64| { let r = reg_of(tile_sum(b)); (r, canon_arr(b & ge_mask(b, gsteps[r].1))) };
    let mut cnt: std::collections::HashMap<(usize, u64), usize> = std::collections::HashMap::new();
    for f in a[1].split(',') { for b in read(f) { let ts = tile_sum(b); if ts < smin || (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) { continue; } *cnt.entry(arr_of(b)).or_insert(0) += 1; } }
    let mut base: Vec<(usize, u64)> = cnt.iter().filter(|x| *x.1 >= minc).map(|x| *x.0).collect(); base.sort();
    let size = |arrs: &[(usize, u64)]| -> (u64, f64, usize) { let mut t = Uni::new_multi(&gsteps, &hcaps, target, arrs); t.dup = dup; let nf = t.fams.len();
        let smax = t.fams.iter().map(|f| f.cs + 2 * hcaps[f.reg].min(f.x.hmax) as u64).max().unwrap().min(t.scap);
        let st: u64 = (smin..=smax).step_by(2).map(|s| (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum::<u64>()).sum();
        let mx = (0..nf).map(|f| (smin..=smax).step_by(2).filter_map(|s| t.layer(f, s).map(|h| t.fams[f].x.len(h) * t.fams[f].nl)).max().unwrap_or(0)).max().unwrap_or(0);
        (st, mx as f64 * 2e-9, nf) };
    let (s0, l0, f0) = size(&base); println!("base list: {} arrangements, {f0} families, {s0} states, largest layer {l0:.2} GB", base.len());
    let miss: Vec<(u64, f64, f64)> = std::fs::read(opt("--miss").unwrap()).unwrap().chunks_exact(24).map(|c| (u64::from_le_bytes(c[..8].try_into().unwrap()), f64::from_le_bytes(c[8..16].try_into().unwrap()), f64::from_le_bytes(c[16..].try_into().unwrap()))).collect();
    let (wp, ww): (f64, f64) = (miss.iter().map(|x| x.1).sum(), miss.iter().map(|x| x.2).sum());
    let tb = { let mut t = Uni::new_multi(&gsteps, &hcaps, target, &base); t.dup = dup; t };
    let known: std::collections::HashSet<(usize, u64)> = base.iter().copied().collect();
    let mut cls = [(0usize, 0f64, 0f64); 4]; let mut un: std::collections::HashMap<(usize, u64), (f64, f64, usize)> = std::collections::HashMap::new();
    for &(b, p, w) in &miss { let ts = tile_sum(b); let c = if dup > 0 && doubled_t(b, dup, target) { 3 } else if !known.contains(&arr_of(b)) { 0 } else if tb.locate(b).is_none() { 1 } else { 2 };
        cls[c].0 += 1; cls[c].1 += p; cls[c].2 += w; if c == 0 { let e = un.entry(arr_of(b)).or_insert((0.0, 0.0, 0)); e.0 += p; e.1 += w; e.2 += 1; } let _ = ts; }
    println!("{} missed boards, policy reach {wp:.6}, expansion reach {ww:.6} a root", miss.len());
    for (c, nm) in ["arrangement not listed", "listed, board outside the caps", "in the table (missing from the probe)", "doubled tile (won under --dup)"].iter().enumerate() {
        println!("  {nm}: {} boards, policy reach {:.4} of the missed, expansion reach {:.4}", cls[c].0, cls[c].1 / wp.max(1e-300), cls[c].2 / ww.max(1e-300)); }
    let byw = a.iter().any(|x| x == "--byexp"); let pick = |x: &(f64, f64, usize)| if byw { x.1 } else { x.0 }; let tot = if byw { ww } else { wp }; let pc = |c: &(usize, f64, f64)| if byw { c.2 } else { c.1 };
    let mut ul: Vec<((usize, u64), (f64, f64, usize))> = un.into_iter().collect(); ul.sort_by(|p, q| pick(&q.1).partial_cmp(&pick(&p.1)).unwrap());
    println!("  {} unlisted arrangements; the heaviest five by policy reach (share of the missed): {:?}", ul.len(), ul.iter().take(5).map(|x| (format!("{:016x}", (x.0).1), (pick(&x.1) / tot * 1e4).round() / 1e4, (x.1).2)).collect::<Vec<_>>());
    let covers: Vec<f64> = opt("--cover").map_or(vec![0.5, 0.9], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    for &cv in &covers { let mut arrs = base.clone(); let mut acc = pc(&cls[2]) + pc(&cls[3]); let mut n = 0;
        for x in &ul { if acc >= cv * tot { break; } arrs.push(x.0); acc += pick(&x.1); n += 1; }
        if acc < cv * tot { println!("cover {cv}: not reachable by arrangements alone (at most {:.4} of the missed reach; the rest is outside the caps)", (tot - pc(&cls[1])) / tot); continue; }
        arrs.sort(); arrs.dedup(); let (s1, l1, f1) = size(&arrs);
        println!("cover {cv} of the missed {} reach:", if byw { "expansion" } else { "policy" }); println!("    +{n} arrangements ({} in all, {f1} families), {s1} states (x{:.2} the base), largest layer {l1:.2} GB", arrs.len(), s1 as f64 / s0 as f64); }
}
