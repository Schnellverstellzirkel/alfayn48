//! Expectimax over afterstates with a value network at the leaves.
//! value(a, d) = E over the new tile [ max over moves (reward + value(a', d-1)) ], value(a, 0) = V(a), no legal move = 0.
//! With a GPU leaf server, a deep search first walks the tree without values, collects the leaves that are not
//! cached yet, has the GPU evaluate them in one batch, stores them in the cache, then runs the normal search,
//! whose leaf lookups then hit. The move chosen is the same as without the GPU.
use crate::{board::*, gpuleaf::GpuLeaf, net::Net};
use std::cell::{Cell, RefCell};

/// G2048_MAXLAM=L with G2048_MAXLAMLO=S (architecture agent, 2026-11-22; THEORY 9.63, Wilson, Parker and Nau 2009): a max node inside the
/// search whose board has tile sum S or more backs up best - L (best - mean of the values of its legal moves). The move chosen at a node
/// is unchanged, and values asked from outside the search (the luck block, the root's scores) are the plain best. Off (L = 0) by default.
/// Measured (SPEED.md 2026-11-22 20:37): L = 0.1 at S = 32512, +0.61 +- 0.27 luck-adjusted, +0.53 +- 0.36 plain, 4,000 pairs from 28672,
/// the whole change in the last stage; ungated (S = 0) it loses 27.6 points from an empty board.
pub fn maxlam() -> f64 { static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_MAXLAM").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0)) }
pub fn maxlamlo() -> u64 { static V: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_MAXLAMLO").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0)) }
/// the count a max node of board s records: its number of legal moves, or 0 (no shrink) below G2048_MAXLAMLO
#[inline(always)] pub fn lamgate(s: u64, n: u32) -> u32 { let lo = maxlamlo(); if lo != 0 && crate::net::tile_sum(s) < lo { 0 } else { n } }
#[inline(always)] pub fn lamn(n: u32) -> f64 { if n > 0 { maxlam() } else { 0.0 } }
#[inline(always)] pub fn lam_mix(best: f32, mean: f64, l: f64) -> f32 { (best as f64 - l * (best as f64 - mean)) as f32 }
thread_local! { pub static LASTMEAN: Cell<(f64, u32)> = const { Cell::new((0.0, 0)) }; }

pub const CBITS: u32 = 22;
thread_local! {
    // transposition table: full 64-bit afterstate and depth are stored and compared, so a hit is exact
    static CACHE: RefCell<Vec<(u64, u32, f32)>> = RefCell::new({ TLB.fetch_add(16 << CBITS, std::sync::atomic::Ordering::Relaxed); vec![(u64::MAX, 0, 0.0); 1 << CBITS] });
    static PROB: Cell<f32> = Cell::new(1.0);
    // the network the cached values came from; the table is cleared when a search uses a different one
    static NET_ID: Cell<usize> = Cell::new(0);
    /// also cache leaf values (depth 0), exact and about 1.7x faster; G2048_LEAFCACHE=0 turns it off
    pub static LEAFCACHE: Cell<bool> = Cell::new(std::env::var("G2048_LEAFCACHE").map_or(true, |v| v != "0"));
    /// number of leaf evaluations on this thread (for profiling)
    pub static LEAVES: Cell<u64> = Cell::new(0);
    /// visited marks of the collect pass: (node key, epoch); a collision only means a node is walked twice
    static SEEN: RefCell<(Vec<(u64, u32)>, u32)> = RefCell::new(({ TLB.fetch_add(16 << CBITS, std::sync::atomic::Ordering::Relaxed); vec![(u64::MAX, 0); 1 << CBITS] }, 0));
    static PENDING: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    /// GPU results of the current move: open addressing table of (afterstate, value) at depth GSTOP, empty = u64::MAX
    static GMAP: RefCell<Vec<(u64, f32)>> = RefCell::new(Vec::new());
    static GSTOP: Cell<u32> = Cell::new(u32::MAX);
    /// profiling: seconds in the collect walk, seconds waiting for the GPU, leaves sent to the GPU
    pub static PROF: Cell<(f64, f64, u64)> = Cell::new((0.0, 0.0, 0));
}
/// smallest ply that uses the GPU (env G2048_GPUPLY, default 3)
/// G2048_LEAFMIN=X: a leaf value below X is read as X. Every reward is positive or zero, so the true value of an
/// afterstate is at least 0, and X = 0 is a valid correction of the network (MATH.md Lemma 94).
/// The steering key (technique T5/T6, techniques agent 2026-11-20). The tail is the smallest tile of the chain from the largest
/// tile down (each rank present once). The key is 0 when the largest tile under the tail does not touch the tail, else the length
/// (at most 3) of the falling line that starts there: that tile, a neighbour one rank lower, a neighbour of that one rank lower.
/// techniques agent A, 2026-11-21 (--tfeed): the empty cells in the half of the board away from the chain line. The chain line is
/// the row of the largest tile when the second largest shares that row, else its column; the far half is the two rows (or columns)
/// farthest from that line. Spawns land on empty cells, so empty cells there keep new tiles away from the builder next to the chain.
pub fn far_empty(b: u64) -> u32 {
    let c: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect();
    let m = *c.iter().max().unwrap(); let p = c.iter().position(|&v| v == m).unwrap();
    let m2 = c.iter().filter(|&&v| v < m).max().copied().unwrap_or(0);
    let q = c.iter().position(|&v| v == m2 && m2 > 0).unwrap_or(p);
    let (r, k) = (p / 4, p % 4); let by_row = q / 4 == r && q != p || q % 4 != k;
    (0..16).filter(|&i| c[i] == 0 && if by_row { (i / 4 as usize).abs_diff(r) >= 2 } else { (i % 4).abs_diff(k) >= 2 }).count() as u32
}
pub fn steer_key(b: u64) -> u32 {
    let e = |i: usize| ((b >> (4 * i)) & 15) as u32;
    let nb = |i: usize| -> [Option<usize>; 4] { let (r, k) = (i / 4, i % 4);
        [if r > 0 { Some(i - 4) } else { None }, if r < 3 { Some(i + 4) } else { None }, if k > 0 { Some(i - 1) } else { None }, if k < 3 { Some(i + 1) } else { None }] };
    let cnt = |v: u32| (0..16).filter(|&i| e(i) == v).count();
    let m = (0..16).map(e).max().unwrap(); if m == 0 || cnt(m) != 1 { return 0; }
    let mut v = m; while v > 1 && cnt(v) == 1 { v -= 1; } let tv = v + 1;
    let t = (0..16).find(|&i| e(i) == tv).unwrap();
    let bmax = (0..16).map(e).filter(|&x| x > 0 && x < tv).max().unwrap_or(0); if bmax == 0 { return 0; }
    let Some(mut cur) = nb(t).iter().flatten().copied().find(|&j| e(j) == bmax) else { return 0 };
    let mut l = 1;
    while l < 3 { match nb(cur).iter().flatten().copied().find(|&j| e(j) > 0 && e(j) + 1 == e(cur)) { Some(j) => { cur = j; l += 1; } None => break } }
    l }
/// The corner block (techniques agent 2026-11-20, from the formation of macroxue's player): the largest tile sits in a corner and
/// the 2x2 block at that corner holds the four largest tiles of the board (as a multiset of ranks).
pub fn block4(b: u64) -> bool {
    let e = |i: usize| (b >> (4 * i)) & 15;
    let mut v: Vec<u64> = (0..16).map(e).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); let m = v[0];
    for (c, blk) in [(0usize, [0usize, 1, 4, 5]), (3, [3, 2, 7, 6]), (12, [12, 13, 8, 9]), (15, [15, 14, 11, 10])] {
        if e(c) != m { continue; }
        let mut w: Vec<u64> = blk.iter().map(|&i| e(i)).collect(); w.sort_unstable_by(|x, y| y.cmp(x));
        if w[..] == v[..4] { return true; } }
    false }
/// G2048_LEAFBLK=B:LO:HI (techniques agent A 2026-11-21, plan toward the corner block): a leaf afterstate whose tile sum is in
/// [LO, HI) and whose four largest tiles form the 2x2 corner block (block4) gets +B on its network value. Off (unset): no change.
fn leafblk() -> Option<(f32, u64, u64)> { static L: std::sync::OnceLock<Option<(f32, u64, u64)>> = std::sync::OnceLock::new();
    *L.get_or_init(|| std::env::var("G2048_LEAFBLK").ok().map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) })) }
/// block4 without allocation: the largest tile in a corner, and the 2x2 block there holds the four largest ranks (the block's
/// rank sum equals the sum of the four largest ranks, which for a subset of the board means the same multiset)
#[inline] pub fn block4f(b: u64) -> bool {
    let mut top = [0u64; 4]; let mut m = 0u64;
    for i in 0..16 { let v = (b >> (4 * i)) & 15; if v > m { m = v; }
        if v > top[3] { let mut k = 3; while k > 0 && top[k - 1] < v { top[k] = top[k - 1]; k -= 1; } top[k] = v; } }
    let s4 = top[0] + top[1] + top[2] + top[3]; let e = |i: usize| (b >> (4 * i)) & 15;
    for (c, k) in [(0usize, [0usize, 1, 4, 5]), (3, [3, 2, 7, 6]), (12, [12, 13, 8, 9]), (15, [15, 14, 11, 10])] {
        if e(c) == m && k.iter().map(|&i| e(i)).sum::<u64>() == s4 { return true; } }
    false }
/// the leaf value: the network value with the floor, plus the G2048_LEAFBLK bonus when it is set
/// G2048_LEAFTIGHT=C:HI (techniques agent A 2026-11-21, the open/tight table crossing): a leaf with a tile sum under HI and at most
/// 3 empty cells (read by f94's tight tables 2 to 4 under 30720, the open ones by table 5) gets +C. Off (unset): no change.
fn leaftight() -> Option<(f32, u64)> { static L: std::sync::OnceLock<Option<(f32, u64)>> = std::sync::OnceLock::new();
    *L.get_or_init(|| std::env::var("G2048_LEAFTIGHT").ok().map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap()) })) }
// G2048_LEAFFAR=C:K:LO:HI (techniques agent A, 2026-11-22, macroxue's graded work area): on a leaf with tile sum in [LO, HI) whose
// largest tile sits in a corner with the second largest next to it, the value loses C x |v| per rank by which the largest tile of the
// far line (the row or column opposite the edge that holds the two) exceeds rank K. Off = same bytes.
fn leaffar() -> Option<(f32, u64, u64, u64)> { static L: std::sync::OnceLock<Option<(f32, u64, u64, u64)>> = std::sync::OnceLock::new();
    *L.get_or_init(|| std::env::var("G2048_LEAFFAR").ok().map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap()) })) }
/// the same value from src/repr_far.rs (row tables, 5 ns against 14 ns per leaf with the gate); far_excess_ref is the form it is tested against
#[inline] pub fn far_excess(x: u64, k: u64) -> u64 { crate::repr_far::far_excess(x, k) }
#[inline] pub fn far_excess_ref(x: u64, k: u64) -> u64 {
    let e = |i: usize| (x >> (4 * i)) & 15; let mut mi = 0; for i in 1..16 { if e(i) > e(mi) { mi = i; } }
    let (r0, c0) = (mi / 4, mi % 4); if !((r0 == 0 || r0 == 3) && (c0 == 0 || c0 == 3)) { return 0; }
    let rn = if c0 == 0 { mi + 1 } else { mi - 1 }; let cn = if r0 == 0 { mi + 4 } else { mi - 4 };
    let far = if e(rn) >= e(cn) { (0..4).map(|c| e((3 - r0) * 4 + c)).max().unwrap() } else { (0..4).map(|r| e(r * 4 + (3 - c0))).max().unwrap() };
    far.saturating_sub(k) }
#[inline(always)] fn lv(x: u64, v: f32) -> f32 { let v = v.max(leaf_min());
    let v = match leaffar() { None => v, Some((c, k, lo, hi)) => crate::repr_far::leaf_far(x, v, c, k, lo, hi) };
    let v = match leaftight() { None => v, Some((c, hi)) => { if count_empty(x) <= 3 && (0..16).map(|i| { let r = (x >> (4 * i)) & 15; if r == 0 { 0 } else { 1u64 << r } }).sum::<u64>() < hi { v + c } else { v } } };
    match leafblk() { None => v, Some((bb, lo, hi)) => { let s: u64 = (0..16).map(|i| { let r = (x >> (4 * i)) & 15; if r == 0 { 0 } else { 1u64 << r } }).sum();
        if s >= lo && s < hi && block4f(x) { v + bb } else { v } } } }
#[inline(always)] fn leaf_min() -> f32 { static M: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *M.get_or_init(|| std::env::var("G2048_LEAFMIN").ok().and_then(|v| v.parse().ok()).unwrap_or(f32::NEG_INFINITY)) }
fn gpu_min_ply() -> u32 { std::env::var("G2048_GPUPLY").ok().and_then(|v| v.parse().ok()).unwrap_or(3) }
#[inline(always)] fn slot(a: u64, depth: u32) -> usize {
    ((a ^ (depth as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> (64 - CBITS)) as usize
}
#[inline(always)] fn gslot(a: u64, mask: usize) -> usize { (a.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & mask }
fn gmap_get(a: u64) -> Option<f32> {
    GMAP.with(|m| { let m = m.borrow(); if m.is_empty() { return None; } let mask = m.len() - 1; let mut i = gslot(a, mask);
        loop { let e = m[i]; if e.0 == a { return Some(e.1); } if e.0 == u64::MAX { return None; } i = (i + 1) & mask; } })
}
#[derive(Clone, Copy)]
/// `sq`: an exact squeeze table (src/sq.rs). An afterstate inside the table takes its exact value at any depth.
/// `fast`: `choose` and `scores` use the fast path (small per-thread tables, batched last layer) when there is no GPU
/// and no squeeze table. Same values as the first path when cprob = 0. G2048_FASTSEARCH=0 turns it off.
pub struct Search<'a> { pub net: &'a Net, pub t: &'a Tables, pub cache: bool, pub cprob: f32, pub gpu: Option<&'a GpuLeaf>, pub sq: Option<&'a crate::sq::Sq<'a>>, pub fast: bool, pub danger: f32 }

/// Per-thread state of the fast path. `tt`: chance nodes of depth 1 and more, (afterstate, depth, value). `lc`: leaf
/// values, (afterstate, value bits, 0), or (afterstate, index in `todo`, 1) while its batch is not evaluated yet.
/// A hit compares the full afterstate (and the depth), so the values are exact at any table size, and the tables can
/// be small enough to stay in the L2 cache of the core.
/// bytes and count of fast-path contexts made (architecture agent, scratch measurement)
pub static CTXB: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static TLB: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static CTXN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub struct Ctx { tt: Vec<(u64, u32, f32)>, tsh: u32, lc: Vec<(u64, u32, u32)>, lsh: u32, todo: Vec<u64>, tk: Vec<u8>, tv: Vec<f32>, idx: Vec<u32>, net_id: usize, leaves: u64, fz: u64, fzr: u32, dg: f32 }
impl Ctx {
    fn new(tbits: u32, lbits: u32) -> Self { CTXB.fetch_add((16u64 << tbits) + (16u64 << lbits), std::sync::atomic::Ordering::Relaxed); CTXN.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Ctx { tt: vec![(u64::MAX, 0, 0.0); 1 << tbits], tsh: 64 - tbits, lc: vec![(u64::MAX, 0, 0); 1 << lbits], lsh: 64 - lbits, todo: Vec::with_capacity(128), tk: vec![0; 128], tv: vec![0.0; 128], idx: Vec::new(), net_id: 0, leaves: 0, fz: 0, fzr: 0, dg: 0.0 } }
    fn clear(&mut self) { self.tt.iter_mut().for_each(|e| *e = (u64::MAX, 0, 0.0)); self.lc.iter_mut().for_each(|e| *e = (u64::MAX, 0, 0)); }
}
thread_local! { static FCTX: RefCell<[Option<Box<Ctx>>; 3]> = RefCell::new([None, None, None]); }
thread_local! {
    /// The freeze of the finished chain (technique T1, techniques agent 2026-11-20). (mask, rmin): `mask` has 0xF on the cells
    /// of the chain. In the fast path a move from a board s to x is skipped when it changes a frozen cell, (x ^ s) & mask != 0,
    /// and its reward is under `rmin` (a merge of the cascade is allowed); when every legal move would be skipped, all are
    /// searched. (0, 0) = off, the search is the same as without it. The chance table of the fast path is cleared when the
    /// freeze changes, so a value never mixes two freezes.
    pub static FREEZE: Cell<(u64, u32)> = Cell::new((0, 0));
}
/// table sizes (log2 of the entry counts) of the fast path by search depth class: ply up to 3, 4 and 5, 6 and more.
/// G2048_TTBITS and G2048_LCBITS override them (for tuning).
fn fast_bits(class: usize) -> (u32, u32) {
    static E: std::sync::OnceLock<(Option<u32>, Option<u32>)> = std::sync::OnceLock::new();
    let e = E.get_or_init(|| (std::env::var("G2048_TTBITS").ok().and_then(|v| v.parse().ok()), std::env::var("G2048_LCBITS").ok().and_then(|v| v.parse().ok())));
    // class 1 measured on 6 threads with bt_b (runs/fastbits4.txt, 2026-11-11): 2^18 and 2^22 give 1312 moves per second
    // at 4-ply against 1271 with 2^16 and 2^17, and 65 against 61 at 5-ply (60 against 51 on the idle machine, 8 threads)
    let d = [(12, 13), (18, 22), (19, 20)][class];
    (e.0.unwrap_or(d.0), e.1.unwrap_or(d.1))
}
fn fast_default() -> bool { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var("G2048_FASTSEARCH").map_or(true, |v| v != "0") && std::env::var("G2048_LEAFCACHE").map_or(true, |v| v != "0")) }

impl<'a> Search<'a> {
    pub fn new(net: &'a Net, t: &'a Tables) -> Self { Search { net, t, cache: true, cprob: 0.0, gpu: None, sq: None, fast: fast_default(), danger: 0.0 } }
    /// the leaf value with the danger term (networks agent 2026-11-23, arm (b)): with danger L > 0, a leaf with at most 2 empty cells
    /// is worth v (1 - L D2), D2 = the exact chance of death over the next two spawns with the survival-best move between them
    #[inline(always)] fn lvd(&self, x: u64, v: f32) -> f32 { let v = lv(x, v); if self.danger > 0.0 && count_empty(x) <= 2 { v * (1.0 - self.danger * danger2(self.t, x) as f32) } else { v } }
    #[inline(always)] fn fast_ok(&self) -> bool { self.fast && self.cache && self.gpu.is_none() && self.sq.is_none() }
    fn with_ctx<R>(&self, ply: u32, f: impl FnOnce(&mut Ctx) -> R) -> R {
        FCTX.with(|cell| {
            let mut g = cell.borrow_mut();
            let k = if ply <= 3 { 0 } else if ply <= 5 { 1 } else { 2 };
            let c = g[k].get_or_insert_with(|| { let (tb, lb) = fast_bits(k); Box::new(Ctx::new(tb, lb)) });
            if c.net_id != self.net.id { if c.net_id != 0 { c.clear(); } c.net_id = self.net.id; }
            // a context filled by a searcher with another danger term is cleared first (the --cdanger searcher shares the thread with
            // the 1-ply calls of the main searcher). Danger is 0 everywhere else, so this never fires there and the bytes stay the same.
            if c.dg.to_bits() != self.danger.to_bits() { c.clear(); c.dg = self.danger; }
            let (fm, fr) = FREEZE.with(|x| x.get());
            if fm != c.fz || fr != c.fzr { c.tt.iter_mut().for_each(|e| *e = (u64::MAX, 0, 0.0)); c.fz = fm; c.fzr = fr; }
            let r = f(c);
            LEAVES.with(|l| l.set(l.get() + c.leaves)); c.leaves = 0;
            r
        })
    }
    /// fast path of `best`
    fn fbest(&self, c: &mut Ctx, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        if c.fz != 0 { return self.fbest_fz(c, s, depth, prob); }
        let mut best: Option<(f32, usize)> = None; let (mut ms, mut mn) = (0.0f64, 0u32);
        for d in 0..4 {
            let (x, r) = self.t.mv(s, d);
            if x == s { continue; }
            let v = r as f32 + if depth == 0 { self.fleaf(c, x) } else { self.fchance(c, x, depth, prob) };
            ms += v as f64; mn += 1;
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        if mn > 0 { LASTMEAN.with(|m| m.set((ms / mn as f64, lamgate(s, mn)))); }
        best
    }
    /// the moves of `s` allowed by the freeze (bit d), all legal moves when none is allowed
    #[inline] fn fz_ok(&self, c: &Ctx, s: u64) -> u8 {
        let (mut ok, mut legal) = (0u8, 0u8);
        for d in 0..4 { let (x, r) = self.t.mv(s, d); if x == s { continue; } legal |= 1 << d; if (x ^ s) & c.fz == 0 || r >= c.fzr { ok |= 1 << d; } }
        if ok == 0 { legal } else { ok }
    }
    /// `fbest` under the freeze
    fn fbest_fz(&self, c: &mut Ctx, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        let ok = self.fz_ok(c, s);
        let mut best: Option<(f32, usize)> = None; let (mut ms, mut mn) = (0.0f64, 0u32);
        for d in 0..4 {
            if ok >> d & 1 == 0 { continue; }
            let (x, r) = self.t.mv(s, d);
            let v = r as f32 + if depth == 0 { self.fleaf(c, x) } else { self.fchance(c, x, depth, prob) };
            ms += v as f64; mn += 1;
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        if mn > 0 { LASTMEAN.with(|m| m.set((ms / mn as f64, lamgate(s, mn)))); }
        best
    }
    /// one leaf through the leaf table of the fast path: the same number as net.v(x) with the floor, read from the table
    /// when `flast` or an earlier call has stored it (the proposers of luck ask for the same leaves many times)
    #[inline] fn fleaf(&self, c: &mut Ctx, x: u64) -> f32 {
        let h = (x.wrapping_mul(0x9E3779B97F4A7C15) >> c.lsh) as usize;
        let e = unsafe { c.lc.get_unchecked_mut(h) };
        if e.0 == x && e.2 == 0 { return f32::from_bits(e.1); }
        c.leaves += 1; let v = self.lvd(x, self.net.v(x)); *e = (x, v.to_bits(), 0); v
    }
    /// fast path of `chance` for depth 1 and more. `prob` is the probability of the path from the root (for the pruning).
    fn fchance(&self, c: &mut Ctx, a: u64, depth: u32, prob: f32) -> f32 {
        let depth = if depth > 1 && self.cprob > 0.0 && prob < self.cprob { 1 } else { depth };
        let kd = self.pkey(a, depth, prob);
        let k = ((a ^ (kd as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> c.tsh) as usize;
        let e = unsafe { *c.tt.get_unchecked(k) };
        if e.0 == a && e.1 == kd { return e.2; }
        let v = if depth == 1 { if c.fz != 0 { self.flast_g::<true>(c, a) } else { self.flast_g::<false>(c, a) } } else {
            let ne = count_empty(a);
            if ne == 0 { self.net.v(a) } else {
                let mut sum = 0.0f64;
                for i in 0..16 {
                    if (a >> (4 * i)) & 0xF != 0 { continue; }
                    for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                        let s = a | (tile << (4 * i));
                        let b = self.fbest(c, s, depth - 1, prob * p as f32 / ne as f32);
                        let lm = maxlam(); let b = if lm != 0.0 { b.map(|(v, d)| { let (mm, mn) = LASTMEAN.with(|m| m.get()); (lam_mix(v, mm, lamn(mn)), d) }) } else { b };
                        sum += p * b.map_or(0.0, |(v, _)| v) as f64;
                    }
                }
                (sum / ne as f64) as f32
            }
        };
        if kd != u32::MAX { unsafe { *c.tt.get_unchecked_mut(k) = (a, kd, v); } }
        v
    }
    /// The key of a chance node in the table of the fast path (runs/speed_apply_cprobkey.py). Without pruning: its depth.
    /// With pruning the value of a node of depth 3 and more depends on the path probability through the cuts below it.
    /// Depth 3: its children of depth 2 are cut or not (one bit for the tile 2, one for the tile 4), nothing else below
    /// depends on the probability. Depth 4 to 7: the probability itself (at most 1.0, so its two top bits are free for
    /// the depth). Depth 8 and more: u32::MAX, not stored. `depth` is the depth after the node's own cut.
    #[inline(always)] fn pkey(&self, a: u64, depth: u32, prob: f32) -> u32 {
        if depth < 3 || !(self.cprob > 0.0) { return depth; }
        if depth == 3 { let ne = count_empty(a) as f32;
            return 3 | ((prob * 0.9f64 as f32 / ne < self.cprob) as u32) << 8 | ((prob * 0.1f64 as f32 / ne < self.cprob) as u32) << 9; }
        if depth >= 8 || !(prob <= 1.0) { return u32::MAX; }
        prob.to_bits() | (depth - 4) << 30
    }
    /// a chance node of depth 1: all the leaves under it (up to 120) go through the leaf table, the missing ones are
    /// evaluated in one batch with prefetch, then the same maxima and the same weighted sum as `chance_raw` are taken
    /// FZ: the freeze is on (only the moves of `fz_ok` count in the maxima)
    fn flast_g<const FZ: bool>(&self, c: &mut Ctx, a: u64) -> f32 {
        let ne = count_empty(a);
        if ne == 0 { return self.net.v(a); }
        let mut rs = [0f32; 120]; let mut val = [0f32; 120]; let mut src = [u32::MAX; 120]; let mut cnt = [0u8; 32];
        let (mut n, mut ns) = (0usize, 0usize);
        c.todo.clear();
        // a move keeps the tile sum: every leaf under this node has the tile sum of `a` plus 2 or plus 4
        let ts = crate::net::tile_sum(a); let kk = [self.net.sums_passed(ts + 2) as u8, self.net.sums_passed(ts + 4) as u8];
        let sp = self.t.spawned(a);
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for tile in [1u64, 2u64] {
                let s = a | (tile << (4 * i)); let n0 = n;
                let (x4, r4) = self.t.mv4(&sp, i, tile);
                let ok = if FZ { let (mut ok, mut legal) = (0u8, 0u8);
                    for d in 0..4 { if x4[d] == s { continue; } legal |= 1 << d; if (x4[d] ^ s) & c.fz == 0 || r4[d] >= c.fzr { ok |= 1 << d; } }
                    if ok == 0 { legal } else { ok } } else { 15 };
                for d in 0..4 {
                    let (x, r) = (x4[d], r4[d]);
                    debug_assert_eq!((x, r), self.t.mv_ref(s, d));
                    if x == s { continue; }
                    if FZ && ok >> d & 1 == 0 { continue; }
                    rs[n] = r as f32;
                    let h = (x.wrapping_mul(0x9E3779B97F4A7C15) >> c.lsh) as usize;
                    let e = unsafe { c.lc.get_unchecked_mut(h) };
                    if e.0 == x { if e.2 == 0 { val[n] = f32::from_bits(e.1); } else { src[n] = e.1; } }
                    else { src[n] = c.todo.len() as u32; *e = (x, c.todo.len() as u32, 1); unsafe { *c.tk.get_unchecked_mut(c.todo.len()) = kk[tile as usize - 1]; } c.todo.push(x); }
                    n += 1;
                }
                cnt[ns] = (n - n0) as u8; ns += 1;
            }
        }
        let m = c.todo.len();
        if m > 0 {
            self.net.v_batch_k(&c.todo, Some(&c.tk[..m]), &mut c.tv[..m], &mut c.idx);
            for k in 0..m {
                let v = self.lvd(c.todo[k], c.tv[k]); c.tv[k] = v;
                let x = c.todo[k]; let h = (x.wrapping_mul(0x9E3779B97F4A7C15) >> c.lsh) as usize;
                let e = unsafe { c.lc.get_unchecked_mut(h) };
                if e.0 == x && e.2 == 1 { *e = (x, v.to_bits(), 0); }
            }
            c.leaves += m as u64;
            for j in 0..n { if src[j] != u32::MAX { val[j] = c.tv[src[j] as usize]; } }
        }
        let mut sum = 0.0f64; let mut j = 0; let lm = maxlam();
        for k in 0..ns {
            let mut best: Option<f32> = None; let mut ms = 0.0f64;
            for _ in 0..cnt[k] { let v = rs[j] + val[j]; ms += v as f64; if best.map_or(true, |bv| v > bv) { best = Some(v); } j += 1; }
            if lm != 0.0 { if let Some(bv) = best { best = Some(lam_mix(bv, ms / cnt[k] as f64, lamn(if maxlamlo() != 0 && crate::net::tile_sum(a) + 2 + 2 * ((k & 1) as u64) < maxlamlo() { 0 } else { cnt[k] as u32 }))); } }
            sum += (if k & 1 == 0 { 0.9f64 } else { 0.1f64 }) * best.unwrap_or(0.0) as f64;
        }
        (sum / ne as f64) as f32
    }
    /// clear this thread's transposition table (needed when the network changes between calls)
    pub fn clear_cache() { CACHE.with(|c| c.borrow_mut().iter_mut().for_each(|e| *e = (u64::MAX, 0, 0.0))); }
    fn cached(a: u64, depth: u32) -> Option<f32> {
        CACHE.with(|c| { let e = c.borrow()[slot(a, depth)]; if e.0 == a && e.1 == depth { Some(e.2) } else { None } })
    }
    pub fn chance(&self, a: u64, depth: u32) -> f32 {
        if let Some(q) = self.sq { if let Some(v) = q.leaf(a) { return v; } }
        if depth == 0 && !(self.cache && LEAFCACHE.with(|c| c.get())) { LEAVES.with(|c| c.set(c.get() + 1)); return self.lvd(a, self.net.v(a)); }
        // probability pruning (off when cprob = 0): an unlikely branch is searched only one more ply
        let depth = if depth > 1 && self.cprob > 0.0 && PROB.with(|p| p.get()) < self.cprob { 1 } else { depth };
        if !self.cache { return self.chance_raw(a, depth); }
        if depth == GSTOP.with(|g| g.get()) { if let Some(v) = gmap_get(a) { return v; } }
        if let Some(v) = Self::cached(a, depth) { return v; }
        let v = if depth == 0 { LEAVES.with(|c| c.set(c.get() + 1)); self.lvd(a, self.net.v(a)) } else { self.chance_raw(a, depth) };
        CACHE.with(|c| c.borrow_mut()[slot(a, depth)] = (a, depth, v));
        v
    }
    fn chance_raw(&self, a: u64, depth: u32) -> f32 {
        let ne = count_empty(a);
        if ne == 0 { return self.net.v(a); }   // cannot happen after a legal move; kept total
        let p0 = PROB.with(|c| c.get());
        let mut sum = 0.0f64;
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                let s = a | (tile << (4 * i));
                PROB.with(|c| c.set(p0 * p as f32 / ne as f32));
                let b = self.best(s, depth - 1);
                let lm = maxlam(); let b = if lm != 0.0 { b.map(|(v, d)| { let (mm, mn) = LASTMEAN.with(|m| m.get()); (lam_mix(v, mm, lamn(mn)), d) }) } else { b };
                sum += p * b.map_or(0.0, |(v, _)| v) as f64;
            }
        }
        PROB.with(|c| c.set(p0));
        (sum / ne as f64) as f32
    }
    /// best (reward + value) over the legal moves from board s, searching `depth` more chance layers, and its direction
    pub fn best(&self, s: u64, depth: u32) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None; let (mut ms, mut mn) = (0.0f64, 0u32);
        for d in 0..4 {
            let (x, r) = self.t.mv(s, d);
            if x == s { continue; }
            let v = r as f32 + self.chance(x, depth);
            ms += v as f64; mn += 1;
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        if mn > 0 { LASTMEAN.with(|m| m.set((ms / mn as f64, lamgate(s, mn)))); }
        best
    }
    /// collect pass: the same walk as chance(), recording uncached leaves instead of evaluating them
    fn collect_chance(&self, a: u64, depth: u32, prob: f32, epoch: u32, stop: u32) {
        if let Some(q) = self.sq { if q.leaf(a).is_some() { return; } }   // exact table value, nothing to fetch below
        let depth = if depth > 1 && self.cprob > 0.0 && prob < self.cprob { 1 } else { depth };
        if Self::cached(a, depth).is_some() { return; }
        let seen = SEEN.with(|s| { let mut s = s.borrow_mut(); let k = slot(a, depth);
            let key = a ^ ((depth as u64) << 60).rotate_left(depth);
            if s.0[k] == (key, epoch) { true } else { s.0[k] = (key, epoch); false } });
        if seen { return; }
        let ne = count_empty(a);
        if depth == stop { PENDING.with(|p| p.borrow_mut().push(a)); return; }
        if ne == 0 { return; }
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for (tile, p) in [(1u64, 0.9f32), (2u64, 0.1f32)] {
                let s = a | (tile << (4 * i));
                for d in 0..4 { let (x, _) = self.t.mv(s, d); if x != s { self.collect_chance(x, depth - 1, prob * p / ne as f32, epoch, stop); } }
            }
        }
    }
    /// pick a move with `ply` plies of lookahead (ply 1 = greedy on the afterstate value)
    pub fn choose(&self, b: u64, ply: u32) -> Option<(u64, u32, usize)> {
        if self.fast_ok() { return self.with_ctx(ply, |c| self.fbest(c, b, ply - 1, 1.0)).map(|(_, d)| { let (x, r) = self.t.mv(b, d); (x, r, d) }); }
        PROB.with(|c| c.set(1.0));
        let id = self.net.id;
        if self.cache && NET_ID.with(|c| c.replace(id)) != id { Self::clear_cache(); }
        GSTOP.with(|g| g.set(u32::MAX));
        if let Some(g) = self.gpu { if self.cache && LEAFCACHE.with(|c| c.get()) && ply >= gpu_min_ply() { self.prefetch(g, b, ply); } }
        self.best(b, ply - 1).map(|(_, d)| { let (x, r) = self.t.mv(b, d); (x, r, d) })
    }
    /// start of a search on the first path (no GPU leaves): path probability, tables of this network
    fn prep(&self, prob: f32) {
        assert!(self.gpu.is_none());
        PROB.with(|c| c.set(prob));
        let id = self.net.id;
        if self.cache && NET_ID.with(|c| c.replace(id)) != id { Self::clear_cache(); }
        GSTOP.with(|g| g.set(u32::MAX));
    }
    /// `choose`, and the score (reward + lookahead value) of the move it picks. With a squeeze table it goes
    /// through the first path, where an afterstate inside the table takes its exact value.
    pub fn choose_v(&self, b: u64, ply: u32) -> Option<(u64, u32, usize, f32)> {
        if !self.fast_ok() { self.prep(1.0); return self.best(b, ply - 1).map(|(v, d)| { let (x, r) = self.t.mv(b, d); (x, r, d, v) }); }
        self.with_ctx(ply, |c| self.fbest(c, b, ply - 1, 1.0)).map(|(v, d)| { let (x, r) = self.t.mv(b, d); (x, r, d, v) })
    }
    /// the best score of board `s` with `depth` more chance layers, read through the tables of the `ply`-ply search
    /// (None for a dead board). After a `ply`-ply search of the board before, with ply >= 2, the boards after each
    /// spawn were valued with depth = ply - 2, and this call returns the same number. Fast path only.
    pub fn state_v(&self, s: u64, ply: u32, depth: u32) -> Option<f32> {
        if !self.fast_ok() { self.prep(1.0); return self.best(s, depth).map(|(v, _)| v); }
        self.with_ctx(ply, |c| self.fbest(c, s, depth, 1.0)).map(|(v, _)| v)
    }
    /// `state_v` for a board reached with probability `prob` from the root (it matters only when cprob > 0).
    pub fn state_vp(&self, s: u64, ply: u32, depth: u32, prob: f32) -> Option<f32> {
        if !self.fast_ok() { self.prep(prob); return self.best(s, depth).map(|(v, _)| v); }
        self.with_ctx(ply, |c| self.fbest(c, s, depth, prob)).map(|(v, _)| v)
    }
    /// the value of afterstate `a` with `depth` chance layers (depth >= 1), through the tables of the `ply`-ply search.
    pub fn after_v(&self, a: u64, ply: u32, depth: u32) -> f32 {
        assert!(depth >= 1);
        if !self.fast_ok() { self.prep(1.0); return self.chance(a, depth); }
        self.with_ctx(ply, |c| self.fchance(c, a, depth, 1.0))
    }
    /// the score (reward + value with `ply` plies of lookahead) of each direction, None for an illegal move. CPU only.
    pub fn scores(&self, b: u64, ply: u32) -> [Option<f32>; 4] {
        if self.fast_ok() {
            return self.with_ctx(ply, |c| { let mut o = [None; 4];
                for d in 0..4 { let (x, r) = self.t.mv(b, d); if x != b { o[d] = Some(r as f32 + if ply == 1 { c.leaves += 1; self.lvd(x, self.net.v(x)) } else { self.fchance(c, x, ply - 1, 1.0) }); } }
                o });
        }
        PROB.with(|c| c.set(1.0));
        let id = self.net.id;
        if self.cache && NET_ID.with(|c| c.replace(id)) != id { Self::clear_cache(); }
        GSTOP.with(|g| g.set(u32::MAX));
        let mut o = [None; 4];
        for d in 0..4 { let (x, r) = self.t.mv(b, d); if x != b { o[d] = Some(r as f32 + self.chance(x, ply - 1)); } }
        o
    }
    fn prefetch(&self, g: &GpuLeaf, b: u64, ply: u32) {
        let t0 = std::time::Instant::now();
        let epoch = SEEN.with(|s| { let mut s = s.borrow_mut(); s.1 = s.1.wrapping_add(1).max(1); s.1 });
        PENDING.with(|p| p.borrow_mut().clear());
        // the GPU evaluates whole last chance layers (stop = 1) unless G2048_GPULAYER=0 (leaves only)
        let stop = if ply >= 3 && std::env::var("G2048_GPULAYER").map_or(true, |v| v != "0") { 1 } else { 0 };
        for d in 0..4 { let (x, _) = self.t.mv(b, d); if x != b { self.collect_chance(x, ply - 1, 1.0, epoch, stop); } }
        let leaves = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
        let t1 = std::time::Instant::now();
        let vals = g.eval(stop as usize, leaves.clone());
        PROF.with(|p| { let (a, b, n) = p.get(); p.set((a + (t1 - t0).as_secs_f64(), b + t1.elapsed().as_secs_f64(), n + leaves.len() as u64)); });
        GMAP.with(|m| { let mut m = m.borrow_mut(); let size = (2 * leaves.len()).next_power_of_two().max(1024);
            m.clear(); m.resize(size, (u64::MAX, 0.0)); let mask = size - 1;
            for (&a, &v) in leaves.iter().zip(&vals) { let mut i = gslot(a, mask); while m[i].0 != u64::MAX && m[i].0 != a { i = (i + 1) & mask; } m[i] = (a, v); } });
        GSTOP.with(|g| g.set(stop));
        PENDING.with(|p| { let mut p = p.borrow_mut(); *p = leaves; p.clear(); });
    }
}
#[cfg(test)]
mod block_tests {
    /// block4f (no allocation) gives the same answer as block4 on random boards and on boards built to hold the block
    #[test] fn far_excess_rows() {
        // 14 13 12 11 / . . . . / . . . . / 3 . . . : far row 3 holds a 8 (rank 3), excess over rank 2 is 1
        let b: u64 = 14 | 13 << 4 | 12 << 8 | 11 << 12 | 3 << 48; assert_eq!(super::far_excess(b, 2), 1);
        // the same with the chain down column 0: far column 3 holds the 8 at cell 15
        let c: u64 = 14 | 13 << 16 | 12 << 32 | 11 << 48 | 3 << 60; assert_eq!(super::far_excess(c, 2), 1);
        // largest tile not in a corner: no penalty
        let d: u64 = 14 << 20 | 3 << 48; assert_eq!(super::far_excess(d, 2), 0); }
    #[test] fn block4f_same_as_block4() {
        let mut s = 0x1234_5678_9abc_def0u64; let mut r = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        let mut yes = 0;
        for k in 0..400_000 { let mut b = r();
            if k % 2 == 0 { let c = [0usize, 3, 12, 15][(r() % 4) as usize]; let blk: [usize; 4] = match c { 0 => [0, 1, 4, 5], 3 => [3, 2, 7, 6], 12 => [12, 13, 8, 9], _ => [15, 14, 11, 10] };
                for (j, &i) in blk.iter().enumerate() { b = (b & !(15u64 << (4 * i))) | ((15 - (j as u64 % 3)) << (4 * i)); } }
            let a = super::block4(b); assert_eq!(a, super::block4f(b), "{:016x}", b); yes += a as u32; }
        assert!(yes > 1000);
    }
}

/// D2(x) for the danger term: 1 - the chance of being alive after the next two spawns on afterstate x, with the survival-best move
/// between them (spawn 2 with 0.9, 4 with 0.1, on a uniform empty cell). src/bin/danger.rs computes the same number (623 ns).
pub fn danger2(t: &Tables, x: u64) -> f64 {
    let cells = |y: u64| -> u32 { (0..16).filter(|&i| (y >> (4 * i)) & 15 == 0).count() as u32 };
    let alive = |b: u64| (0..4).any(|d| t.mv(b, d).0 != b);
    let d1 = |y: u64| -> f64 { let n = cells(y); if n == 0 { return 1.0; } let mut dead = 0.0;
        for i in 0..16 { if (y >> (4 * i)) & 15 != 0 { continue; } for (e, p) in [(1u64, 0.9), (2, 0.1)] { if !alive(y | (e << (4 * i))) { dead += p; } } } dead / n as f64 };
    let n = cells(x); if n == 0 { return 1.0; } let mut surv = 0.0;
    for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for (e, p) in [(1u64, 0.9), (2, 0.1)] { let b = x | (e << (4 * i));
        let best = (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else { Some(1.0 - d1(y)) } }).fold(0.0f64, f64::max);
        surv += p * best; } }
    1.0 - surv / n as f64
}
