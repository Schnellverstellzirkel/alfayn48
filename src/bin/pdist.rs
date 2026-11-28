//! pdist DUMP [EPOCHS] (networks agent 2026-11-24, round 4: distil an exact mask table's moves into a small policy).
//! DUMP is a repr_rule RULE_DUMP file: 16 bytes per advised state (board on the family frame u64, mask u8, legal u8, family u8,
//! 0, layer u16, empties u16). Train on layers h with (h / PD_HSPLIT) % 2 == 0, test on the others (default PD_HSPLIT 4, so
//! with a dump of HSTEP 4 the layers alternate). The policy is an n-tuple network with 4 logits per weight: logit(d) = family
//! bias(d) + sum over tuples of W_t[index_t(board)][d]; illegal moves are left out of the softmax. Loss: -log P(move in mask).
//! Tuples: PD_TUPLES = "rows" (the 17 4-tuples: rows, columns, 2x2 squares), "rows5" (those plus 12 5-tuples: each row with the
//! cell under its two ends, each column with the cell beside its two ends), "rows6" (the 17 plus 8 6-tuples: 2x3 rectangles).
//! "key" (2026-11-24, after Lean 9.95 and A's K12 test on uni8q): the 17 plus row 1 cell by cell joined with the counts of
//! row 3, and row 2 cell by cell joined with the counts of row 3 (cells on 9 symbols: 0 to 7 as they are, 8 for 256 and up;
//! the counts of row 3 are its multiset, 495 classes). "key8" adds the joint of rows 1 and 2 cell by cell on 9 symbols
//! (9^8 entries, 689 MB): the K12 key itself minus the counts, which the two joins carry.
//! Prints per epoch the miss rate (argmax not in the mask) on train and test, and at the end the size of the weights and the
//! exceptions per million advised states. PD_OUT=file writes the weights (f32).
use rayon::prelude::*;
fn tuples(kind: &str) -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = Vec::new();
    for r in 0..4 { v.push((0..4).map(|c| 4 * r + c).collect()); }
    for c in 0..4 { v.push((0..4).map(|r| 4 * r + c).collect()); }
    for r in 0..3 { for c in 0..3 { v.push(vec![4 * r + c, 4 * r + c + 1, 4 * r + c + 4, 4 * r + c + 5]); } }
    if kind == "rows5" {
        for r in 0..4 { let nr = if r < 3 { r + 1 } else { r - 1 }; let mut a: Vec<usize> = (0..4).map(|c| 4 * r + c).collect(); a.push(4 * nr); v.push(a.clone()); a.pop(); a.push(4 * nr + 3); v.push(a); }
        for c in 0..2 { let _ = c; }
        for c in [0usize, 3] { let nc = if c == 0 { 1 } else { 2 }; let mut a: Vec<usize> = (0..4).map(|r| 4 * r + c).collect(); a.push(nc); v.push(a.clone()); a.pop(); a.push(12 + nc); v.push(a); }
    }
    if kind == "rows6" {
        for r in 0..3 { for c in 0..2 { v.push(vec![4 * r + c, 4 * r + c + 1, 4 * r + c + 2, 4 * r + c + 4, 4 * r + c + 5, 4 * r + c + 6]); } }
        for r in 0..2 { v.push(vec![4 * r, 4 * r + 4, 4 * r + 8, 4 * r + 1, 4 * r + 5, 4 * r + 9]); }
    }
    v }
#[inline] fn idx(b: u64, t: &[usize]) -> usize { let mut i = 0usize; for &c in t { i = (i << 4) | ((b >> (4 * c)) & 15) as usize; } i }
#[inline] fn sym(b: u64, c: usize) -> usize { let e = ((b >> (4 * c)) & 15) as usize; if e >= 8 { 8 } else { e } }
#[inline] fn row9(b: u64, r: usize) -> usize { (0..4).fold(0, |i, c| i * 9 + sym(b, 4 * r + c)) }
// Coded features (key sets): 0 = row 1 x counts of row 3, 1 = row 2 x counts of row 3, 2 = rows 1 and 2 joint.
fn csize(k: u8) -> usize { if k < 2 { 6561 * 495 } else { 6561 * 6561 } }
#[inline] fn cidx(b: u64, k: u8, rk: &[u16]) -> usize {
    if k == 2 { return row9(b, 1) * 6561 + row9(b, 2); }
    let mut v = [sym(b, 12), sym(b, 13), sym(b, 14), sym(b, 15)]; v.sort_unstable();
    row9(b, 1 + k as usize) * 495 + rk[v.iter().fold(0, |i, &x| i * 9 + x)] as usize }
struct S { b: u64, m: u8, legal: u8, fam: u8, h: u16, e: u16 }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ep: usize = a.get(2).map_or(4, |v| v.parse().unwrap());
    let raw = std::fs::read(&a[1]).unwrap();
    let st: Vec<S> = raw.chunks_exact(16).map(|c| S { b: u64::from_le_bytes(c[0..8].try_into().unwrap()), m: c[8], legal: c[9], fam: c[10], h: u16::from_le_bytes([c[12], c[13]]), e: u16::from_le_bytes([c[14], c[15]]) }).collect();
    let hs: u16 = std::env::var("PD_HSPLIT").map_or(4, |v| v.parse().unwrap());
    let (tr, te): (Vec<&S>, Vec<&S>) = st.iter().partition(|s| (s.h / hs) % 2 == 0);
    let kind = std::env::var("PD_TUPLES").unwrap_or("rows".into()); let ts = tuples(&kind);
    let nf = st.iter().map(|s| s.fam as usize).max().unwrap_or(0) + 1;
    let cs: Vec<u8> = match kind.as_str() { "key" => vec![0, 1], "key8" => vec![0, 1, 2], _ => vec![] };
    let mut rk = vec![0u16; 6561]; { let mut n = 0u16; for i in 0..6561usize { let d = [i / 729, i / 81 % 9, i / 9 % 9, i % 9]; if d[0] <= d[1] && d[1] <= d[2] && d[2] <= d[3] { rk[i] = n; n += 1; } } assert_eq!(n, 495); }
    let nt = ts.len();
    let mut w: Vec<Vec<f32>> = ts.iter().map(|t| vec![0f32; (1usize << (4 * t.len())) * 4]).chain(cs.iter().map(|&k| vec![0f32; csize(k) * 4])).collect();
    let mut fb = vec![0f32; nf * 4];
    if let Ok(f) = std::env::var("PD_IN") { let r = std::fs::read(f).unwrap(); let mut o = 0usize;
        for x in w.iter_mut().chain(std::iter::once(&mut fb)) { for v in x.iter_mut() { *v = f32::from_le_bytes(r[o..o + 4].try_into().unwrap()); o += 4; } } assert_eq!(o, r.len()); }
    let nbytes: usize = w.iter().map(|x| x.len() * 4).sum::<usize>() + fb.len() * 4;
    println!("pdist | {} states ({} train, {} test), {} families, tuples {} ({} of them, {} coded), weights {:.1} MB", st.len(), tr.len(), te.len(), nf, kind, ts.len(), cs.len(), nbytes as f64 / 1e6);
    let lr0: f32 = std::env::var("PD_LR").map_or(0.05, |v| v.parse().unwrap());
    let nlk = (nt + cs.len() + 1) as f32;
    let logits = |w: &Vec<Vec<f32>>, fb: &Vec<f32>, s: &S, ix: &mut Vec<usize>| -> [f32; 4] { let mut l = [0f32; 4];
        for d in 0..4 { l[d] = fb[s.fam as usize * 4 + d]; }
        ix.clear(); for (ti, t) in ts.iter().enumerate() { let i = idx(s.b, t); ix.push(i); let ww = &w[ti][i * 4..i * 4 + 4]; for d in 0..4 { l[d] += ww[d]; } }
        for (ci, &k) in cs.iter().enumerate() { let i = cidx(s.b, k, &rk); ix.push(i); let ww = &w[nt + ci][i * 4..i * 4 + 4]; for d in 0..4 { l[d] += ww[d]; } } l };
    let miss = |w: &Vec<Vec<f32>>, fb: &Vec<f32>, v: &Vec<&S>| -> (u64, u64) {
        v.par_chunks(1 << 16).map(|ch| { let mut ix = Vec::new(); let mut n = 0u64;
            for s in ch { let l = logits(w, fb, s, &mut ix); let mut bd = 4; let mut bl = f32::MIN; for d in 0..4 { if s.legal >> d & 1 == 1 && l[d] > bl { bl = l[d]; bd = d; } }
                if bd == 4 || s.m >> bd & 1 == 0 { n += 1; } } (n, ch.len() as u64) }).reduce(|| (0, 0), |x, y| (x.0 + y.0, x.1 + y.1)) };
    let mut order: Vec<usize> = (0..tr.len()).collect(); let mut rng = 0x9E3779B97F4A7C15u64;
    let mut ix = Vec::new();
    for e in 0..ep {
        for i in (1..order.len()).rev() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let j = (rng % (i as u64 + 1)) as usize; order.swap(i, j); }
        let lr = lr0 / (1.0 + e as f32) / nlk; let mut loss = 0f64;
        for &k in &order { let s = tr[k]; let l = logits(&w, &fb, s, &mut ix);
            let mx = (0..4).filter(|&d| s.legal >> d & 1 == 1).map(|d| l[d]).fold(f32::MIN, f32::max);
            let mut p = [0f32; 4]; let mut z = 0f32; for d in 0..4 { if s.legal >> d & 1 == 1 { p[d] = (l[d] - mx).exp(); z += p[d]; } }
            for d in 0..4 { p[d] /= z; } let pm: f32 = (0..4).filter(|&d| s.m >> d & 1 == 1).map(|d| p[d]).sum::<f32>().max(1e-12);
            loss -= (pm as f64).ln();
            let mut g = [0f32; 4]; for d in 0..4 { if s.legal >> d & 1 == 1 { let q = if s.m >> d & 1 == 1 { p[d] / pm } else { 0.0 }; g[d] = p[d] - q; } }
            for d in 0..4 { fb[s.fam as usize * 4 + d] -= lr * g[d]; }
            for (ti, &i) in ix.iter().enumerate() { let ww = &mut w[ti][i * 4..i * 4 + 4]; for d in 0..4 { ww[d] -= lr * g[d]; } } }
        let (mtr, ntr) = miss(&w, &fb, &tr); let (mte, nte) = miss(&w, &fb, &te);
        println!("pdist | epoch {}: loss {:.4}, miss train {:.3}%, test {:.3}% ({} of {})", e + 1, loss / tr.len() as f64, 100.0 * mtr as f64 / ntr as f64, 100.0 * mte as f64 / nte as f64, mte, nte);
    }
    let (mte, nte) = miss(&w, &fb, &te);
    println!("pdist | final: test miss {:.3}% = {:.0} exceptions per million advised states; weights {:.1} MB", 100.0 * mte as f64 / nte as f64, 1e6 * mte as f64 / nte as f64, nbytes as f64 / 1e6);
    // Breakdown of the test misses (2026-11-24, coordinator): by family, by empty cells, by mask width; PD_MISSOUT=file
    // writes the missed test states (16-byte dump records plus the played move as byte 11) for a later exact-loss score.
    { let mut byf = vec![(0u64, 0u64); nf]; let mut bye = vec![(0u64, 0u64); 17]; let mut byw = vec![(0u64, 0u64); 5]; let mut mo: Vec<u8> = Vec::new();
      for s in &te { let l = logits(&w, &fb, s, &mut ix); let mut bd = 4; let mut bl = f32::MIN; for d in 0..4 { if s.legal >> d & 1 == 1 && l[d] > bl { bl = l[d]; bd = d; } }
        let ms = bd == 4 || s.m >> bd & 1 == 0; let e = (s.e as usize).min(16); let wd = s.m.count_ones() as usize;
        for (t, k) in [(&mut byf, s.fam as usize), (&mut bye, e), (&mut byw, wd)] { t[k].1 += 1; if ms { t[k].0 += 1; } }
        if ms { mo.extend_from_slice(&s.b.to_le_bytes()); mo.extend_from_slice(&[s.m, s.legal, s.fam, bd as u8]); mo.extend_from_slice(&s.h.to_le_bytes()); mo.extend_from_slice(&s.e.to_le_bytes()); } }
      for (name, t) in [("family", &byf), ("empties", &bye), ("mask width", &byw)] { for (k, &(m, n)) in t.iter().enumerate() { if n > 0 { println!("pdist | by {} {}: {} test states ({:.2}%), miss {:.3}%", name, k, n, 100.0 * n as f64 / nte as f64, 100.0 * m as f64 / n as f64); } } }
      if let Ok(f) = std::env::var("PD_MISSOUT") { std::fs::write(f, mo).unwrap(); } }
    if let Ok(f) = std::env::var("PD_OUT") { let mut o: Vec<u8> = Vec::new(); for x in w.iter().chain(std::iter::once(&fb)) { for v in x { o.extend_from_slice(&v.to_le_bytes()); } } std::fs::write(f, o).unwrap(); }
}
