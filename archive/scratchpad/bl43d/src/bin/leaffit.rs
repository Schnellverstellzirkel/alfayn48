//! leaffit DUMP LEAF_OUT [EPOCHS] (networks agent 2026-11-24): an n-tuple state value fitted on Lean's exact no-gap
//! values (minitail MINI_DUMP at G=5), written as a MINI_LEAF file for the leaves below the reach cut.
//! DUMP records, 31 bytes little-endian: u8 placement p (cell c = 7, 6, 5, 4 holds the 32), u16 layer, u32 code x, f32 v,
//! 4 f32 q, f32 reach. Board: cells 0..3 = exponents 9 8 7 6, cell c = 5, the 11 free cells in increasing index hold
//! e_j with x = sum e_j 5^j. No gap = every level 1..4 is among the free tiles.
//! Split (LF_SPLIT): "kept" (default) trains on the kept set only, the no-gap states taken by reach until they hold
//! LF_MASS (0.99) of the no-gap reach mass, as MINI_GAPFB=prune keeps them, so the leaf is judged out of sample;
//! "all" trains on every no-gap state. Value = sigmoid(placement bias + sum of tuple weights), base-10 cells, fixed
//! frame (no symmetry); LF_TUPLES = "rows" (17 4-tuples) or "r6" (those plus f94's 8 6-tuple shapes). Loss: squared
//! error on v. Prints the error on the kept set and below the cut (reached, and unreached), then writes LEAF_OUT:
//! 4 * 5^11 f32 values, indexed p * 5^11 + x (gap entries hold the network's value too; they are never read).
use rayon::prelude::*;
use g2048::board::Tables;
// LF_NEAR=k (2026-11-24, coordinator): the network value only on the states within k steps (a move and a spawn) of a
// kept state, NaN elsewhere, so that minitail reads the bag there (MINI_LEAF NaN fallback). The error on that set is printed.
fn enc(b: u64) -> Option<usize> {
    let e = |i: usize| ((b >> (4 * i)) & 15) as usize;
    if e(0) != 9 || e(1) != 8 || e(2) != 7 || e(3) != 6 { return None; }
    let p = [7usize, 6, 5, 4].iter().position(|&c| e(c) == 5)?; let c = [7usize, 6, 5, 4][p];
    let mut x = 0usize; let mut m = 1usize;
    for i in 4..16 { if i == c { continue; } let v = e(i); if v > 4 { return None; } x += v * m; m *= 5; }
    Some(p * N11 + x) }
const N11: usize = 48_828_125;
fn board(p: usize, x: usize) -> ([u8; 16], bool) {
    let c = [7usize, 6, 5, 4][p]; let mut b = [0u8; 16]; b[0] = 9; b[1] = 8; b[2] = 7; b[3] = 6; b[c] = 5;
    let mut y = x; let mut seen = [false; 5];
    for i in 4..16 { if i == c { continue; } let e = (y % 5) as u8; y /= 5; b[i] = e; seen[e as usize] = true; }
    (b, (1..5).all(|l| seen[l])) }
fn tuples(kind: &str) -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = Vec::new();
    for r in 0..4 { v.push((0..4).map(|c| 4 * r + c).collect()); } for c in 0..4 { v.push((0..4).map(|r| 4 * r + c).collect()); }
    for r in 0..3 { for c in 0..3 { v.push(vec![4 * r + c, 4 * r + c + 1, 4 * r + c + 4, 4 * r + c + 5]); } }
    if kind == "r6" { for p in g2048::net::PATS_8X6 { v.push(p.chars().map(|ch| ch.to_digit(16).unwrap() as usize).collect()); } }
    v }
#[inline] fn idx(b: &[u8; 16], t: &[usize]) -> usize { t.iter().fold(0, |i, &c| i * 10 + b[c] as usize) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ep: usize = a.get(3).map_or(8, |v| v.parse().unwrap());
    let mass: f64 = std::env::var("LF_MASS").map_or(0.99, |v| v.parse().unwrap()); let split = std::env::var("LF_SPLIT").unwrap_or("kept".into());
    let kind = std::env::var("LF_TUPLES").unwrap_or("r6".into()); let ts = tuples(&kind);
    // one streaming pass: keep (global index, v, reach) of the no-gap states
    use std::io::Read; let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[1]).unwrap());
    let mut ng: Vec<(u32, f32, f32)> = Vec::new(); let mut rec = [0u8; 31]; let mut n = 0u64;
    while f.read_exact(&mut rec).is_ok() { n += 1;
        let p = rec[0] as usize; let x = u32::from_le_bytes(rec[3..7].try_into().unwrap()) as usize;
        let v = f32::from_le_bytes(rec[7..11].try_into().unwrap()); let r = f32::from_le_bytes(rec[27..31].try_into().unwrap());
        if board(p, x).1 { ng.push(((p * N11 + x) as u32, v, r)); } }
    let tot: f64 = ng.iter().map(|z| z.2 as f64).sum();
    let mut ord: Vec<usize> = (0..ng.len()).filter(|&i| ng[i].2 > 0.0).collect(); ord.sort_by(|&i, &j| ng[j].2.partial_cmp(&ng[i].2).unwrap());
    let mut kept = vec![false; ng.len()]; let mut acc = 0f64; let mut nk = 0usize; let mut cut = 0f32;
    for &i in &ord { if acc >= mass * tot { break; } kept[i] = true; acc += ng[i].2 as f64; nk += 1; cut = ng[i].2; }
    println!("leaffit | {} records, {} no-gap ({} reached), reach mass {:.6}; kept {} (reach >= {:.6e}, mass {:.4}); split {}, tuples {} ({})", n, ng.len(), ord.len(), tot, nk, cut, acc / tot, split, kind, ts.len());
    let tr: Vec<u32> = (0..ng.len() as u32).filter(|&i| split == "all" || kept[i as usize]).collect();
    let mut w: Vec<Vec<f32>> = ts.iter().map(|t| vec![0f32; 10usize.pow(t.len() as u32)]).collect(); let mut pb = [0f32; 4];
    let val = |w: &Vec<Vec<f32>>, pb: &[f32; 4], gi: usize| -> f32 { let (p, x) = (gi / N11, gi % N11); let (b, _) = board(p, x);
        let s: f32 = pb[p] + ts.iter().enumerate().map(|(k, t)| w[k][idx(&b, t)]).sum::<f32>(); 1.0 / (1.0 + (-s).exp()) };
    let report = |w: &Vec<Vec<f32>>, pb: &[f32; 4], tag: &str| {
        let r: Vec<(f64, f64, f64, f64, f64, f64, f64)> = ng.par_chunks(1 << 16).enumerate().map(|(ci, ch)| { let mut o = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
            for (k, z) in ch.iter().enumerate() { let i = ci * (1 << 16) + k; let e = (val(w, pb, z.0 as usize) - z.1) as f64; let e2 = e * e;
                if kept[i] { o.0 += e2; o.1 += 1.0; } else if z.2 > 0.0 { o.2 += e2 * z.2 as f64; o.3 += z.2 as f64; o.4 += e.abs() * z.2 as f64; } else { o.5 += e2; o.6 += 1.0; } } o })
            .collect(); let s = r.iter().fold((0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3, a.4 + b.4, a.5 + b.5, a.6 + b.6));
        println!("leaffit | {}: rms error kept {:.5}; below the cut, reached (reach-weighted) rms {:.5}, mean |e| {:.5}; unreached rms {:.5} ({} states)", tag, (s.0 / s.1).sqrt(), (s.2 / s.3).sqrt(), s.4 / s.3, (s.5 / s.6.max(1.0)).sqrt(), s.6); };
    let lr0: f32 = std::env::var("LF_LR").map_or(0.5, |v| v.parse().unwrap()); let nl = ts.len() as f32 + 1.0;
    let mut order = tr; let mut rng = 0x9E3779B97F4A7C15u64;
    for e in 0..ep {
        for i in (1..order.len()).rev() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let j = (rng % (i as u64 + 1)) as usize; order.swap(i, j); }
        let lr = lr0 / (1.0 + 0.5 * e as f32) / nl; let mut se = 0f64;
        for &i in &order { let z = ng[i as usize]; let gi = z.0 as usize; let (p, x) = (gi / N11, gi % N11); let (b, _) = board(p, x);
            let s: f32 = pb[p] + ts.iter().enumerate().map(|(k, t)| w[k][idx(&b, t)]).sum::<f32>(); let y = 1.0 / (1.0 + (-s).exp());
            let g = (y - z.1) * y * (1.0 - y); se += ((y - z.1) as f64).powi(2);
            pb[p] -= lr * g; for (k, t) in ts.iter().enumerate() { w[k][idx(&b, t)] -= lr * g; } }
        println!("leaffit | epoch {}: train rms {:.5}", e + 1, (se / order.len() as f64).sqrt());
    }
    report(&w, &pb, "final");
    let near: Option<Vec<bool>> = std::env::var("LF_NEAR").ok().map(|k| { let k: usize = k.parse().unwrap(); let t = Tables::new();
        let mut mark = vec![false; 4 * N11]; let mut front: Vec<usize> = (0..ng.len()).filter(|&i| kept[i]).map(|i| ng[i].0 as usize).collect();
        for &g in &front { mark[g] = true; }
        for step in 0..k {
            let mut nf = Vec::new();
            for big in front.chunks(1 << 18) {
            let kids: Vec<usize> = big.par_chunks(1 << 12).flat_map_iter(|ch| { let mut o = Vec::new();
                for &g in ch { let (bb, _) = board(g / N11, g % N11); let b: u64 = (0..16).map(|i| (bb[i] as u64) << (4 * i)).sum();
                    for d in 0..4 { let (a, _) = t.mv(b, d); if a == b { continue; }
                        for c in 0..16 { if (a >> (4 * c)) & 15 != 0 { continue; } for tile in [1u64, 2] { if let Some(gi) = enc(a | tile << (4 * c)) { o.push(gi); } } } } } o }).collect();
            for gi in kids { if !mark[gi] { mark[gi] = true; nf.push(gi); } } }
            println!("leaffit | near step {}: {} new states", step + 1, nf.len()); front = nf; }
        // error on the near set: no-gap states, not kept
        let (mut se, mut n, mut sr, mut wr, mut nr) = (0f64, 0f64, 0f64, 0f64, 0f64);
        for (i, z) in ng.iter().enumerate() { if kept[i] || !mark[z.0 as usize] { continue; } let e = (val(&w, &pb, z.0 as usize) - z.1) as f64; se += e * e; n += 1.0; if z.2 > 0.0 { sr += e * e * z.2 as f64; wr += z.2 as f64; nr += 1.0; } }
        println!("leaffit | near {}: {} no-gap states not kept, rms {:.5}; of them reached {} (reach-weighted rms {:.5})", k, n, (se / n.max(1.0)).sqrt(), nr, (sr / wr.max(1e-30)).sqrt());
        mark });
    { use std::io::Write; let mut o = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(&a[2]).unwrap()); let step = 1usize << 22;
      for s0 in (0..4 * N11).step_by(step) { let ch: Vec<f32> = (s0..(s0 + step).min(4 * N11)).into_par_iter().map(|gi| if near.as_ref().map_or(true, |m| m[gi]) { val(&w, &pb, gi) } else { f32::NAN }).collect();
        for v in &ch { o.write_all(&v.to_le_bytes()).unwrap(); } } }
    println!("leaffit | wrote {} ({} values); weights {:.1} MB", a[2], 4 * N11, w.iter().map(|x| x.len() * 4).sum::<usize>() as f64 / 1e6);
}
