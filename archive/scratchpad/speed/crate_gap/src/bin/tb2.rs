//! tb2: probability tables of frames with ceilings, split index (src/sx.rs, MATH.md Proposition 133).
//!   tb2 solve SPEC OUT.pol W [--probe POOL]   solve and write the policy (2 bits per state)
//!   tb2 check SPEC W                           solve in memory and compare with a direct recursion on full boards
//! Value of a state = largest probability of the goal (a second tile 2^G next to its twin, worth 1, or elsewhere,
//! worth W) over the policies that keep the fixed tiles on a listed placement and every free cell under its ceiling.
use g2048::{board::Tables, sx::Sx};
use rayon::prelude::*;
use std::collections::HashMap;
use std::os::unix::fs::FileExt;
use std::time::Instant;

struct Ptr<T>(*mut T);
unsafe impl<T> Sync for Ptr<T> {}
unsafe impl<T> Send for Ptr<T> {}

/// Spawn patterns of the small codes, the same for every big code. For the small code at position q of `lss`
/// (class r, index k): the targets of a new tile on each of its empty cells, as indices in the classes r + 1 (a 2)
/// and r + 2 (a 4). For a big code: the mask of its empty cells.
struct Pat { off: Vec<u32>, t1: Vec<u32>, t2: Vec<u32>, ne: Vec<u8>, bempty: Vec<u8> }
fn pat(sx: &Sx) -> Pat {
    let (mut off, mut t1, mut t2, mut ne) = (vec![0u32; sx.nsmall + 1], Vec::new(), Vec::new(), vec![0u8; sx.nsmall]);
    for q in 0..sx.nsmall { let s = sx.lss[q] as usize;
        for j in 0..sx.ns { if (s / sx.pws[j]) % (sx.caps[sx.nb + j] + 1) == 0 { t1.push(sx.rsmall[s + sx.pws[j]]); t2.push(sx.rsmall[s + 2 * sx.pws[j]]); ne[q] += 1; } }
        off[q + 1] = t1.len() as u32; }
    assert!(sx.nb <= 8);
    let bempty = (0..sx.nbig).map(|b| (0..sx.nb).map(|j| (((b / sx.pwb[j]) % (sx.caps[j] + 1) == 0) as u8) << j).sum()).collect();
    Pat { off, t1, t2, ne, bempty }
}

/// work items of a layer: (placement, class, range of big codes of the class), about 2^16 states each
fn items(sx: &Sx, h: usize) -> Vec<(usize, usize, usize, usize)> {
    let mut it = Vec::new();
    for p in 0..sx.np { for c in 0..sx.vcls.len() { let v = sx.vcls[c]; if v > h || h - v > sx.rs || sx.cnts[h - v] == 0 { continue; }
        let nbc = sx.offb[c + 1] - sx.offb[c]; let step = ((1usize << 16) / sx.cnts[h - v] as usize).max(1);
        let mut i = 0; while i < nbc { it.push((p, c, i, (i + step).min(nbc))); i += step; } } }
    it
}

/// Two-pass layer (MATH.md Proposition 134). Pass A: the value of every board of the layer seen as an afterstate,
/// A(a) = mean over the spawns of the next values. A spawn on a big cell reads a run of consecutive values (the small
/// code keeps its index), a spawn on a small cell reads inside one block with a pattern that does not depend on the
/// big code. Pass V: V(s) = max over the moves of A(move(s)), one read per move.
fn layer2(sx: &Sx, pt: &Pat, t: &Tables, h: usize, v1: &[f32], v2: &[f32], pre1: &[u64], pre2: &[u64], w: f32) -> (Vec<f32>, Vec<u8>, Vec<u64>) {
    let l = sx.lsize[h] as usize; let pre = sx.prefix(h); let its = items(sx, h);
    let mut av = vec![0f32; sx.np * l]; g2048::net::advise_huge(av.as_mut_ptr(), av.len());
    let pa = Ptr(av.as_mut_ptr());
    its.par_iter().for_each(|&(p, c, i0, i1)| { let pa = &pa;
        let r = h - sx.vcls[c]; let cs = sx.cnts[r] as usize; let q0 = sx.offs[r];
        let (l1, l2) = (p * sx.lsize[h + 1] as usize, p * sx.lsize[h + 2] as usize);
        let (cs1, cs2) = (sx.cnts[r + 1] as usize, sx.cnts[r + 2] as usize);
        let mut acc = vec![0f32; cs];
        for bi in i0..i1 { let b = sx.lbs[sx.offb[c] + bi] as usize; let em = pt.bempty[b];
            let out = unsafe { std::slice::from_raw_parts_mut(pa.0.add(p * l + pre[c] as usize + bi * cs), cs) };
            acc.fill(0.0); let neb = em.count_ones();
            for j in 0..sx.nb { if em >> j & 1 == 0 { continue; } let (b1, b2) = (b + sx.pwb[j], b + 2 * sx.pwb[j]);
                let s1 = l1 + pre1[sx.clsb[b1] as usize] as usize + sx.idxb[b1] as usize * cs;
                let s2 = l2 + pre2[sx.clsb[b2] as usize] as usize + sx.idxb[b2] as usize * cs;
                let (x1, x2) = (&v1[s1..s1 + cs], &v2[s2..s2 + cs]);
                for k in 0..cs { acc[k] += 0.9 * x1[k] + 0.1 * x2[k]; } }
            let (base1, base2) = (l1 + pre1[c] as usize + bi * cs1, l2 + pre2[c] as usize + bi * cs2);
            for k in 0..cs { let q = q0 + k; let mut sa = acc[k];
                for e in pt.off[q] as usize..pt.off[q + 1] as usize { unsafe {
                    sa += 0.9 * *v1.get_unchecked(base1 + *pt.t1.get_unchecked(e) as usize) + 0.1 * *v2.get_unchecked(base2 + *pt.t2.get_unchecked(e) as usize); } }
                let ne = neb + pt.ne[q] as u32; out[k] = if ne == 0 { 0.0 } else { sa / ne as f32 }; } } });
    let mut v0 = vec![0f32; sx.np * l]; let mut pol = vec![0u8; sx.np * l];
    g2048::net::advise_huge(v0.as_mut_ptr(), v0.len()); g2048::net::advise_huge(pol.as_mut_ptr(), pol.len());
    let (pv, pp) = (Ptr(v0.as_mut_ptr()), Ptr(pol.as_mut_ptr())); let av = &av[..]; let pre_ = &pre[..];
    its.par_iter().for_each(|&(p, c, i0, i1)| { let (pv, pp) = (&pv, &pp);
        let r = h - sx.vcls[c]; let cs = sx.cnts[r] as usize; let small = &sx.lss[sx.offs[r]..sx.offs[r + 1]];
        for bi in i0..i1 { let b = sx.lbs[sx.offb[c] + bi] as usize; let fb = sx.fixed[p] | sx.bboard[p][b];
            let start = p * l + pre_[c] as usize + bi * cs; let sb = &sx.sboard[p];
            for (k, &s) in small.iter().enumerate() { let board = fb | sb[s as usize]; let (mut best, mut bd) = (-1f32, 0u8);
                for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; }
                    let val = match sx.place_of(a) { None => 0.0, Some(p2) => match sx.codes2(p2, a) { Err(0) => 0.0, Err(_) => sx.goal(a, w),
                        Ok((b2, s2)) => unsafe { *av.get_unchecked(p2 * l + sx.rank(pre_, h, b2, s2) as usize) } } };
                    if val > best { best = val; bd = d as u8; } }
                unsafe { *pv.0.add(start + k) = best.max(0.0); *pp.0.add(start + k) = bd; } } } });
    (v0, pol, pre)
}

/// one layer: values and moves, from the two next layers (one pass, each state evaluates its four afterstates)
fn layer(sx: &Sx, t: &Tables, h: usize, v1: &[f32], v2: &[f32], pre1: &[u64], pre2: &[u64], w: f32) -> (Vec<f32>, Vec<u8>, Vec<u64>) {
    let l = sx.lsize[h] as usize; let pre = sx.prefix(h);
    let mut v0 = vec![0f32; sx.np * l]; let mut pol = vec![0u8; sx.np * l];
    g2048::net::advise_huge(v0.as_mut_ptr(), v0.len()); g2048::net::advise_huge(pol.as_mut_ptr(), pol.len());
    // work items: (placement, class, range of big codes of the class)
    let mut items: Vec<(usize, usize, usize, usize)> = Vec::new();
    for p in 0..sx.np { for c in 0..sx.vcls.len() { let v = sx.vcls[c]; if v > h || h - v > sx.rs || sx.cnts[h - v] == 0 { continue; }
        let nbc = sx.offb[c + 1] - sx.offb[c]; let step = ((1usize << 16) / sx.cnts[h - v] as usize).max(1);
        let mut i = 0; while i < nbc { items.push((p, c, i, (i + step).min(nbc))); i += step; } } }
    let (pv, pp) = (Ptr(v0.as_mut_ptr()), Ptr(pol.as_mut_ptr()));
    items.par_iter().for_each(|&(p, c, i0, i1)| { let (pv, pp) = (&pv, &pp);
        let r = h - sx.vcls[c]; let cs = sx.cnts[r] as usize; let small = &sx.lss[sx.offs[r]..sx.offs[r + 1]];
        for bi in i0..i1 { let b = sx.lbs[sx.offb[c] + bi] as usize; let fb = sx.fixed[p] | sx.bboard[p][b];
            let start = p * l + pre[c] as usize + bi * cs; let sb = &sx.sboard[p];
            for (k, &s) in small.iter().enumerate() {
                let (v, d) = sx.eval(t, fb | sb[s as usize], h, v1, v2, pre1, pre2, w);
                unsafe { *pv.0.add(start + k) = v; *pp.0.add(start + k) = d; } } } });
    (v0, pol, pre)
}

fn solve(sx: &Sx, t: &Tables, out: Option<&str>, w: f32, probe: Option<&[u64]>, keep: bool) -> Vec<Vec<f32>> {
    let t0 = Instant::now(); let f = out.map(|o| std::fs::File::create(o).unwrap());
    let states = sx.states(); let big = *sx.lsize.iter().max().unwrap();
    println!("G = {}, {} placements, {} free cells ({} + {}), ceilings {:?}: {} states, {} big codes in {} classes, {} small codes, largest layer {:.2} GB of values",
        sx.g, sx.np, sx.n, sx.nb, sx.ns, sx.caps, states, sx.nbig, sx.vcls.len(), sx.nsmall, (sx.np as u64 * big * 4) as f64 / 1e9);
    let mut pr: Vec<Vec<(usize, usize)>> = vec![Vec::new(); sx.hmax + 1]; let mut pv: Vec<(usize, f32)> = Vec::new();
    if let Some(pool) = probe { for (k, &b) in pool.iter().enumerate() { if let Some((p, _, _, bb, s)) = sx.norm(b) { let h = sx.hb[bb] as usize + sx.hs[s] as usize; let pre = sx.prefix(h);
        pr[h].push((p * sx.lsize[h] as usize + sx.rank(&pre, h, bb, s) as usize, k)); } } }
    let (mut v1, mut v2): (Vec<f32>, Vec<f32>) = (vec![], vec![]); let (mut pre1, mut pre2) = (sx.prefix(sx.hmax + 1), sx.prefix(sx.hmax + 2));
    let mut all = vec![Vec::new(); sx.hmax + 3]; let (mut last, mut done, mut dirs) = (0u64, 0u64, [0u64; 4]);
    let mut first = [Vec::new(), Vec::new()]; let old = std::env::var("TB2_OLD").is_ok(); let pt = pat(sx);
    for h in (0..=sx.hmax).rev() {
        let l = sx.lsize[h] as usize;
        let (v0, pol, pre) = if l == 0 { (vec![], vec![], sx.prefix(h)) } else if old { layer(sx, t, h, &v1, &v2, &pre1, &pre2, w) } else { layer2(sx, &pt, t, h, &v1, &v2, &pre1, &pre2, w) };
        if l > 0 {
            let e = pol.par_chunks(1 << 20).map(|c| { let mut x = [0u64; 4]; for &d in c { x[d as usize] += 1; } x }).reduce(|| [0u64; 4], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]);
            for q in 0..4 { dirs[q] += e[q]; }
            for &(i, k) in &pr[h] { pv.push((k, v0[i])); }
            if let Some(f) = &f { let mut packed = vec![0u8; (sx.np * l + 3) / 4];
                packed.par_chunks_mut(1 << 16).zip(pol.par_chunks(4 << 16)).for_each(|(bc, pc)| { for (i, &d) in pc.iter().enumerate() { bc[i / 4] |= d << (2 * (i & 3)); } });
                f.write_all_at(&packed, sx.poff[h]).unwrap(); }
            done += (sx.np * l) as u64; if keep { all[h] = v0.clone(); }
            if h == 1 || h == 2 { first[h - 1] = v0.clone(); }
        }
        v2 = std::mem::replace(&mut v1, v0); pre2 = std::mem::replace(&mut pre1, pre);
        let s = t0.elapsed().as_secs();
        if s >= last + 60 || h == 0 { last = s; println!("  half-sum {h} done, {:.1}% of the states, {s} s, {:.2e} states per second", 100.0 * done as f64 / states as f64, done as f64 / t0.elapsed().as_secs_f64()); }
    }
    // value from the empty region with one spawn, per placement
    let (p1, p2) = (sx.prefix(1), sx.prefix(2));
    for p in 0..sx.np { let mut sm = 0f64;
        for j in 0..sx.n { let (b1, s1, b2, s2) = if j < sx.nb { (sx.pwb[j], 0, 2 * sx.pwb[j], 0) } else { (0, sx.pws[j - sx.nb], 0, 2 * sx.pws[j - sx.nb]) };
            sm += 0.9 * first[0][p * sx.lsize[1] as usize + sx.rank(&p1, 1, b1, s1) as usize] as f64 + 0.1 * first[1][p * sx.lsize[2] as usize + sx.rank(&p2, 2, b2, s2) as usize] as f64; }
        println!("  placement {p}: value from the empty region with one spawn {:.5}", sm / sx.n as f64); }
    println!("solved in {} s, {:.2e} states per second | stored moves by direction {:?}{}", t0.elapsed().as_secs(), states as f64 / t0.elapsed().as_secs_f64(), dirs, out.map_or(String::new(), |o| format!(" | wrote {o}")));
    if let Some(pool) = probe { let mut v: Vec<f32> = pv.iter().map(|x| x.1).collect(); v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() { println!("probe: none of the {} boards lies in the frame", pool.len()); } else {
            let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize]; let mean = v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64;
            println!("probe: {} of {} boards lie in the frame | mean value {:.5} | 5% {:.4} 25% {:.4} median {:.4} 75% {:.4} 95% {:.4}", v.len(), pool.len(), mean, q(0.05), q(0.25), q(0.5), q(0.75), q(0.95)); } }
    all
}

/// the same value by a direct recursion on full boards (checks)
fn brute(sx: &Sx, t: &Tables, board: u64, w: f32, memo: &mut HashMap<u64, f32>) -> f32 {
    if let Some(&v) = memo.get(&board) { return v; }
    let mut best = 0f32;
    for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; }
        let val = match sx.place_of(a) { None => 0.0, Some(p2) => match sx.codes(p2, a) { None => sx.goal(a, w), Some(_) => {
            let (mut s, mut ne) = (0f64, 0); for &c in &sx.cells[p2] { if (a >> (4 * c)) & 15 == 0 { ne += 1;
                s += 0.9 * brute(sx, t, a | 1 << (4 * c), w, memo) as f64 + 0.1 * brute(sx, t, a | 2 << (4 * c), w, memo) as f64; } }
            if ne == 0 { 0.0 } else { (s / ne as f64) as f32 } } } };
        if val > best { best = val; } }
    memo.insert(board, best); best
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let probe: Option<Vec<u64>> = a.iter().position(|x| x == "--probe").map(|i| std::fs::read(&a[i + 1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    let sx = Sx::load(&a[2]); let t = Tables::new();
    match a[1].as_str() {
        "solve" => { solve(&sx, &t, Some(&a[3]), a[4].parse().unwrap(), probe.as_deref(), false); }
        "check" => { let w: f32 = a[3].parse().unwrap();
            let all = solve(&sx, &t, None, w, None, true);
            let (mut memo, mut worst, mut cnt, mut rng) = (HashMap::new(), 0f32, 0, 0x9E3779B97F4A7C15u64);
            let mut next = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
            for _ in 0..400 {
                // a random placement and a rather full region of large digits: the game from there is short
                let p = (next() % sx.np as u64) as usize; let (mut b, mut s) = (0usize, 0usize);
                for j in 0..sx.n { let top = sx.caps[j] as u64; let d = if next() % 5 == 0 { 0 } else { top - (next() % 3).min(top) } as usize;
                    if j < sx.nb { b += d * sx.pwb[j]; } else { s += d * sx.pws[j - sx.nb]; } }
                let h = sx.hb[b] as usize + sx.hs[s] as usize; let pre = sx.prefix(h);
                let x = all[h][p * sx.lsize[h] as usize + sx.rank(&pre, h, b, s) as usize]; let y = brute(&sx, &t, sx.board(p, b, s), w, &mut memo);
                let d = (x - y).abs(); if d > worst { worst = d; } cnt += 1; }
            println!("check: {cnt} random states, table against the direct recursion: largest difference {worst:.6}, {} boards in the recursion", memo.len()); }
        _ => panic!("tb2 solve|check"),
    }
}
