//! polstat: measurements on the best-move table of a frame with ceilings (src/sx.rs), made before a compact storage
//! is designed: reachable states, ties and gaps, entropy of the move, a small predictor, files for compressors.
//!   polstat SPEC W OUTDIR
//! Pass 1 solves the frame like tb2 (values of the 4 moves of every state) and keeps 16 bits per state:
//!   bits 0..8 the level of each move (0 = within 1e-6 of the best, 1 = within 0.01, 2 = within 0.05, 3 = worse or
//!   illegal), bits 8..12 the moves of value > 0, bits 12..14 the class of the gap between the best and the second
//!   move (0 = below 1e-4, 1 = below 1e-3, 2 = below 1e-2, 3 = above), bits 14..16 the move of the solver.
//! Pass 2 is the forward closure from the empty region with one spawn, 5 closures in one byte per state.
//! Pass 3 counts (M1 to M3), samples states (M4) and writes the 2-bit files (M5, M6).
//! Environment: POLSTAT_CHECK=1 compares every state with sx.eval, POLSTAT_NOFILES=1 skips the 2-bit files.
use g2048::{board::{count_empty, Tables}, sx::Sx};
use rayon::prelude::*;
use std::io::Write;
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

struct Ptr<T>(*mut T);
unsafe impl<T> Sync for Ptr<T> {}
unsafe impl<T> Send for Ptr<T> {}

/// closures: all legal moves, tied best moves, the move of the solver only, moves within 0.01, moves within 0.05
const CA: u8 = 1; const CB: u8 = 2; const CS: u8 = 4; const CC: u8 = 8; const CD: u8 = 16;
const DIRS: [&str; 4] = ["left", "right", "up", "down"];

#[inline(always)] fn pack(v: [f32; 4]) -> (f32, u16) {
    let (mut best, mut bd) = (-1f32, 0usize); for d in 0..4 { if v[d] > best { best = v[d]; bd = d; } }
    let mut sec = -1f32; for d in 0..4 { if d != bd && v[d] > sec { sec = v[d]; } }
    let gap = if sec < 0.0 { 3 } else { let g = best - sec; if g < 1e-4 { 0 } else if g < 1e-3 { 1 } else if g < 1e-2 { 2 } else { 3 } };
    let mut x = 0u16;
    for d in 0..4 { let lvl = if v[d] < 0.0 { 3 } else { let g = best - v[d]; if g <= 1e-6 { 0 } else if g <= 0.01 { 1 } else if g <= 0.05 { 2 } else { 3 } };
        x |= (lvl as u16) << (2 * d); if v[d] > 0.0 { x |= 1 << (8 + d); } }
    (best.max(0.0), x | (gap as u16) << 12 | (bd as u16) << 14)
}
#[inline(always)] fn lvl(x: u16, d: usize) -> u16 { (x >> (2 * d)) & 3 }
#[inline(always)] fn bestmask(x: u16) -> usize { let mut m = 0; for d in 0..4 { if lvl(x, d) == 0 { m |= 1 << d; } } m }

/// work items of a layer: (placement, class, range of big codes of the class)
fn items(sx: &Sx, h: usize) -> Vec<(usize, usize, usize, usize)> {
    let mut it = Vec::new();
    for p in 0..sx.np { for c in 0..sx.vcls.len() { let v = sx.vcls[c]; if v > h || h - v > sx.rs || sx.cnts[h - v] == 0 { continue; }
        let nbc = sx.offb[c + 1] - sx.offb[c]; let step = ((1usize << 16) / sx.cnts[h - v] as usize).max(1);
        let mut i = 0; while i < nbc { it.push((p, c, i, (i + step).min(nbc))); i += step; } } }
    it
}
/// the states of an item: f(index in the layer, board)
#[inline(always)] fn each(sx: &Sx, h: usize, l: usize, pre: &[u64], it: (usize, usize, usize, usize), mut f: impl FnMut(usize, u64)) {
    let (p, c, i0, i1) = it; let r = h - sx.vcls[c]; let cs = sx.cnts[r] as usize; let small = &sx.lss[sx.offs[r]..sx.offs[r + 1]]; let sb = &sx.sboard[p];
    for bi in i0..i1 { let b = sx.lbs[sx.offb[c] + bi] as usize; let fb = sx.fixed[p] | sx.bboard[p][b]; let start = p * l + pre[c] as usize + bi * cs;
        for (k, &s) in small.iter().enumerate() { f(start + k, fb | sb[s as usize]); } }
}

/// one layer: values and the 16 bits of each state, from the two next layers (tb2::layer with the 4 values)
fn layer(sx: &Sx, t: &Tables, h: usize, v1: &[f32], v2: &[f32], pre1: &[u64], pre2: &[u64], w: f32) -> (Vec<f32>, Vec<u16>, Vec<u64>) {
    let l = sx.lsize[h] as usize; let pre = sx.prefix(h);
    let mut v0 = vec![0f32; sx.np * l]; let mut x0 = vec![0u16; sx.np * l];
    let (pv, px) = (Ptr(v0.as_mut_ptr()), Ptr(x0.as_mut_ptr())); let check = std::env::var("POLSTAT_CHECK").is_ok(); let bad = std::sync::atomic::AtomicU64::new(0);
    items(sx, h).par_iter().for_each(|&it| { let (pv, px) = (&pv, &px);
        each(sx, h, l, &pre, it, |i, board| { let mut v = [-1f32; 4];
            for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; }
                v[d] = match sx.place_of(a) { None => 0.0, Some(p2) => match sx.codes2(p2, a) { Err(0) => 0.0, Err(_) => sx.goal(a, w), Ok((b2, s2)) => sx.after(a, p2, b2, s2, h, v1, v2, pre1, pre2) } }; }
            let (val, x) = pack(v);
            if check { let (v2x, d2) = sx.eval(t, board, h, v1, v2, pre1, pre2, w); if v2x != val || d2 as u16 != x >> 14 { bad.fetch_add(1, Relaxed); } }
            unsafe { *pv.0.add(i) = val; *px.0.add(i) = x; } }); });
    if check { println!("  check, half-sum {h}: {} states where sx.eval gives another value or move", bad.load(Relaxed)); }
    (v0, x0, pre)
}

#[inline(always)] fn mark(c: &[AtomicU8], i: usize, m: u8) { let a = &c[i]; if a.load(Relaxed) & m != m { a.fetch_or(m, Relaxed); } }

fn ent(c: &[u64]) -> f64 { let n: u64 = c.iter().sum(); if n == 0 { return 0.0; } let mut h = 0.0; for &x in c { if x > 0 { let p = x as f64 / n as f64; h -= p * p.log2(); } } h }
fn mix(mut z: u64) -> u64 { z = z.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }

/// counts of pass 3, for the closures (a) and (c)
struct St { cnt: [u64; 2], nolegal: [u64; 2], one: [u64; 2], tied: [u64; 2], alltied: [u64; 2], dead: [u64; 2], gap: [[u64; 4]; 2],
    /// [closure][kept definition][legal][kept][best set], and the same with the number of empty cells before the best set
    hk: Vec<u64>, he: Vec<u64>, samp: Vec<(u64, u8, u8, u8, u8)> }
impl St {
    fn new() -> St { St { cnt: [0; 2], nolegal: [0; 2], one: [0; 2], tied: [0; 2], alltied: [0; 2], dead: [0; 2], gap: [[0; 4]; 2], hk: vec![0; 4 * 4096], he: vec![0; 4 * 65536], samp: Vec::new() } }
    fn add(&mut self, o: &St) { for q in 0..2 { self.cnt[q] += o.cnt[q]; self.nolegal[q] += o.nolegal[q]; self.one[q] += o.one[q]; self.tied[q] += o.tied[q]; self.alltied[q] += o.alltied[q]; self.dead[q] += o.dead[q];
        for g in 0..4 { self.gap[q][g] += o.gap[q][g]; } }
        for (a, b) in self.hk.iter_mut().zip(&o.hk) { *a += b; } for (a, b) in self.he.iter_mut().zip(&o.he) { *a += b; } self.samp.extend_from_slice(&o.samp); }
}

/// move of the fixed priority rule: the first kept move of the order, else the first legal move
#[inline(always)] fn rule(o: &[usize; 4], l: usize, k: usize) -> usize { for &d in o { if (k >> d) & 1 == 1 { return d; } } for &d in o { if (l >> d) & 1 == 1 { return d; } } o[0] }
fn orders() -> Vec<[usize; 4]> { let mut v = Vec::new(); for a in 0..4 { for b in 0..4 { for c in 0..4 { for d in 0..4 { if (1 << a | 1 << b | 1 << c | 1 << d) == 15 { v.push([a, b, c, d]); } } } } } v }
/// rule on one table [legal][kept][best set]: (states where the rule plays a best move, symbols of the exception stream)
fn rule_on(hk: &[u64], o: &[usize; 4], mstar: &[usize; 16]) -> (u64, [u64; 5]) {
    let (mut ok, mut sym) = (0u64, [0u64; 5]);
    for l in 0..16 { for k in 0..16 { let r = rule(o, l, k); for bm in 1..16 { let c = hk[(l * 16 + k) * 16 + bm]; if c == 0 { continue; }
        if (bm >> r) & 1 == 1 { ok += c; sym[0] += c; } else { sym[1 + mstar[bm]] += c; } } } }
    (ok, sym)
}

const NF: usize = 38;
fn fname(f: usize) -> String { match f { 0..=12 => format!("digit{f}"), 13 => "legal".into(), 14 => "kept".into(), 15 => "legal+kept".into(), 16 => "empties".into(), 17 => "maxdigit".into(), 18 => "maxcell".into(),
    19..=22 => format!("rowmono{}", f - 19), 23..=26 => format!("colmono{}", f - 23), 27..=30 => format!("rowempty{}", f - 27), 31..=34 => format!("colempty{}", f - 31), 35 => "placement".into(), 36 => "rulemove".into(), _ => "secondcell".into() } }
fn feats(sx: &Sx, board: u64, p: usize, l: u8, k: u8, rmove: u8) -> [u8; NF] {
    let mut f = [0u8; NF]; let c = &sx.cells[p]; let (mut mx, mut mj, mut m2, mut m2j) = (0u8, 0u8, 0u8, 0u8);
    for j in 0..sx.n.min(13) { let d = ((board >> (4 * c[j])) & 15) as u8; f[j] = d;
        if d > mx { m2 = mx; m2j = mj; mx = d; mj = j as u8; } else if d > m2 { m2 = d; m2j = j as u8; } }
    f[13] = l; f[14] = k; f[15] = l << 4 | k; f[16] = count_empty(board) as u8; f[17] = mx; f[18] = mj; f[35] = p as u8; f[36] = rmove; f[37] = m2j;
    for a in 0..4 { for (o, row) in [true, false].into_iter().enumerate() { let (mut inc, mut dec, mut e) = (true, true, 0u8);
        for q in 0..4 { let cell = if row { 4 * a + q } else { 4 * q + a }; let d = (board >> (4 * cell)) & 15; if d == 0 { e += 1; }
            if q > 0 { let pc = if row { 4 * a + q - 1 } else { 4 * (q - 1) + a }; let pv = (board >> (4 * pc)) & 15; if d > pv { dec = false; } if d < pv { inc = false; } } }
        f[19 + 4 * o + a] = inc as u8 | (dec as u8) << 1; f[27 + 4 * o + a] = e; } }
    f
}
struct Node { feat: usize, kids: Vec<i32>, pred: u8 }
/// greedy tree with one child per value of the chosen feature; a leaf plays the move that is most often a best move
fn grow(x: &[[u8; NF]], bm: &[u8], idx: &mut [u32], depth: usize, maxd: usize, minleaf: usize, nodes: &mut Vec<Node>) -> usize {
    let mut c = [0u64; 4]; for &i in idx.iter() { let b = bm[i as usize]; for d in 0..4 { c[d] += ((b >> d) & 1) as u64; } }
    let pred = (0..4).max_by_key(|&d| c[d]).unwrap(); let id = nodes.len(); nodes.push(Node { feat: NF, kids: Vec::new(), pred: pred as u8 });
    if depth >= maxd || idx.len() < 2 * minleaf || c[pred] as usize == idx.len() { return id; }
    let n = idx.len() as f64; let mut best = (c[pred], c.iter().map(|&v| (v * v) as f64).sum::<f64>() / n * 1.000001, NF);
    for f in 0..NF { let mut cnt = vec![[0u64; 5]; 256];
        for &i in idx.iter() { let v = x[i as usize][f] as usize; let b = bm[i as usize]; for d in 0..4 { cnt[v][d] += ((b >> d) & 1) as u64; } cnt[v][4] += 1; }
        let (mut g, mut pu) = (0u64, 0f64);
        for cv in cnt.iter() { if cv[4] == 0 { continue; } g += *cv[..4].iter().max().unwrap(); pu += cv[..4].iter().map(|&v| (v * v) as f64).sum::<f64>() / cv[4] as f64; }
        if g > best.0 || (g == best.0 && pu > best.1) { best = (g, pu, f); } }
    let f = best.2; if f == NF { return id; }
    idx.sort_unstable_by_key(|&i| x[i as usize][f]);
    let mut kids = vec![-1i32; 256]; let mut a = 0;
    while a < idx.len() { let v = x[idx[a] as usize][f]; let mut b = a; while b < idx.len() && x[idx[b] as usize][f] == v { b += 1; }
        if b - a >= minleaf { kids[v as usize] = grow(x, bm, &mut idx[a..b], depth + 1, maxd, minleaf, nodes) as i32; } a = b; }
    nodes[id].feat = f; nodes[id].kids = kids; id
}
fn predict(nodes: &[Node], x: &[u8; NF]) -> usize { let mut i = 0; loop { let nd = &nodes[i]; if nd.feat == NF { return nd.pred as usize; } let k = nd.kids[x[nd.feat] as usize]; if k < 0 { return nd.pred as usize; } i = k as usize; } }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let sx = Sx::load(&a[1]); let w: f32 = a[2].parse().unwrap(); let out = a[3].clone(); let t = Tables::new();
    std::fs::create_dir_all(&out).unwrap();
    let t0 = Instant::now(); let states = sx.states(); let hm = sx.hmax;
    println!("frame {}: G = {}, {} placements, {} free cells ({} + {}), ceilings {:?}: {} indexed states, {} layers, W = {w}", a[1], sx.g, sx.np, sx.n, sx.nb, sx.ns, sx.caps, states, hm + 1);
    // pass 1: solve
    let mut lv: Vec<Vec<u16>> = vec![Vec::new(); hm + 3];
    let (mut v1, mut v2): (Vec<f32>, Vec<f32>) = (vec![], vec![]); let (mut pre1, mut pre2) = (sx.prefix(hm + 1), sx.prefix(hm + 2)); let mut first = [Vec::new(), Vec::new()];
    for h in (0..=hm).rev() { let l = sx.lsize[h] as usize;
        let (v0, x0, pre) = if l == 0 { (vec![], vec![], sx.prefix(h)) } else { layer(&sx, &t, h, &v1, &v2, &pre1, &pre2, w) };
        if h == 1 || h == 2 { first[h - 1] = v0.clone(); }
        lv[h] = x0; v2 = std::mem::replace(&mut v1, v0); pre2 = std::mem::replace(&mut pre1, pre); }
    drop(v1); drop(v2);
    let (p1, p2) = (sx.prefix(1), sx.prefix(2));
    for p in 0..sx.np { let mut sm = 0f64;
        for j in 0..sx.n { let (b1, s1, b2, s2) = if j < sx.nb { (sx.pwb[j], 0, 2 * sx.pwb[j], 0) } else { (0, sx.pws[j - sx.nb], 0, 2 * sx.pws[j - sx.nb]) };
            sm += 0.9 * first[0][p * sx.lsize[1] as usize + sx.rank(&p1, 1, b1, s1) as usize] as f64 + 0.1 * first[1][p * sx.lsize[2] as usize + sx.rank(&p2, 2, b2, s2) as usize] as f64; }
        println!("  placement {p}: value from the empty region with one spawn {:.5}", sm / sx.n as f64); }
    let mut dirs = [0u64; 4]; for x in &lv { for &y in x { dirs[(y >> 14) as usize] += 1; } }
    println!("pass 1 (solve) done at {:.0} s | moves of the solver by direction {:?}", t0.elapsed().as_secs_f64(), dirs);

    // pass 2: forward closures
    let cl: Vec<Vec<AtomicU8>> = (0..hm + 3).map(|h| { let n = if h <= hm { sx.np * sx.lsize[h] as usize } else { 0 }; unsafe { std::mem::transmute::<Vec<u8>, Vec<AtomicU8>>(vec![0u8; n]) } }).collect();
    for p in 0..sx.np { for j in 0..sx.n { let (b1, s1, b2, s2) = if j < sx.nb { (sx.pwb[j], 0, 2 * sx.pwb[j], 0) } else { (0, sx.pws[j - sx.nb], 0, 2 * sx.pws[j - sx.nb]) };
        cl[1][p * sx.lsize[1] as usize + sx.rank(&p1, 1, b1, s1) as usize].store(31, Relaxed); cl[2][p * sx.lsize[2] as usize + sx.rank(&p2, 2, b2, s2) as usize].store(31, Relaxed); } }
    for h in 0..=hm { let l = sx.lsize[h] as usize; if l == 0 { continue; }
        let pre = sx.prefix(h); let (pre1, pre2) = (sx.prefix(h + 1), sx.prefix(h + 2)); let (c0, c1, c2) = (&cl[h], &cl[h + 1], &cl[h + 2]); let x0 = &lv[h];
        let (l1, l2) = (sx.lsize[h + 1] as usize, sx.lsize[h + 2] as usize);
        items(&sx, h).par_iter().for_each(|&it| { each(&sx, h, l, &pre, it, |i, board| {
            let me = c0[i].load(Relaxed); if me & CA == 0 { return; } let x = x0[i]; let bd = (x >> 14) as usize;
            for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; }
                let lev = lvl(x, d); let mut m = CA; if lev == 0 { m |= CB; } if d == bd { m |= CS; } if lev <= 1 { m |= CC; } if lev <= 2 { m |= CD; } m &= me;
                let Some(p2) = sx.place_of(a) else { continue }; let Ok((b, s)) = sx.codes2(p2, a) else { continue };
                let c = &sx.cells[p2]; let r = h - sx.hb[b] as usize; let cb = sx.clsb[b] as usize; let ib = sx.idxb[b] as usize; let rsm = sx.rsmall[s] as usize;
                let (base1, base2) = (p2 * l1 + pre1[cb] as usize + ib * sx.cnts[r + 1] as usize, p2 * l2 + pre2[cb] as usize + ib * sx.cnts[r + 2] as usize);
                for j in 0..sx.ns { if (a >> (4 * c[sx.nb + j])) & 15 != 0 { continue; }
                    mark(c1, base1 + sx.rsmall[s + sx.pws[j]] as usize, m); mark(c2, base2 + sx.rsmall[s + 2 * sx.pws[j]] as usize, m); }
                for j in 0..sx.nb { if (a >> (4 * c[j])) & 15 != 0 { continue; } let (b1, b2) = (b + sx.pwb[j], b + 2 * sx.pwb[j]);
                    mark(c1, p2 * l1 + pre1[sx.clsb[b1] as usize] as usize + sx.idxb[b1] as usize * sx.cnts[r] as usize + rsm, m);
                    mark(c2, p2 * l2 + pre2[sx.clsb[b2] as usize] as usize + sx.idxb[b2] as usize * sx.cnts[r] as usize + rsm, m); } } }); }); }
    // M1
    let bits = [CA, CB, CS, CC, CD]; let mut tot = [0u64; 5]; let mut f = std::fs::File::create(format!("{out}/m1_layers.tsv")).unwrap();
    writeln!(f, "h\tindexed\tall_legal\ttied_best\tsolver_move\twithin_0.01\twithin_0.05").unwrap();
    for h in 0..=hm { let n = sx.np as u64 * sx.lsize[h]; if n == 0 { continue; }
        let c = cl[h].par_chunks(1 << 20).map(|ch| { let mut c = [0u64; 5]; for y in ch { let y = y.load(Relaxed); for q in 0..5 { c[q] += (y & bits[q] != 0) as u64; } } c }).reduce(|| [0u64; 5], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3], a[4] + b[4]]);
        for q in 0..5 { tot[q] += c[q]; } writeln!(f, "{h}\t{n}\t{}\t{}\t{}\t{}\t{}", c[0], c[1], c[2], c[3], c[4]).unwrap(); }
    println!("pass 2 (closures) done at {:.0} s", t0.elapsed().as_secs_f64());
    println!("M1 reachability, {states} indexed states (per layer in {out}/m1_layers.tsv)");
    for (q, nm) in ["(a) all legal moves", "(b) tied best moves (1e-6)", "(b1) the move of the solver only", "(c) moves within 0.01", "(d) moves within 0.05"].iter().enumerate() {
        println!("  {nm:34} {:>13} states  {:8.4}% of the indexed states", tot[q], 100.0 * tot[q] as f64 / states as f64); }

    // pass 3a: counts
    let thr = if tot[3] == 0 { 0 } else { ((4.4e6 / tot[3] as f64).min(1.0) * u64::MAX as f64) as u64 };
    let glob = Mutex::new((St::new(), vec![Vec::<u64>::new(); hm + 1]));
    (0..=hm).into_par_iter().for_each(|h| { let l = sx.lsize[h] as usize; if l == 0 { return; }
        let pre = sx.prefix(h); let mut st = St::new(); let (c0, x0) = (&cl[h], &lv[h]);
        for it in items(&sx, h) { each(&sx, h, l, &pre, it, |i, board| {
            let me = c0[i].load(Relaxed); if me & CA == 0 { return; } let x = x0[i]; let (mut lm, mut k1) = (0usize, 0usize);
            for d in 0..4 { let (a, _) = t.mv(board, d); if a == board { continue; } lm |= 1 << d;
                let keep = match sx.place_of(a) { None => false, Some(p2) => match sx.codes2(p2, a) { Ok(_) => true, Err(0) => false, Err(_) => sx.goal(a, w) > 0.0 } }; if keep { k1 |= 1 << d; } }
            let k2 = ((x >> 8) & 15) as usize; let nl = lm.count_ones(); let mut bm = bestmask(x); if nl == 0 { bm = 15; } let ne = count_empty(board) as usize;
            for q in 0..2 { if q == 1 && me & CC == 0 { break; }
                st.cnt[q] += 1;
                if nl == 0 { st.nolegal[q] += 1; } else if nl == 1 { st.one[q] += 1; } else { st.gap[q][((x >> 12) & 3) as usize] += 1; let nb = bm.count_ones(); if nb >= 2 { st.tied[q] += 1; } if nb == nl { st.alltied[q] += 1; } }
                if nl > 0 && k2 == 0 { st.dead[q] += 1; }
                for (k, &km) in [k1, k2].iter().enumerate() { let b = ((q * 2 + k) * 16 + lm) * 16 + km; st.hk[b * 16 + bm] += 1; st.he[(b * 16 + ne) * 16 + bm] += 1; } }
            if me & CC != 0 && mix((h as u64) << 40 | i as u64) < thr { st.samp.push((board, sx.place_of(board).unwrap() as u8, bm as u8, lm as u8, k1 as u8)); } }); }
        let mut g = glob.lock().unwrap(); g.0.add(&st); g.1[h] = st.hk; });
    let (st, hkl) = glob.into_inner().unwrap();
    println!("pass 3a (counts) done at {:.0} s", t0.elapsed().as_secs_f64());
    println!("M2 ties and gaps (shares of the states of the closure)");
    for q in 0..2 { let n = st.cnt[q] as f64; let pc = |x: u64| 100.0 * x as f64 / n; let g = st.gap[q];
        println!("  closure {}: {} states | no legal move {:.4}% | one legal move {:.4}% | two or more legal moves and two or more tied best {:.4}% | all legal moves tied (two or more legal) {:.4}% | value 0 for every move (one or more legal) {:.4}% | the move does not matter (none, one, or all tied) {:.4}%",
            ["(a)", "(c)"][q], st.cnt[q], pc(st.nolegal[q]), pc(st.one[q]), pc(st.tied[q]), pc(st.alltied[q]), pc(st.dead[q]), pc(st.nolegal[q] + st.one[q] + st.alltied[q]));
        println!("    gap between the best and the second move, states with two or more legal moves ({:.4}% of the closure): below 1e-4 {:.4}% | below 1e-3 {:.4}% | below 1e-2 {:.4}% | 1e-2 and above {:.4}% (shares of the closure)",
            pc(g.iter().sum()), pc(g[0]), pc(g[0] + g[1]), pc(g[0] + g[1] + g[2]), pc(g[3])); }

    // M3
    let mut uniq = [0u64; 4]; for b in 0..256 { for d in 0..4 { uniq[d] += st.hk[b * 16 + (1 << d)]; } }
    let mut mstar = [0usize; 16]; for bm in 1..16 { mstar[bm] = (0..4).filter(|&d| (bm >> d) & 1 == 1).max_by_key(|&d| (uniq[d], 4 - d)).unwrap(); }
    println!("M3 entropy of the move in bits per state (ties go to the most frequent direction; states with a single best move in closure (a) by direction {:?} = {:?})", DIRS, uniq);
    let ords = orders(); let mut best_rule = [[0usize; 4]; 2]; let mut agree = [[0f64; 2]; 2];
    for q in 0..2 { let n = st.cnt[q] as f64;
        for k in 0..2 { let base = (q * 2 + k) * 4096; let hk = &st.hk[base..base + 4096]; let he = &st.he[base * 16..(base + 4096) * 16];
            let dist = |sel: &dyn Fn(usize, usize) -> usize, nc: usize| -> f64 { let mut c = vec![[0u64; 4]; nc];
                for l in 0..16 { for kk in 0..16 { for bm in 1..16 { c[sel(l, kk)][mstar[bm]] += hk[(l * 16 + kk) * 16 + bm]; } } }
                c.iter().map(|x| x.iter().sum::<u64>() as f64 * ent(x)).sum::<f64>() / n };
            let h0 = dist(&|_, _| 0, 1); let hl = dist(&|l, _| l, 16); let hkk = dist(&|_, kk| kk, 16); let hlk = dist(&|l, kk| l * 16 + kk, 256);
            let mut c = vec![[0u64; 4]; 4096]; for i in 0..4096 { for bm in 1..16 { c[i][mstar[bm]] += he[i * 16 + bm]; } }
            let hlke = c.iter().map(|x| x.iter().sum::<u64>() as f64 * ent(x)).sum::<f64>() / n;
            let (mut bo, mut bok, mut bsym) = (ords[0], 0u64, [0u64; 5]);
            for o in &ords { let (ok, sym) = rule_on(hk, o, &mstar); if ok > bok { bok = ok; bo = *o; bsym = sym; } }
            let (mut lok, mut lsym) = (0u64, [0u64; 5]);
            for h in 0..=hm { if hkl[h].is_empty() { continue; } let hh = &hkl[h][base..base + 4096]; let (mut b1, mut b2) = (0u64, [0u64; 5]); let mut any = false;
                for o in &ords { let (ok, sym) = rule_on(hh, o, &mstar); if !any || ok > b1 { b1 = ok; b2 = sym; any = true; } }
                lok += b1; for i in 0..5 { lsym[i] += b2[i]; } }
            println!("  closure {}, kept set {}: H0 {:.4} | (i) given legal {:.4} | (ii) given kept {:.4} | given legal and kept {:.4} | (iii) given legal, kept and empties {:.4}",
                ["(a)", "(c)"][q], ["K1 (afterstate in the frame or goal, no table needed)", "K2 (move of value > 0, needs the table)"][k], h0, hl, hkk, hlk, hlke);
            println!("    (iv) best fixed order {:?}: agreement {:.4}%, entropy of the exception stream {:.4} | (v) order per layer: agreement {:.4}%, entropy of the exception stream {:.4}",
                bo.map(|d| DIRS[d]), 100.0 * bok as f64 / n, ent(&bsym), 100.0 * lok as f64 / n, ent(&lsym));
            if k == 0 { best_rule[q] = bo; } agree[q][k] = bok as f64 / n; } }

    // pass 3b: the 2-bit files, index order and small codes outermost
    if std::env::var("POLSTAT_NOFILES").is_err() {
    let names = ["idx_v1", "idx_v2", "idx_v3", "alt_v1", "alt_v2", "alt_v3"];
    let files: Vec<std::fs::File> = names.iter().map(|n| std::fs::File::create(format!("{out}/{n}.bin")).unwrap()).collect();
    let vmax = *sx.vcls.iter().max().unwrap(); let mut cof = vec![usize::MAX; vmax + 1]; for (c, &v) in sx.vcls.iter().enumerate() { cof[v] = c; }
    (0..=hm).into_par_iter().for_each(|h| { let l = sx.lsize[h] as usize; let n = sx.np * l; if n == 0 { return; }
        let pre = sx.prefix(h); let (c0, x0) = (&cl[h], &lv[h]);
        for o in 0..2 {
            let ord: Vec<u32> = if o == 0 { Vec::new() } else { let mut v = Vec::with_capacity(n);
                for p in 0..sx.np { for r in 0..=sx.rs.min(h) { let vb = h - r; if vb > vmax || cof[vb] == usize::MAX { continue; } let c = cof[vb]; let cs = sx.cnts[r] as usize; let nbc = sx.offb[c + 1] - sx.offb[c];
                    for k in 0..cs { for bi in 0..nbc { v.push((p * l + pre[c] as usize + bi * cs + k) as u32); } } } }
                assert_eq!(v.len(), n); v };
            let mut o3 = [vec![0u8; (n + 3) / 4], vec![0u8; (n + 3) / 4], vec![0u8; (n + 3) / 4]]; let (mut q2, mut q3) = (0u8, 0u8);
            for kk in 0..n { let i = if o == 0 { kk } else { ord[kk] as usize }; let (xi, ci) = (x0[i], c0[i].load(Relaxed)); let m = (xi >> 14) as u8;
                if ci & CA != 0 { q2 = m; }
                if ci & CC != 0 { let bm = bestmask(xi); if bm != 0 && (bm >> q3) & 1 == 0 { q3 = mstar[bm] as u8; } }
                let sh = 2 * (kk & 3); o3[0][kk / 4] |= m << sh; o3[1][kk / 4] |= q2 << sh; o3[2][kk / 4] |= q3 << sh; }
            for v in 0..3 { files[o * 3 + v].write_all_at(&o3[v], sx.poff[h]).unwrap(); } } });
    println!("pass 3b (files) done at {:.0} s | {} bytes per file: {:?} in {out}", t0.elapsed().as_secs_f64(), sx.poff[hm + 1], names);

    }
    // M4: a tree on a sample of closure (c)
    let rmove = |l: u8, k: u8| rule(&best_rule[1], l as usize, k as usize) as u8;
    // the layers are merged in the order they finish: shuffle before the cut, or the cut drops whole layers
    let mut samp: Vec<&(u64, u8, u8, u8, u8)> = st.samp.iter().collect(); samp.sort_unstable_by_key(|s| mix(s.0 ^ 0xABCDEF));
    let (mut tr, mut te): (Vec<_>, Vec<_>) = samp.into_iter().partition(|s| mix(s.0 ^ 0x5555) & 1 == 0); tr.truncate(2_000_000); te.truncate(2_000_000);
    let fx = |v: &Vec<&(u64, u8, u8, u8, u8)>| -> (Vec<[u8; NF]>, Vec<u8>) { (v.iter().map(|s| feats(&sx, s.0, s.1 as usize, s.3, s.4, rmove(s.3, s.4))).collect(), v.iter().map(|s| s.2).collect()) };
    let (xtr, btr) = fx(&tr); let (xte, bte) = fx(&te);
    println!("M4 tree on a sample of closure (c): {} states to train, {} to test, {} features", xtr.len(), xte.len(), NF);
    let score = |x: &Vec<[u8; NF]>, b: &Vec<u8>, f: &dyn Fn(&[u8; NF]) -> usize| -> (f64, f64) { let mut sym = [0u64; 5];
        for (xi, &bi) in x.iter().zip(b) { let m = f(xi); if (bi >> m) & 1 == 1 { sym[0] += 1; } else { sym[1 + mstar[bi as usize]] += 1; } }
        (100.0 * sym[0] as f64 / x.len().max(1) as f64, ent(&sym)) };
    let (ra, re) = score(&xte, &bte, &|x| x[36] as usize);
    println!("  rule (iv) with the K1 kept set on the test sample: agreement {ra:.4}%, entropy of the exception stream {re:.4}");
    for &(maxd, minleaf) in &[(2usize, 50usize), (4, 50), (6, 50), (8, 50), (12, 50), (16, 20), (24, 10)] {
        let mut nodes = Vec::new(); let mut idx: Vec<u32> = (0..xtr.len() as u32).collect(); grow(&xtr, &btr, &mut idx, 0, maxd, minleaf, &mut nodes);
        let leaves = nodes.iter().filter(|n| n.feat == NF).count(); let mut used = vec![0usize; NF + 1]; for n in &nodes { used[n.feat] += 1; }
        let mut top: Vec<usize> = (0..NF).filter(|&f| used[f] > 0).collect(); top.sort_by_key(|&f| std::cmp::Reverse(used[f])); top.truncate(8);
        let (a1, e1) = score(&xtr, &btr, &|x| predict(&nodes, x)); let (a2, e2) = score(&xte, &bte, &|x| predict(&nodes, x));
        println!("  depth {maxd:2}, leaf of {minleaf} states or more: {} nodes, {leaves} leaves | train agreement {a1:.4}% | test agreement {a2:.4}%, entropy of the exception stream {e2:.4} (train {e1:.4}) | root {} | most used {}",
            nodes.len(), fname(nodes[0].feat.min(NF - 1)), top.iter().map(|&f| format!("{}:{}", fname(f), used[f])).collect::<Vec<_>>().join(" ")); }
    println!("agreement of rule (iv): closure (a) K1 {:.6} K2 {:.6} | closure (c) K1 {:.6} K2 {:.6}", agree[0][0], agree[0][1], agree[1][0], agree[1][1]);
    println!("done in {:.0} s", t0.elapsed().as_secs_f64());
}
