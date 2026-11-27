//! tb: exact tables of real play around the chain (src/tb.rs, MATH.md Proposition 123).
//!   tb solve SPEC WEIGHTS NET OUT.pol [MAXP]   solve the frame and write the policy (2 bits per state)
//!   tb check SPEC WEIGHTS NET [MAXP]           solve in memory and compare with a direct recursion on full boards
//! The table rule of the network comes from the environment. G2048_LOADFROM=SUM loads only the tables the exits read.
//! Value of a state = largest expected score from it, where a move that stays in the frame is worth its reward plus
//! the mean over the spawns of the values that follow, and a move that leaves the frame is worth its reward plus the
//! network value of its afterstate. Solved by layers of the tile sum of the small tiles.
use g2048::{board::*, net::Net, tb::Tb};
use rayon::prelude::*;
use std::collections::HashMap;
use std::os::unix::fs::FileExt;
use std::time::Instant;

/// `eager`: every move that leaves the frame is valued by the network. Otherwise (the default) a move that leaves the
/// frame without making a tile 2^G is valued only when no other move exists: the policy stays in the kept placements
/// unless it is forced out. This skips most network evaluations.
/// `prob` = Some(dirty): probability mode. No reward and no network: a move that makes a tile 2^G is worth
/// `Tb::goal_prob`, any other move that leaves the frame is worth 0, a dead board 0. The value is the largest
/// probability of a good goal merge inside the kept placements.
/// the value of an afterstate outside the frame: the exact value of a later frame that holds it (`--next`, chained
/// frames), or else the network
fn exit_value(nexts: &[(Tb, std::fs::File, u64, u64)], net: &Net, a: u64) -> f32 {
    // all the frames given by --next share G here, so the key of the afterstate is computed once
    if let Some(first) = nexts.first() { let key = first.0.big_key(a);
        for (nf, f, flen, ck) in nexts { if *ck != key || nf.g != first.0.g { if nf.g == first.0.g { continue; } if nf.big_key(a) != *ck { continue; } }
            if let Some((p2, a2, _)) = nf.norm(a) { if let Some(v) = nf.after_value(f, *flen, p2, a2) { return v; } } break; } }
    net.v(a)
}

/// Probability mode, value of an afterstate where a tile 2^G was just made. Without a next frame: `Tb::goal_prob`
/// (1 when the new tile touches its twin, or the smallest chain tile when it has no twin, `w` otherwise).
/// With a next frame (`--next SPEC:VALUES`, one level up), two cases.
/// - The chain holds a 2^G (twin frame): the factor above times the value, in the next frame, of the board with the
///   merge done (the new tile removed, its twin doubled).
/// - The chain holds no 2^G (the new tile extends the free tiles of the next frame, whose ceilings allow it where
///   it stands): the value of the same board in the next frame, with no factor, since that frame knows where the
///   tile is.
/// The board is read as a board to move (one spawn is skipped: a small uniform optimism). The value file may hold
/// only a range of layers (`--vmax`, G2048_VMIN): outside it the board is cluttered and half the reference value
/// is taken. The reference value is G2048_VREF when set, else the value of the empty region of the next frame.
fn goal_value(tb: &Tb, nexts: &[(Tb, std::fs::File, u64, u64)], a: u64, w: f32) -> f32 {
    let Some((nf, f, flen, _)) = nexts.first() else { return tb.goal_prob(a, w) };
    static VREF: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let vref = *VREF.get_or_init(|| std::env::var("G2048_VREF").ok().map_or_else(|| nf.state_value(f, *flen, 0, nf.cbs[0]).unwrap(), |v| v.parse().unwrap()));
    for pt in 0..8 * tb.cbs.len() { let (pp, t) = (pt / 8, pt % 8); let a2 = if t == 0 { a } else { tb.apply(t, a) };
        if a2 & tb.cmask[pp] != tb.cbs[pp] { continue; }
        // the new tile: the only free cell that holds 2^G. Its twin: the chain cell that holds 2^G.
        let (mut newc, mut nnew, mut twin) = (16, 0, 16);
        for i in 0..16 { let e = (a2 >> (4 * i)) & 15; if e != tb.g { continue; }
            if (tb.cmask[pp] >> (4 * i)) & 15 != 0 { twin = i; } else { nnew += 1; newc = i; } }
        if nnew != 1 { return 0.5 * vref; }
        let (m, factor) = if twin < 16 { (((a2 & !(15u64 << (4 * newc))) & !(15u64 << (4 * twin))) | ((tb.g + 1) << (4 * twin)), tb.goal_prob(a, w)) } else { (a2, 1.0) };
        return match nf.norm(m) { Some((p2, m2, _)) => factor * nf.state_value(f, *flen, p2, m2).unwrap_or(0.5 * vref), None => factor * 0.5 * vref };
    }
    0.0   // the fixed tiles moved in the same move: not a goal
}

// G2048_PROBUP=1 (techniques agent A, 2026-11-22, after the Lean agent's optimistic pass): in probability mode a move that leaves the
// placements with the chain intact is worth 1 and competes with the moves inside. With --prob 1 and upper values in --next this
// gives an upper bound of the true value; the default pass (exits 0) gives the lower bound.
fn probup() -> bool { static P: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *P.get_or_init(|| std::env::var("G2048_PROBUP").map_or(false, |v| v == "1")) }
fn eval(tb: &Tb, t: &Tables, net: &Net, nexts: &[(Tb, std::fs::File, u64, u64)], b: u64, h: usize, v1: &[f32], v2: &[f32], eager: bool, prob: Option<f32>) -> (f32, u8) {
    let (l1, l2, n) = (tb.lsize[h + 1], tb.lsize[h + 2], tb.n);
    let mut best: Option<(f32, u8)> = None; let mut out = [(0u64, 0u32, 0u8); 4]; let mut nx = 0;
    for d in 0..4 { let (a, r) = t.mv(b, d); if a == b { continue; }
        let val = (if prob.is_some() { 0.0 } else { r as f32 }) + match tb.norm(a) {
            Some((p2, a2, _)) if prob.is_some() && tb.is_ready(p2, a2) => 1.0,
            Some((p2, a2, _)) => {
                // ranks of the boards after each spawn: rank = sum over the digits i of pre[i][S_i][d_i], S_i = half-sum
                // of the digits 0..i. A spawn in cell j keeps the terms below j and shifts S_i by its value above j.
                let (dg, _) = tb.digits(p2, a2);
                let (mut sp, mut low, mut u1, mut u2) = ([0usize; 16], [0usize; 16], [0usize; 16], [0usize; 16]);
                let (mut acc, mut run) = (0usize, 0usize);
                for i in 0..n { low[i] = acc; run += g2048::tb::hval(dg[i] as usize); sp[i] = run; acc += tb.pre_at(i, run, dg[i] as usize); }
                let (mut a1, mut a2s) = (0usize, 0usize);
                for i in (0..n).rev() { u1[i] = a1; u2[i] = a2s; a1 += tb.pre_at(i, sp[i] + 1, dg[i] as usize); a2s += tb.pre_at(i, sp[i] + 2, dg[i] as usize); }
                let (mut s, mut ne) = (0f64, 0usize);
                for j in 0..n { if dg[j] != 0 { continue; } ne += 1;
                    let r1 = low[j] + tb.pre_at(j, sp[j] + 1, 1) + u1[j]; let r2 = low[j] + tb.pre_at(j, sp[j] + 2, 2) + u2[j];
                    s += 0.9 * v1[p2 * l1 + r1] as f64 + 0.1 * v2[p2 * l2 + r2] as f64; }
                (s / ne as f64) as f32 }
            None => { if let Some(w) = prob { if tb.big_count(a) != tb.k { goal_value(tb, nexts, a, w) } else if probup() { 1.0 } else { out[nx] = (a, r, d as u8); nx += 1; continue; } }
                      else { if !eager && tb.big_count(a) == tb.k { out[nx] = (a, r, d as u8); nx += 1; continue; } exit_value(nexts, net, a) } } };
        if best.map_or(true, |x| val > x.0) { best = Some((val, d as u8)); } }
    if best.is_none() { for &(a, r, d) in &out[..nx] { let val = if prob.is_some() { 0.0 } else { r as f32 + exit_value(nexts, net, a) }; if best.map_or(true, |x| val > x.0) { best = Some((val, d)); } } }
    best.unwrap_or((0.0, 0))
}

/// solve by layers; the policy goes to `out` when given; all the value layers are returned when `keep`
/// `low` = (T, file): a bit per state, set when its value is below T (for a probability table: `luck` then leaves such a
/// board to the next frames or to the search). `probe` = boards: the values of those that lie in the frame are printed.
struct Extra<'a> { low: Option<(f32, &'a str)>, probe: Option<&'a [u64]> }
fn solve(tb: &Tb, t: &Tables, net: &Net, nexts: &[(Tb, std::fs::File, u64, u64)], out: Option<&str>, vout: Option<&str>, vmax: usize, keep: bool, eager: bool, prob: Option<f32>, ex: &Extra) -> Vec<Vec<f32>> {
    // G2048_VMIN=H: the value file holds only the layers from half-sum H on (the layers below stay holes of the file:
    // never read them). For a chained frame whose boards all hold a large free tile.
    let vmin: usize = std::env::var("G2048_VMIN").ok().map_or(0, |v| v.parse().unwrap());
    // G2048_VRANGES=A-B,C-D: the value file holds these ranges of layers (half-sums), whatever --vmax says when it
    // is below them. Put --vmax 0 and G2048_VMIN=1 to keep only the ranges. The ranges are written to FILE.layers.
    let vranges: Vec<(usize, usize)> = std::env::var("G2048_VRANGES").ok().map_or(vec![], |v| v.split(',').map(|x| { let (a, b) = x.split_once('-').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect());
    if let Some(o) = vout { if !vranges.is_empty() { std::fs::write(format!("{o}.layers"), std::env::var("G2048_VRANGES").unwrap()).unwrap(); } }
    let np = tb.cbs.len(); let t0 = Instant::now(); let f = out.map(|o| std::fs::File::create(o).unwrap());
    let fv = vout.map(|o| std::fs::File::create(o).unwrap());
    let states = np * tb.lsize.iter().sum::<usize>(); let big = *tb.lsize.iter().max().unwrap();
    println!("G = {}, chain {:?}, {} placements, {} free cells: {} states, largest layer {:.2} GB", tb.g, tb.chain, np, tb.n, states, (np * big * 4) as f64 / 1e9);
    let (mut v1, mut v2): (Vec<f32>, Vec<f32>) = (vec![], vec![]); let mut all = vec![Vec::new(); tb.hmax + 3];
    let (mut last, mut done, mut exits) = (0u64, 0usize, [0usize; 4]);
    // G2048_TBVERIFY=1: the parallel packing of each layer is compared with a serial one
    let verify = std::env::var("G2048_TBVERIFY").map_or(false, |v| v == "1");
    let fl = ex.low.map(|(_, o)| std::fs::File::create(o).unwrap()); let mut nlow = 0usize;
    // the probe boards that lie in the frame, by layer: (index in the layer array, index in the pool)
    let mut pr: Vec<Vec<(usize, usize)>> = vec![Vec::new(); tb.hmax + 1]; let mut pv: Vec<(usize, f32)> = Vec::new();
    if let Some(pool) = ex.probe { for (k, &b) in pool.iter().enumerate() { if let Some((p, b2, _)) = tb.norm(b) { let (d, h) = tb.digits(p, b2); pr[h].push((p * tb.lsize[h] + tb.rank(&d, h), k)); } } }
    for h in (0..=tb.hmax).rev() {
        let l = tb.lsize[h];
        if l == 0 { v2 = std::mem::take(&mut v1); continue; }
        let mut v0 = vec![0f32; np * l]; let mut pol = vec![0u8; np * l];
        // 2 MiB pages for the layer arrays: the reads of the two next layers are random over up to 1 GB
        g2048::net::advise_huge(v0.as_mut_ptr(), v0.len()); g2048::net::advise_huge(pol.as_mut_ptr(), pol.len());
        let list = tb.layer(h); assert_eq!(list.len(), l);
        // chunks of one placement are split again so that all the cores work when there are few placements
        let step = (l / 64).max(1024);
        v0.par_chunks_mut(step).zip(pol.par_chunks_mut(step)).enumerate().for_each(|(ci, (vc, pc))| {
            for i in 0..vc.len() { let gi = ci * step + i; let (p, li) = (gi / l, gi % l);
                let (v, d) = eval(tb, t, net, nexts, tb.board(p, list[li] as usize), h, &v1, &v2, eager, prob); vc[i] = v; pc[i] = d; } });
        if let Some(fv) = &fv { if (h <= vmax && h >= vmin) || vranges.iter().any(|r| h >= r.0 && h <= r.1) { fv.write_all_at(unsafe { std::slice::from_raw_parts(v0.as_ptr() as *const u8, v0.len() * 4) }, tb.voff[h]).unwrap(); } }
        { let e = pol.par_chunks(1 << 20).map(|c| { let mut x = [0usize; 4]; for &d in c { x[d as usize] += 1; } x }).reduce(|| [0usize; 4], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]); for q in 0..4 { exits[q] += e[q]; } }
        if let (Some(fl), Some((thr, _))) = (&fl, ex.low) { let mut bits = vec![0u8; (np * l + 7) / 8];
            nlow += bits.par_chunks_mut(1 << 16).zip(v0.par_chunks(8 << 16)).map(|(bc, vc)| { let mut c = 0usize; for (i, &v) in vc.iter().enumerate() { if v < thr { bc[i / 8] |= 1 << (i & 7); c += 1; } } c }).sum::<usize>();
            if verify { let mut ser = vec![0u8; (np * l + 7) / 8]; for (i, &v) in v0.iter().enumerate() { if v < thr { ser[i / 8] |= 1 << (i & 7); } } assert!(ser == bits, "parallel low mask differs at layer {h}"); }
            fl.write_all_at(&bits, tb.loff[h]).unwrap(); }
        for &(i, k) in &pr[h] { pv.push((k, v0[i])); }
        if let Some(f) = &f { let mut packed = vec![0u8; (np * l + 3) / 4];
            packed.par_chunks_mut(1 << 16).zip(pol.par_chunks(4 << 16)).for_each(|(bc, pc)| { for (i, &d) in pc.iter().enumerate() { bc[i / 4] |= d << (2 * (i & 3)); } });
            if verify { let mut ser = vec![0u8; (np * l + 3) / 4]; for (i, &d) in pol.iter().enumerate() { ser[i / 4] |= d << (2 * (i & 3)); } assert!(ser == packed, "parallel packing differs at layer {h}"); }
            f.write_all_at(&packed, tb.poff[h]).unwrap(); }
        if h == 0 { println!("  value of the empty region by placement (first 8): {:?}", &v0[..np.min(8)]); }
        done += np * l; if keep { all[h] = v0.clone(); }
        v2 = std::mem::replace(&mut v1, v0);
        let s = t0.elapsed().as_secs();
        if s >= last + 60 || h == 0 { last = s; println!("  half-sum {h} done, {:.1}% of the states, {s} s", 100.0 * done as f64 / states as f64); }
    }
    println!("solved in {} s | stored moves by direction {:?}{}", t0.elapsed().as_secs(), exits, out.map_or(String::new(), |o| format!(" | wrote {o}")));
    if let Some((thr, o)) = ex.low { println!("low mask {o}: {nlow} states of {states} below {thr} ({:.2}%)", 100.0 * nlow as f64 / states as f64); }
    // G2048_PROBEOUT=FILE (techniques agent A, 2026-11-22): also write "pool index, value" for every probe board in the frame.
    if let (Some(_), Ok(o)) = (ex.probe, std::env::var("G2048_PROBEOUT")) { let mut t = String::new(); for &(k, v) in &pv { t.push_str(&format!("{k} {v}\n")); } std::fs::write(o, t).unwrap(); }
    if let Some(pool) = ex.probe { let mut v: Vec<f32> = pv.iter().map(|x| x.1).collect(); v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() { println!("probe: none of the {} boards lies in the frame", pool.len()); } else {
            let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize]; let mean = v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64;
            println!("probe: {} of {} boards lie in the frame | mean value {:.5} | 5% {:.4} 25% {:.4} median {:.4} 75% {:.4} 95% {:.4} | below 0.5: {:.2}%", v.len(), pool.len(), mean, q(0.05), q(0.25), q(0.5), q(0.75), q(0.95), 100.0 * v.iter().filter(|&&x| x < 0.5).count() as f64 / v.len() as f64); } }
    all
}

fn brute(tb: &Tb, t: &Tables, net: &Net, nexts: &[(Tb, std::fs::File, u64, u64)], b: u64, memo: &mut HashMap<u64, f32>, eager: bool, prob: Option<f32>) -> f32 {
    if let Some(v) = memo.get(&b) { return *v; }
    let mut best: Option<f32> = None; let mut out = vec![];
    for d in 0..4 { let (a, r) = t.mv(b, d); if a == b { continue; }
        let val = (if prob.is_some() { 0.0 } else { r as f32 }) + if prob.is_some() && tb.norm_ref(a).map_or(false, |(p2, a2, _)| tb.is_ready(p2, a2)) { 1.0 } else if tb.norm_ref(a).is_some() {
            let (mut s, mut ne) = (0f64, 0);
            for i in 0..16 { if (a >> (4 * i)) & 15 == 0 { ne += 1; s += 0.9 * brute(tb, t, net, nexts, a | 1 << (4 * i), memo, eager, prob) as f64 + 0.1 * brute(tb, t, net, nexts, a | 2 << (4 * i), memo, eager, prob) as f64; } }
            (s / ne as f64) as f32 }
        else if let Some(w) = prob { if tb.chain_board(a).1 != tb.k { goal_value(tb, nexts, a, w) } else { out.push((a, r)); continue; } }
        else if !eager && tb.chain_board(a).1 == tb.k { out.push((a, r)); continue; }
        else { exit_value(nexts, net, a) };
        if best.map_or(true, |x| val > x) { best = Some(val); } }
    if best.is_none() { for (a, r) in out { let val = if prob.is_some() { 0.0 } else { r as f32 + exit_value(nexts, net, a) }; if best.map_or(true, |x| val > x) { best = Some(val); } } }
    let v = best.unwrap_or(0.0); memo.insert(b, v); v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let eager = a.iter().any(|x| x == "--eager"); let a: Vec<String> = a.into_iter().filter(|x| x != "--eager").collect();
    // --prob W: probability mode, a goal merge that is not good is worth W
    let prob: Option<f32> = a.iter().position(|x| x == "--prob").map(|i| a[i + 1].parse().unwrap());
    // --values FILE: also write the values (f32 per state), needed when a later solve chains into this frame.
    // --next SPEC:VALUES (several allowed): frames solved before, later in the game. An exit afterstate that lies in
    // one of them takes its exact value in place of the network's.
    let vout: Option<String> = a.iter().position(|x| x == "--values").map(|i| a[i + 1].clone());
    let nexts: Vec<(Tb, std::fs::File, u64, u64)> = a.iter().enumerate().filter(|(_, x)| *x == "--next").map(|(i, _)| { let (sp, vf) = a[i + 1].split_once(':').unwrap(); let f = std::fs::File::open(vf).unwrap(); let l = f.metadata().unwrap().len(); let nf = Tb::load(sp, usize::MAX); let ck = nf.chain_key(); (nf, f, l, ck) }).collect();
    // --vmax H: the value file holds only the layers up to half-sum H (the boards a goal merge can lead to hold few small tiles)
    let vmax: usize = a.iter().position(|x| x == "--vmax").map_or(usize::MAX, |i| a[i + 1].parse().unwrap());
    // --low T FILE: a low-mask file (1 bit per state, value below T). --probe POOL: print the values of these boards.
    let low: Option<(f32, String)> = a.iter().position(|x| x == "--low").map(|i| (a[i + 1].parse().unwrap(), a[i + 2].clone()));
    let probe: Option<Vec<u64>> = a.iter().position(|x| x == "--probe").map(|i| std::fs::read(&a[i + 1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    let ex = Extra { low: low.as_ref().map(|(t, f)| (*t, f.as_str())), probe: probe.as_deref() };
    let a: Vec<String> = { let mut o = Vec::new(); let mut skip = 0; for x in a { if skip > 0 { skip -= 1; continue; } if x == "--prob" || x == "--values" || x == "--next" || x == "--vmax" || x == "--probe" { skip = 1; continue; } if x == "--low" { skip = 2; continue; } o.push(x); } o };
    let maxp: usize = a.get(if a[1] == "solve" { 6 } else { 5 }).map_or(usize::MAX, |x| x.parse().unwrap());
    let tb = Tb::load(&a[2], maxp); let t = Tables::new(); let net = Net::load(&a[3], &a[4]);
    match a[1].as_str() {
        "solve" => { solve(&tb, &t, &net, &nexts, Some(&a[5]), vout.as_deref(), vmax, false, eager, prob, &ex); }
        "check" => {
            let vtmp = format!("{}/tbcheck_values.bin", std::env::var("SCRATCH").unwrap_or("/tmp".into()));
            let all = solve(&tb, &t, &net, &nexts, None, Some(&vtmp), usize::MAX, true, eager, prob, &ex);
            // the value file read back through `after_value` against the layers in memory
            { let fv = std::fs::File::open(&vtmp).unwrap(); let (mut wd, mut cn, mut rg) = (0f32, 0, 0x2545F4914F6CDD1Du64);
              for _ in 0..2000 { rg ^= rg << 13; rg ^= rg >> 7; rg ^= rg << 17; let p = (rg % tb.cbs.len() as u64) as usize; let mut c = 0usize;
                  for j in 0..tb.n { rg ^= rg << 13; rg ^= rg >> 7; rg ^= rg << 17; let d = if rg % 3 == 0 { 0 } else { 1 + (rg >> 8) % (tb.capj[j] as u64 - 1) }; c += d as usize * tb.pw[j]; }
                  let a2 = tb.board(p, c); let (mut dg, h) = tb.digits(p, a2); let (mut sm, mut ne) = (0f64, 0);
                  for j in 0..tb.n { if dg[j] != 0 { continue; } ne += 1;
                      dg[j] = 1; sm += 0.9 * all[h + 1][p * tb.lsize[h + 1] + tb.rank(&dg, h + 1)] as f64;
                      dg[j] = 2; sm += 0.1 * all[h + 2][p * tb.lsize[h + 2] + tb.rank(&dg, h + 2)] as f64; dg[j] = 0; }
                  if ne == 0 { continue; }
                  let d = (tb.after_value(&fv, fv.metadata().unwrap().len(), p, a2).unwrap() - (sm / ne as f64) as f32).abs(); if d > wd { wd = d; } cn += 1; }
              println!("check: value file read back on {cn} afterstates: largest difference {wd:.3}"); }
            std::fs::remove_file(&vtmp).ok();
            let (mut memo, mut worst, mut rel, mut cnt, mut rng) = (HashMap::new(), 0f32, 0f32, 0, 0x9E3779B97F4A7C15u64);
            let mut next = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
            for _ in 0..300 {
                // a random placement, a nearly full region of large tiles: the game from there is short
                let p = (next() % tb.cbs.len() as u64) as usize; let mut c = 0usize;
                for j in 0..tb.n { let d = if next() % 6 == 0 { 0 } else { let top = tb.capj[j] as u64 - 1; top - (next() % 3).min(top - 1) }; c += d as usize * tb.pw[j]; }
                let b = tb.board(p, c); let (dg, h) = tb.digits(p, b);
                let x = all[h][p * tb.lsize[h] + tb.rank(&dg, h)]; let y = brute(&tb, &t, &net, &nexts, b, &mut memo, eager, prob);
                let d = (x - y).abs(); if d > worst { worst = d; rel = d / y.abs().max(1.0); } cnt += 1;
            }
            println!("check: {cnt} random states, table against the direct recursion: largest difference {worst:.3} points (relative {rel:.1e}), {} boards in the recursion", memo.len());
        }
        _ => panic!("tb solve|check"),
    }
}
