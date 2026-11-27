import sys
P = '/home/amipo/workspace/Glass-of-water/g2048/src/search.rs'
s = open(P).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:80]); s = s.replace(old, new)
rep("""pub struct Ctx { tt: Vec<(u64, u32, f32)>, tsh: u32, lc: Vec<(u64, u32, u32)>, lsh: u32, todo: Vec<u64>, tk: Vec<u8>, tv: Vec<f32>, idx: Vec<u32>, net_id: usize, leaves: u64 }""",
"""pub struct Ctx { tt: Vec<(u64, u32, f32)>, tsh: u32, lc: Vec<(u64, u32, u32)>, lsh: u32, todo: Vec<u64>, tk: Vec<u8>, tv: Vec<f32>, idx: Vec<u32>, net_id: usize, leaves: u64, fz: u64, fzr: u32 }""")
rep("""idx: Vec::new(), net_id: 0, leaves: 0 } }""", """idx: Vec::new(), net_id: 0, leaves: 0, fz: 0, fzr: 0 } }""")
rep("""thread_local! { static FCTX: RefCell<[Option<Box<Ctx>>; 3]> = RefCell::new([None, None, None]); }""",
"""thread_local! { static FCTX: RefCell<[Option<Box<Ctx>>; 3]> = RefCell::new([None, None, None]); }
thread_local! {
    /// The freeze of the finished chain (technique T1, techniques agent 2026-11-20). (mask, rmin): `mask` has 0xF on the cells
    /// of the chain. In the fast path a move from a board s to x is skipped when it changes a frozen cell, (x ^ s) & mask != 0,
    /// and its reward is under `rmin` (a merge of the cascade is allowed); when every legal move would be skipped, all are
    /// searched. (0, 0) = off, the search is the same as without it. The chance table of the fast path is cleared when the
    /// freeze changes, so a value never mixes two freezes.
    pub static FREEZE: Cell<(u64, u32)> = Cell::new((0, 0));
}""")
rep("""            if c.net_id != self.net.id { if c.net_id != 0 { c.clear(); } c.net_id = self.net.id; }
            let r = f(c);""",
"""            if c.net_id != self.net.id { if c.net_id != 0 { c.clear(); } c.net_id = self.net.id; }
            let (fm, fr) = FREEZE.with(|x| x.get());
            if fm != c.fz || fr != c.fzr { c.tt.iter_mut().for_each(|e| *e = (u64::MAX, 0, 0.0)); c.fz = fm; c.fzr = fr; }
            let r = f(c);""")
rep("""    fn fbest(&self, c: &mut Ctx, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None;""",
"""    fn fbest(&self, c: &mut Ctx, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        if c.fz != 0 { return self.fbest_fz(c, s, depth, prob); }
        let mut best: Option<(f32, usize)> = None;""")
rep("""    /// one leaf through the leaf table of the fast path""",
"""    /// the moves of `s` allowed by the freeze (bit d), all legal moves when none is allowed
    #[inline] fn fz_ok(&self, c: &Ctx, s: u64) -> u8 {
        let (mut ok, mut legal) = (0u8, 0u8);
        for d in 0..4 { let (x, r) = self.t.mv(s, d); if x == s { continue; } legal |= 1 << d; if (x ^ s) & c.fz == 0 || r >= c.fzr { ok |= 1 << d; } }
        if ok == 0 { legal } else { ok }
    }
    /// `fbest` under the freeze
    fn fbest_fz(&self, c: &mut Ctx, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        let ok = self.fz_ok(c, s);
        let mut best: Option<(f32, usize)> = None;
        for d in 0..4 {
            if ok >> d & 1 == 0 { continue; }
            let (x, r) = self.t.mv(s, d);
            let v = r as f32 + if depth == 0 { self.fleaf(c, x) } else { self.fchance(c, x, depth, prob) };
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        best
    }
    /// one leaf through the leaf table of the fast path""")
rep("""        let v = if depth == 1 { self.flast(c, a) } else {""", """        let v = if depth == 1 { if c.fz != 0 { self.flast_g::<true>(c, a) } else { self.flast_g::<false>(c, a) } } else {""")
rep("""    fn flast(&self, c: &mut Ctx, a: u64) -> f32 {""", """    /// FZ: the freeze is on (only the moves of `fz_ok` count in the maxima)
    fn flast_g<const FZ: bool>(&self, c: &mut Ctx, a: u64) -> f32 {""")
rep("""                let (x4, r4) = self.t.mv4(&sp, i, tile);
                for d in 0..4 {
                    let (x, r) = (x4[d], r4[d]);
                    debug_assert_eq!((x, r), self.t.mv_ref(s, d));
                    if x == s { continue; }""",
"""                let (x4, r4) = self.t.mv4(&sp, i, tile);
                let ok = if FZ { let (mut ok, mut legal) = (0u8, 0u8);
                    for d in 0..4 { if x4[d] == s { continue; } legal |= 1 << d; if (x4[d] ^ s) & c.fz == 0 || r4[d] >= c.fzr { ok |= 1 << d; } }
                    if ok == 0 { legal } else { ok } } else { 15 };
                for d in 0..4 {
                    let (x, r) = (x4[d], r4[d]);
                    debug_assert_eq!((x, r), self.t.mv_ref(s, d));
                    if x == s { continue; }
                    if FZ && ok >> d & 1 == 0 { continue; }""")
open(P, 'w').write(s)

P = '/home/amipo/workspace/Glass-of-water/g2048/src/bin/luck.rs'
s = open(P).read()
rep("""fn main() {
    g2048::fastgpu::flight_pool();""",
"""/// T1 (techniques agent 2026-11-20): the finished chain of board b. The largest tile must be in a corner. From it the ranks
/// m, m - 1, m - 2, ... are taken while each is on the board exactly once, is at least 2^floor, and its cell touches a cell
/// already taken. The nibble mask of these cells, or 0 when fewer than `minlen` are taken.
fn chain_mask(b: u64, floor: u64, minlen: usize) -> u64 {
    let e = |i: usize| (b >> (4 * i)) & 15;
    let m = (0..16).map(e).max().unwrap();
    if ![0usize, 3, 12, 15].iter().any(|&i| e(i) == m) || (0..16).filter(|&i| e(i) == m).count() != 1 { return 0; }
    let mut mask = 0u64; let mut n = 0usize; let mut v = m;
    while v >= floor && v > 0 {
        let cs: Vec<usize> = (0..16).filter(|&i| e(i) == v).collect();
        if cs.len() != 1 { break; }
        let i = cs[0]; let (r, k) = (i / 4, i % 4);
        let touch = n == 0 || (r > 0 && (mask >> (4 * (i - 4))) & 15 != 0) || (r < 3 && (mask >> (4 * (i + 4))) & 15 != 0)
            || (k > 0 && (mask >> (4 * (i - 1))) & 15 != 0) || (k < 3 && (mask >> (4 * (i + 1))) & 15 != 0);
        if !touch { break; }
        mask |= 0xF << (4 * i); n += 1; v -= 1; }
    if n >= minlen { mask } else { 0 } }
fn main() {
    g2048::fastgpu::flight_pool();""")
rep("""    let plyempty: Vec<(u32, u32)> = opt("--plyempty")""",
"""    // --tfreeze FLOOR:MINLEN[:SUM] (technique T1, techniques agent 2026-11-20): from a tile sum of SUM (default 0), on a board whose
    // finished chain (fn chain_mask) holds MINLEN tiles or more, the search never moves a tile of the chain except by a merge
    // of at least 2^(FLOOR+1) points (the cascade), unless no other move is legal. Inside the look-ahead too.
    let tfreeze: Option<(u64, usize, u64)> = opt("--tfreeze").map(|x| { let p: Vec<u64> = x.split(':').map(|v| v.parse().unwrap()).collect(); (p[0], p[1] as usize, p.get(2).copied().unwrap_or(0)) });
    let tfn = AtomicU64::new(0);
    // --tend SUM:PLY:CPROB (with T1, techniques agent 2026-11-20): from a tile sum of SUM the board is searched PLY plies deep
    // (at least the ply of the other rules) with the cut CPROB, by a second searcher. PLY must be 6 or more, so that its tables
    // (the class of 6 plies and more) are never shared with the searches of another cut.
    let tend: Option<(u64, u32, f32)> = opt("--tend").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    if let Some((_, tp, _)) = tend { assert!(tp >= 6, "--tend: PLY must be 6 or more"); }
    let ten = AtomicU64::new(0);
    let plyempty: Vec<(u32, u32)> = opt("--plyempty")""")
rep("""        let s = g2048::fastgpu::GS::new(s, flight);
        let (mut rng, mut b) = match &pool {""",
"""        let s = g2048::fastgpu::GS::new(s, flight);
        let s_end = tend.map(|(_, _, c)| { let mut e = Search::new(&net, &t); e.cprob = c; e.sq = sq.as_ref(); g2048::fastgpu::GS::new(e, None) });
        let (mut rng, mut b) = match &pool {""")
rep("""            let od = plyover.is_some() && g2048::net::overdue(b); let ply = if od { plyover.unwrap() } else { ply };""",
"""            let od = plyover.is_some() && g2048::net::overdue(b); let ply = if od { plyover.unwrap() } else { ply };
            let (s, ply) = match (&tend, &s_end) { (Some((ts, tp, _)), Some(se)) if sum >= *ts => { ten.fetch_add(1, Relaxed); (se, (*tp).max(ply)) }, _ => (&s, ply) };
            if let Some((fl, ml, fs)) = tfreeze { let m = if sum >= fs { chain_mask(b, fl, ml) } else { 0 };
                if m != 0 { tfn.fetch_add(1, Relaxed); }
                g2048::search::FREEZE.with(|f| f.set(if m == 0 { (0, 0) } else { (m, 1u32 << (fl + 1)) })); }""")
open(P, 'w').write(s)
print("patched")
