//! cardtree (architecture agent, 2026-11-23, STRATEGY round 2 idea 1): the search tree below a set of chance nodes, walked level by level,
//! as one request. G2048_CARDTREE=1 makes the flight send roots in place of depth-1 nodes: each root is 4 words, the afterstate, its
//! depth | path probability << 32, its freeze word (ch_insert_cz form) and the cut cprob. The answer is the value of each root, the same
//! f32 as GS::fchance: the same cut and keys (pkey), the same depth-1 values, the same f64 sums in the cell and tile order, the same
//! LASTMEAN / lam_mix mix, and the freeze (fz_ok) of each root. This file is the CPU form: the reference the card kernels are checked
//! against, and the answer of the G2048_FAKEGPU server. Nodes are shared inside one request by (afterstate, key, freeze word).
use crate::board::*;
pub const QUAD: usize = 4;
/// G2048_CARDTREE: 1 = roots on the wire, the walk on the server thread (tree_down / tree_up); 2 = the walk in card kernels (kernels/cardtree.cu)
pub fn cardtree() -> bool { cardmode() >= 1 }
pub fn cardmode() -> u32 { static V: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *V.get_or_init(|| match std::env::var("G2048_CARDTREE").as_deref() { Ok("1") => 1, Ok("2") => 2, _ => 0 }) }
/// GS::cut with an explicit cprob
#[inline(always)] pub fn cut(depth: u32, prob: f32, cprob: f32) -> u32 { if depth > 1 && cprob > 0.0 && prob < cprob { 1 } else { depth } }
/// GS::pkey with an explicit cprob
#[inline(always)] pub fn pkey(a: u64, depth: u32, prob: f32, cprob: f32) -> u32 {
    if depth < 3 || !(cprob > 0.0) { return depth; }
    if depth == 3 { let ne = count_empty(a) as f32;
        return 3 | ((prob * 0.9f64 as f32 / ne < cprob) as u32) << 8 | ((prob * 0.1f64 as f32 / ne < cprob) as u32) << 9; }
    if depth >= 8 || !(prob <= 1.0) { return u32::MAX; }
    prob.to_bits() | (depth - 4) << 30 }
/// the freeze of a freeze word (as the G2048_FAKEGPU server decodes it)
#[inline(always)] pub fn fz_of(w: u64) -> (u64, u32) { if w == 0 { (0, 0) } else { ((0..16).fold(0u64, |m, i| m | (((w >> i) & 1) * 0xF) << (4 * i)), (w >> 32) as u32) } }
/// GS::fz_ok
#[inline(always)] pub fn fz_ok(fz: (u64, u32), s: u64, x4: &[u64; 4], r4: &[u32; 4]) -> u8 {
    let (mut ok, mut legal) = (0u8, 0u8);
    for d in 0..4 { if x4[d] == s { continue; } legal |= 1 << d; if fz.0 == 0 || (x4[d] ^ s) & fz.0 == 0 || r4[d] >= fz.1 { ok |= 1 << d; } }
    if ok == 0 { legal } else { ok } }
pub fn quad(a: u64, depth: u32, prob: f32, fw: u64, cprob: f32) -> [u64; 4] { [a, depth as u64 | (prob.to_bits() as u64) << 32, fw, cprob.to_bits() as u64] }
const NONE: u32 = u32::MAX; const L1: u32 = 1 << 31;
struct Map { k: Vec<u64>, kd: Vec<u32>, fw: Vec<u64>, ix: Vec<u32>, len: usize }
impl Map {
    fn with(n: usize) -> Self { Map { k: vec![0; n], kd: vec![0; n], fw: vec![0; n], ix: vec![NONE; n], len: 0 } }
    #[inline(always)] fn slot(&self, k: u64, kd: u32, fw: u64) -> usize { ((k ^ (kd as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ fw.wrapping_mul(0xA24B_AED4_963E_E407)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.ix.len() - 1) }
    fn get_or(&mut self, k: u64, kd: u32, fw: u64, next: u32) -> (u32, bool) {
        if 2 * (self.len + 1) > self.ix.len() { let n = self.ix.len() * 2; let old = std::mem::replace(self, Map::with(n)); for i in 0..old.ix.len() { if old.ix[i] != NONE { self.get_or(old.k[i], old.kd[i], old.fw[i], old.ix[i]); } } }
        let m = self.ix.len() - 1; let mut i = self.slot(k, kd, fw);
        loop { let x = self.ix[i]; if x == NONE { self.k[i] = k; self.kd[i] = kd; self.fw[i] = fw; self.ix[i] = next; self.len += 1; return (next, true); }
            if self.k[i] == k && self.kd[i] == kd && self.fw[i] == fw { return (x, false); } i = (i + 1) & m; } }
}
struct Level { nodes: Vec<(u64, f32, u64, f32)>, kids: Vec<(u32, u32)>, off: Vec<u32>, val: Vec<f32>, map: Map }
impl Level { fn new() -> Self { Level { nodes: Vec::new(), kids: Vec::new(), off: Vec::new(), val: Vec::new(), map: Map::with(1 << 10) } }
    fn add(&mut self, a: u64, prob: f32, fw: u64, cp: f32, kd: u32) -> u32 { let n = self.nodes.len() as u32;
        if kd == u32::MAX { self.nodes.push((a, prob, fw, cp)); return n; }
        let (i, new) = self.map.get_or(a, kd, fw, n); if new { self.nodes.push((a, prob, fw, cp)); } i } }
/// the walk of one request between its down pass and its up pass: the levels, the roots' places and the depth-1 nodes
pub struct Tree { lev: Vec<Level>, rix: Vec<(u32, u32)>, pub l1: Vec<(u64, u64)> }
/// the values of the roots (quads); `eval1` gives the values of depth-1 nodes as (afterstate, freeze word) pairs, in order
pub fn tree_walk(t: &Tables, roots: &[[u64; 4]], eval1: &mut dyn FnMut(&[(u64, u64)]) -> Vec<f32>) -> Vec<f32> {
    let tr = tree_down(t, roots); let v1 = if tr.l1.is_empty() { Vec::new() } else { eval1(&tr.l1) }; tree_up(tr, &v1) }
/// the down pass: every node of depth 2 or more expanded once; the depth-1 nodes are in Tree::l1
pub fn tree_down(t: &Tables, roots: &[[u64; 4]]) -> Tree {
    let dec = |r: &[u64; 4]| (r[0], (r[1] & 0xFF) as u32, f32::from_bits((r[1] >> 32) as u32), r[2], f32::from_bits(r[3] as u32));
    let dmax = roots.iter().map(|r| { let (_, d, p, _, c) = dec(r); cut(d, p, c) }).max().unwrap_or(1) as usize;
    let mut lev: Vec<Level> = (0..=dmax).map(|_| Level::new()).collect();
    let (mut l1, mut l1map): (Vec<(u64, u64)>, Map) = (Vec::new(), Map::with(1 << 12));
    macro_rules! add1 { ($a:expr, $fw:expr) => {{ let (a, fw) = ($a, $fw); let n = l1.len() as u32; let (i, new) = l1map.get_or(a, 1, fw, n); if new { l1.push((a, fw)); } i | L1 }} }
    let rix: Vec<(u32, u32)> = roots.iter().map(|r| { let (a, d, p, fw, c) = dec(r); let d = cut(d, p, c);
        if d == 1 { (1, add1!(a, fw)) } else { let kd = pkey(a, d, p, c); (d, lev[d as usize].add(a, p, fw, c, kd)) } }).collect();
    for d in (2..=dmax).rev() {
        let (lo, hi) = lev.split_at_mut(d); let (cur, below) = (&mut hi[0], &mut lo[d - 1]);
        let mut j = 0; while j < cur.nodes.len() { let (a, prob, fw, cp) = cur.nodes[j]; cur.off.push(cur.kids.len() as u32);
            let fz = fz_of(fw); let sp = t.spawned(a); let ne = count_empty(a);
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
                for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | tile << (4 * i); let (x4, r4) = t.mv4(&sp, i, tile);
                    let pq = prob * p as f32 / ne as f32; let ok = fz_ok(fz, s, &x4, &r4);
                    for q in 0..4 { if ok >> q & 1 == 0 { cur.kids.push((NONE, 0)); continue; }
                        let c = cut(d as u32 - 1, pq, cp);
                        let k = if c == 1 { add1!(x4[q], fw) } else { let kd = pkey(x4[q], c, pq, cp); below.add(x4[q], pq, fw, cp, kd) };
                        cur.kids.push((k, r4[q])); } } }
            j += 1; } }
    Tree { lev, rix, l1 } }
/// the up pass, given the values of the depth-1 nodes in the order of Tree::l1
pub fn tree_up(tr: Tree, v1: &[f32]) -> Vec<f32> {
    let Tree { mut lev, rix, .. } = tr; let dmax = lev.len() - 1;
    let lm = crate::search::maxlam();
    for d in 2..=dmax {
        let (lo, hi) = lev.split_at_mut(d); let (cur, below) = (&mut hi[0], &lo[d - 1]);
        cur.val.resize(cur.nodes.len(), 0.0);
        for j in 0..cur.nodes.len() { let (a, _, _, _) = cur.nodes[j]; let ne = count_empty(a); let mut o = cur.off[j] as usize; let mut sum = 0.0f64;
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
                for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | tile << (4 * i);
                    let mut best: Option<f32> = None; let (mut ms, mut mn) = (0.0f64, 0u32);
                    for _ in 0..4 { let (k, r) = cur.kids[o]; o += 1; if k == NONE { continue; }
                        let cv = if k & L1 != 0 { v1[(k & !L1) as usize] } else { below.val[k as usize] };
                        let v = r as f32 + cv; ms += v as f64; mn += 1; if best.map_or(true, |bv| v > bv) { best = Some(v); } }
                    let b = if lm != 0.0 { best.map(|v| crate::search::lam_mix(v, ms / mn as f64, crate::search::lamn(crate::search::lamgate(s, mn)))) } else { best };
                    sum += p * b.unwrap_or(0.0) as f64; } }
            cur.val[j] = (sum / ne as f64) as f32; } }
    rix.iter().map(|&(d, k)| if k & L1 != 0 && d == 1 { v1[(k & !L1) as usize] } else { lev[d as usize].val[k as usize] }).collect()
}
