//! adist DUMP NET [EPOCHS] (networks agent 2026-11-24, round 4: afterstate ranking distillation of an exact mask table).
//! DUMP is a repr_rule RULE_DUMP file (16 bytes per advised state: board on the family frame, mask, legal, family, 0,
//! layer, empties); NET is f94 (8x6 file). Same split as pdist: train on layers with (h / PD_HSPLIT) % 2 == 0.
//! Score of move d: s(d) = beta * (r_d + f94(a_d)) / AD_SCALE + W(a_d), a_d the afterstate, r_d the merge score.
//! W is a learned n-tuple value of the afterstate: AD_TUPLES = "none", "rows" (17 4-tuples, no symmetry) or "8x6"
//! (f94's 8 6-tuple shapes over the 8 symmetries, one table per shape). Loss: softmax over legal moves, -log P(mask).
//! beta starts at 1 and W at 0, so epoch 0 is f94 greedy (r + V). Greedy miss = argmax s not in the mask. 1-ply miss
//! (on AD_ONE sampled test states, default 200000): Q(d) = beta r_d / AD_SCALE + mean over spawns (0.9 a 2, 0.1 a 4,
//! each empty cell) of max over d' of s(d') on the spawned board (0 for a dead board); it is printed for f94 alone
//! (epoch 0 weights) and for the fitted score. The dump's direction numbers are mapped to board::Tables by legality.
use g2048::{board::*, net::{syms, Net}};
use rayon::prelude::*;
fn tuples(kind: &str) -> (Vec<Vec<usize>>, bool) {
    let mut v: Vec<Vec<usize>> = Vec::new();
    match kind {
        "rows" => { for r in 0..4 { v.push((0..4).map(|c| 4 * r + c).collect()); } for c in 0..4 { v.push((0..4).map(|r| 4 * r + c).collect()); }
                    for r in 0..3 { for c in 0..3 { v.push(vec![4 * r + c, 4 * r + c + 1, 4 * r + c + 4, 4 * r + c + 5]); } } (v, false) }
        "8x6" => { for p in g2048::net::PATS_8X6 { v.push(p.chars().map(|ch| ch.to_digit(16).unwrap() as usize).collect()); } (v, true) }
        _ => (v, false) } }
#[inline] fn idx(b: u64, t: &[usize]) -> usize { let mut i = 0usize; for &c in t { i = (i << 4) | ((b >> (4 * c)) & 15) as usize; } i }
struct S { b: u64, m: u8, legal: u8, h: u16 }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ep: usize = a.get(3).map_or(3, |v| v.parse().unwrap());
    let raw = std::fs::read(&a[1]).unwrap();
    let st: Vec<S> = raw.chunks_exact(16).map(|c| S { b: u64::from_le_bytes(c[0..8].try_into().unwrap()), m: c[8], legal: c[9], h: u16::from_le_bytes([c[12], c[13]]) }).collect();
    drop(raw);
    let t = Tables::new();
    // direction map: P[d] = the Tables direction of the dump's direction d, chosen by legality on the first 2M states
    let perms: Vec<[usize; 4]> = { let mut v = Vec::new(); for x in 0..4 { for y in 0..4 { for z in 0..4 { for w in 0..4 { let p = [x, y, z, w]; let mut u = p.to_vec(); u.sort(); u.dedup(); if u.len() == 4 { v.push(p); } } } } } v };
    let nchk = st.len().min(2_000_000);
    let (pm, agree) = perms.iter().map(|p| (*p, st[..nchk].par_iter().filter(|s| (0..4).all(|d| ((s.legal >> d) & 1 == 1) == (t.mv(s.b, p[d]).0 != s.b))).count())).max_by_key(|x| x.1).unwrap();
    println!("adist | {} states; direction map {:?}: legality agrees on {:.4}% of {}", st.len(), pm, 100.0 * agree as f64 / nchk as f64, nchk);
    let hs: u16 = std::env::var("PD_HSPLIT").map_or(4, |v| v.parse().unwrap());
    let scale: f32 = std::env::var("AD_SCALE").map_or(1000.0, |v| v.parse().unwrap());
    // AD_NOF94=1: no f94 term (score = beta r / scale + W), the network is not loaded (a light job)
    let nof = std::env::var("AD_NOF94").map_or(false, |v| v == "1"); let net = if nof { None } else { Some(Net::load(&a[2], "8x6")) };
    let fv = |x: u64| -> f32 { net.as_ref().map_or(0.0, |n| n.v(x)) };
    let t0 = std::time::Instant::now();
    // features per state and move: (afterstate, (r + f94) / scale), afterstate 0 = illegal
    let ft: Vec<[(u64, f32); 4]> = st.par_iter().map(|s| { let mut f = [(0u64, 0f32); 4];
        for d in 0..4 { if (s.legal >> d) & 1 == 1 { let (x, r) = t.mv(s.b, pm[d]); f[d] = (x, (r as f32 + fv(x)) / scale); } } f }).collect();
    println!("adist | f94 {}: afterstate values in {:.0} s", if nof { "off" } else { "on" }, t0.elapsed().as_secs_f64());
    let (tr, te): (Vec<usize>, Vec<usize>) = (0..st.len()).partition(|&i| (st[i].h / hs) % 2 == 0);
    let kind = std::env::var("AD_TUPLES").unwrap_or("8x6".into()); let (ts, sym) = tuples(&kind);
    let mut w: Vec<Vec<f32>> = ts.iter().map(|tp| vec![0f32; 1usize << (4 * tp.len())]).collect();
    let nlk = ts.len() * if sym { 8 } else { 1 };
    println!("adist | {} train, {} test; tuples {} ({} lookups per board), weights {:.1} MB", tr.len(), te.len(), kind, nlk, w.iter().map(|x| x.len() * 4).sum::<usize>() as f64 / 1e6);
    let wv = |w: &Vec<Vec<f32>>, x: u64| -> f32 { if ts.is_empty() { return 0.0; } let mut v = 0f32;
        if sym { for y in syms(x) { for (k, tp) in ts.iter().enumerate() { v += w[k][idx(y, tp)]; } } } else { for (k, tp) in ts.iter().enumerate() { v += w[k][idx(x, tp)]; } } v };
    let miss = |w: &Vec<Vec<f32>>, beta: f32, ids: &[usize]| -> f64 { let n = ids.par_iter().filter(|&&i| { let s = &st[i]; let mut bd = 4; let mut bl = f32::MIN;
            for d in 0..4 { if (s.legal >> d) & 1 == 1 { let v = beta * ft[i][d].1 + wv(w, ft[i][d].0); if v > bl { bl = v; bd = d; } } } bd == 4 || (s.m >> bd) & 1 == 0 }).count(); 100.0 * n as f64 / ids.len() as f64 };
    let one = |w: &Vec<Vec<f32>>, beta: f32, ids: &[usize]| -> f64 { let n = ids.par_iter().filter(|&&i| { let s = &st[i]; let mut bd = 4; let mut bl = f64::MIN;
            for d in 0..4 { if (s.legal >> d) & 1 == 0 { continue; } let (x, r) = t.mv(s.b, pm[d]); let mut q = 0f64; let mut nw = 0f64;
                for c in 0..16 { if (x >> (4 * c)) & 15 != 0 { continue; }
                    for (tile, pr) in [(1u64, 0.9f64), (2, 0.1)] { let y = x | tile << (4 * c); let mut best = 0f32; let mut any = false;
                        for d2 in 0..4 { let (z, r2) = t.mv(y, d2); if z == y { continue; } let v = beta * (r2 as f32 + fv(z)) / scale + wv(w, z); if !any || v > best { best = v; any = true; } }
                        q += pr * best as f64; nw += pr; } }
                let v = beta as f64 * r as f64 / scale as f64 + if nw > 0.0 { q / nw } else { 0.0 }; if v > bl { bl = v; bd = d; } }
            bd == 4 || (s.m >> bd) & 1 == 0 }).count(); 100.0 * n as f64 / ids.len() as f64 };
    let none = std::env::var("AD_ONE").map_or(200_000, |v| v.parse().unwrap());
    let mut rng = 0x9E3779B97F4A7C15u64; let mut nx = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
    let mut sone: Vec<usize> = te.clone(); for i in (1..sone.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; sone.swap(i, j); } sone.truncate(none);
    let mut str_: Vec<usize> = tr.clone(); for i in (1..str_.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; str_.swap(i, j); } str_.truncate(1_000_000);
    let mut beta = 1f32;
    println!("adist | epoch 0 (f94 alone): greedy miss test {:.3}%, train sample {:.3}%", miss(&w, beta, &te), miss(&w, beta, &str_));
    if std::env::var("AD_ONE0").map_or(true, |v| v != "0") { println!("adist | epoch 0 (f94 alone): 1-ply miss on {} test states {:.3}%", sone.len(), one(&w, beta, &sone)); }
    let lr0: f32 = std::env::var("AD_LR").map_or(0.1, |v| v.parse().unwrap()); let lrb: f32 = std::env::var("AD_LRB").map_or(0.001, |v| v.parse().unwrap());
    let mut order = tr.clone();
    for e in 0..ep {
        for i in (1..order.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; order.swap(i, j); }
        let lr = lr0 / (1.0 + e as f32) / nlk as f32; let mut loss = 0f64;
        for &i in &order { let s = &st[i]; let mut l = [f32::MIN; 4]; let mut mx = f32::MIN;
            for d in 0..4 { if (s.legal >> d) & 1 == 1 { l[d] = beta * ft[i][d].1 + wv(&w, ft[i][d].0); mx = mx.max(l[d]); } }
            let mut p = [0f32; 4]; let mut z = 0f32; for d in 0..4 { if (s.legal >> d) & 1 == 1 { p[d] = (l[d] - mx).exp(); z += p[d]; } }
            for d in 0..4 { p[d] /= z; } let pmk: f32 = (0..4).filter(|&d| (s.m >> d) & 1 == 1).map(|d| p[d]).sum::<f32>().max(1e-12); loss -= (pmk as f64).ln();
            for d in 0..4 { if (s.legal >> d) & 1 == 0 { continue; } let q = if (s.m >> d) & 1 == 1 { p[d] / pmk } else { 0.0 }; let g = p[d] - q; if g == 0.0 { continue; }
                beta -= lrb * g * ft[i][d].1; let x = ft[i][d].0;
                if sym { for y in syms(x) { for (k, tp) in ts.iter().enumerate() { w[k][idx(y, tp)] -= lr * g; } } } else { for (k, tp) in ts.iter().enumerate() { w[k][idx(x, tp)] -= lr * g; } } } }
        println!("adist | epoch {}: loss {:.4}, beta {:.4}, greedy miss train sample {:.3}%, test {:.3}% ({:.0} s)", e + 1, loss / order.len() as f64, beta, miss(&w, beta, &str_), miss(&w, beta, &te), t0.elapsed().as_secs_f64());
    }
    println!("adist | final: greedy miss test {:.3}%, 1-ply miss on {} test states {:.3}%, beta {:.4}", miss(&w, beta, &te), sone.len(), one(&w, beta, &sone), beta);
    if let Ok(f) = std::env::var("AD_OUT") { let mut o: Vec<u8> = Vec::new(); o.extend_from_slice(&beta.to_le_bytes()); for x in &w { for v in x { o.extend_from_slice(&v.to_le_bytes()); } } std::fs::write(f, o).unwrap(); }
}
