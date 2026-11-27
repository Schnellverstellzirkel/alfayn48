//! envfwd: the probability-mass envelope of real play (journal 2026-11-13, MATH.md Proposition 135).
//! The small exact model says: keep the states that a near-optimal player visits with probability above t, solve
//! exactly inside, and the loss is the probability of leaving the set. This program measures how large that set is
//! on the real board, with the network as the guide.
//!   envfwd dump WEIGHTS TRACE STEP
//!       one line per STEP-th board of the traced games: tile sum, best 1-ply value, gap to the second move,
//!       1 if the game then reached the 32768
//!   envfwd run WEIGHTS POOL DELTA T [OUT|-] [CAP]
//!       forward pass from the boards of POOL (equal mass): in every state the mass is split equally among the
//!       moves whose 1-ply value (reward + network) is within DELTA of the best, then over the spawns by their
//!       probabilities. A state whose mass is below T when its layer is reached is dropped (its mass is the leak).
//!       Prints, per band of 256 of tile sum, the number of states kept and the mass alive, won, dead and leaked.
//!       With OUT: the kept boards and their masses (u64, f32) layer by layer. With CAP: at most CAP states per
//!       layer, the heaviest ones (the rest leaks).
//! Set G2048_LOADFROM to the smallest tile sum of the boards and the table rule of the network (G2048_SUMSPLIT, ...).
use g2048::{board::Tables, net::Net};
use rayon::prelude::*;
use std::io::Write;

fn max_exp(b: u64) -> u64 { (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap() }
fn tsum(b: u64) -> u64 { g2048::net::tile_sum(b) }

/// 1-ply values of the four moves (None = illegal), and the afterstates
fn moves(t: &Tables, net: &Net, b: u64) -> [Option<(u64, f32)>; 4] {
    let mut o = [None; 4];
    for d in 0..4 { let (a, r) = t.mv(b, d); if a != b { o[d] = Some((a, if max_exp(a) == 15 { f32::INFINITY } else { r as f32 + net.v(a) })); } }
    o
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let net = Net::load(&a[2], "8x6");
    let boards: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    if a[1] == "dump" {
        let step: usize = a[4].parse().unwrap(); let mut out = std::io::BufWriter::new(std::io::stdout());
        for g in boards.split(|&b| b == 0) { if g.is_empty() { continue; }
            let last = *g.last().unwrap(); let win = (0..4).any(|d| max_exp(t.mv(last, d).0) == 15) as u8;
            for &b in g.iter().step_by(step) { let m = moves(&t, &net, b);
                let mut v: Vec<f32> = m.iter().flatten().map(|x| x.1).filter(|x| x.is_finite()).collect(); v.sort_by(|p, q| q.partial_cmp(p).unwrap());
                if v.is_empty() { continue; }
                writeln!(out, "{} {} {} {}", tsum(b), v[0], if v.len() > 1 { v[0] - v[1] } else { -1.0 }, win).unwrap(); } }
        return;
    }
    let delta: f32 = a[4].parse().unwrap(); let thr: f32 = a[5].parse().unwrap();
    let mut fout = a.get(6).filter(|p| p.as_str() != "-").map(|p| std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(p).unwrap()));
    // optional cap on the number of states kept per layer (the heaviest ones stay)
    let cap: usize = a.get(7).map_or(usize::MAX, |x| x.parse::<f64>().unwrap() as usize);
    let s0 = boards.iter().map(|&b| tsum(b)).min().unwrap() as usize; let li = |s: u64| (s as usize - s0) / 2;
    // a layer is a list of (board, mass) with repeats; `squash` sorts it and adds the masses of equal boards
    fn squash(v: &mut Vec<(u64, f32)>) { v.par_sort_unstable_by_key(|x| x.0); let mut w = 0;
        for r in 0..v.len() { if w > 0 && v[w - 1].0 == v[r].0 { v[w - 1].1 += v[r].1; } else { v[w] = v[r]; w += 1; } } v.truncate(w); }
    let mut layers: Vec<Vec<(u64, f32)>> = Vec::new();
    for &b in &boards { let i = li(tsum(b)); while layers.len() <= i { layers.push(Vec::new()); } layers[i].push((b, 1.0 / boards.len() as f32)); }
    let (mut win, mut dead, mut leak, mut kept_all) = (0f64, 0f64, 0f64, 0u64); let t0 = std::time::Instant::now();
    let (mut band_states, mut band_kept_moves, mut band_max) = (0u64, 0f64, 0usize);
    // per band: sums over its layers of the effective number of states exp(entropy) and of the number of states
    // that hold 99% and 99.9% of the layer's kept mass
    let (mut band_eff, mut band_n99, mut band_n999, mut band_layers) = (0f64, 0f64, 0f64, 0u32);
    println!("{} start boards, tile sum from {}, kept moves within {} of the best, mass threshold {:e}, at most {} states per layer", boards.len(), s0, delta, thr, cap);
    println!("  tile sum   states kept   largest layer   moves kept   alive      won        dead       leaked     seconds   per layer: effective, 99%, 99.9%");
    let mut i = 0;
    while i < layers.len() {
        let mut cur = std::mem::take(&mut layers[i]); squash(&mut cur);
        let mut cut = thr;
        if cur.len() > cap { let mut m: Vec<f32> = cur.iter().map(|x| x.1).collect(); let k = m.len() - cap; m.select_nth_unstable_by(k, |p, q| p.partial_cmp(q).unwrap()); cut = cut.max(m[k]); }
        leak += cur.iter().filter(|x| x.1 < cut).map(|x| x.1 as f64).sum::<f64>(); cur.retain(|x| x.1 >= cut);
        kept_all += cur.len() as u64; band_states += cur.len() as u64; band_max = band_max.max(cur.len());
        if !cur.is_empty() { let mut m: Vec<f32> = cur.iter().map(|x| x.1).collect(); m.par_sort_unstable_by(|p, q| q.partial_cmp(p).unwrap());
            let tot: f64 = m.iter().map(|&x| x as f64).sum(); let (mut h, mut acc, mut n99, mut n999) = (0f64, 0f64, 0usize, 0usize);
            for (k, &x) in m.iter().enumerate() { let q = x as f64 / tot; if q > 0.0 { h -= q * q.ln(); } acc += q;
                if n99 == 0 && acc >= 0.99 { n99 = k + 1; } if n999 == 0 && acc >= 0.999 { n999 = k + 1; } }
            band_eff += h.exp(); band_n99 += n99 as f64; band_n999 += if n999 == 0 { m.len() } else { n999 } as f64; band_layers += 1; }
        if let Some(f) = &mut fout { f.write_all(&(i as u32).to_le_bytes()).unwrap(); f.write_all(&(cur.len() as u32).to_le_bytes()).unwrap();
            for &(b, m) in &cur { f.write_all(&b.to_le_bytes()).unwrap(); f.write_all(&m.to_le_bytes()).unwrap(); } }
        while layers.len() <= i + 2 { layers.push(Vec::new()); }
        // in chunks, so that the successor lists never hold more than a few hundred MB before they are squashed
        for chunk in cur.chunks(1 << 18) {
            let res: Vec<(f64, f64, u32, Vec<(u64, f32)>, Vec<(u64, f32)>)> = chunk.par_chunks(1 << 12).map(|part| {
                let (mut w, mut d, mut k, mut n1, mut n2) = (0f64, 0f64, 0u32, Vec::new(), Vec::new());
                for &(b, m) in part { let mv = moves(&t, &net, b); let best = mv.iter().flatten().map(|x| x.1).fold(f32::NEG_INFINITY, f32::max);
                    if best == f32::NEG_INFINITY { d += m as f64; continue; }
                    if best == f32::INFINITY { w += m as f64; k += 1; continue; }
                    let kept: Vec<u64> = mv.iter().flatten().filter(|x| x.1 >= best - delta).map(|x| x.0).collect(); let share = m / kept.len() as f32; k += kept.len() as u32;
                    for &af in &kept { let ne = (0..16).filter(|c| (af >> (4 * c)) & 15 == 0).count() as f32;
                        for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; }
                            n1.push((af | 1 << (4 * c), share * 0.9 / ne)); n2.push((af | 2 << (4 * c), share * 0.1 / ne)); } } }
                (w, d, k, n1, n2) }).collect();
            for (w, d, k, n1, n2) in res { win += w; dead += d; band_kept_moves += k as f64; layers[i + 1].extend(n1); layers[i + 2].extend(n2); }
            for j in [i + 1, i + 2] { if layers[j].len() > 32 << 20 { squash(&mut layers[j]); } }
        }
        let s = s0 + 2 * i;
        if s % 256 == 254 || i + 1 == layers.len() {
            let alive: f64 = layers[i + 1..].iter().map(|l| l.iter().map(|x| x.1 as f64).sum::<f64>()).sum();
            let bl = band_layers.max(1) as f64;
            println!("  {:8}   {:11}   {:13}   {:10.3}   {:.6}   {:.6}   {:.6}   {:.6}   {:.0}   {:.0} {:.0} {:.0}", s + 2, band_states, band_max, band_kept_moves / band_states.max(1) as f64, alive, win, dead, leak, t0.elapsed().as_secs_f64(), band_eff / bl, band_n99 / bl, band_n999 / bl);
            band_states = 0; band_kept_moves = 0.0; band_max = 0; band_eff = 0.0; band_n99 = 0.0; band_n999 = 0.0; band_layers = 0; }
        if alive_empty(&layers, i) { break; }
        i += 1;
    }
    println!("total: {} states kept | won {:.6} dead {:.6} leaked {:.6} (sum {:.6}) | {:.0} s", kept_all, win, dead, leak, win + dead + leak, t0.elapsed().as_secs_f64());
}
fn alive_empty(layers: &[Vec<(u64, f32)>], i: usize) -> bool { layers[i + 1..].iter().all(|l| l.is_empty()) }
