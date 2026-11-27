# prune_patch.py FILE: add a counting mode to a copy of rails.rs (--prunecount): on every board of the games, the look-ahead
# is run twice more with a per-board table, once in full and once with exact alpha pruning at the chance nodes (Star1,
# Ballard 1983) for several upper bounds of the score, and the work is counted. Nothing of the play changes.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:80]; s = s.replace(old, new)
rep("static PST:", r'''static PC: [std::sync::atomic::AtomicU64; 40] = [const { std::sync::atomic::AtomicU64::new(0) }; 40];
#[derive(Default)] struct PStat { terms: u64, scores: u64, nodes: u64, cuts: u64, viol: u64 }
struct PMemo { ex: std::collections::HashMap<(Board, usize), f64>, fl: std::collections::HashMap<(Board, usize), f64> }
fn tsum16(x: Board) -> f64 { (0..16).map(|i| val(cell(x, i))).sum::<u64>() as f64 }
impl Player {
    /// the chance node (a, n) of the look-ahead: Some(value), the same f64 as ahead_f(a, n), or None when the value is
    /// proved to be under alpha. (ua, uk): every score under this node is at most ua * (tile sum of the leaf) + uk.
    fn pa(&self, a: Board, n: usize, alpha: f64, ua: f64, uk: f64, order: bool, st: &mut PStat, memo: &mut PMemo) -> Option<f64> {
        const EPS: f64 = 1e-6;
        let alpha = if ua == 0.0 { f64::MIN } else { alpha };   // ua = 0: the full look-ahead, no pruning anywhere
        if let Some(&v) = memo.ex.get(&(a, n)) { return Some(v); }
        if let Some(&f) = memo.fl.get(&(a, n)) { if f <= alpha { return None; } }
        st.nodes += 1;
        let skip4 = self.tiles_ahead + 1 - n.min(self.tiles_ahead) >= self.no4;
        let leafmode = n <= 1 || count_empty(a) as u64 > self.deep_empties;
        let u = ua * (tsum16(a) + 4.0 * n.max(1) as f64) + uk;
        let sp = self.t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);
        let tiles: &[(u64, f64)] = if skip4 { &[(1, 1.0)] } else { &[(1, 0.9), (2, 0.1)] };
        let wall = count_empty(a) as f64; let mut done = 0f64;   // total weight of the new tiles: one per empty cell
        for i in 0..16 { if cell(a, i) != 0 { continue; } for &(e, w) in tiles { let b2 = a | e << (4 * i); tot += w;
            let rest = wall - done;   // weight of the terms not yet valued, this one included
            if alpha > f64::MIN && (sum + rest * u) / wall < alpha - EPS { st.cuts += 1; let f = memo.fl.entry((a, n)).or_insert(alpha); if alpha < *f { *f = alpha; } return None; }
            done += w; st.terms += 1;
            let (x, _) = self.t.mv4(&sp, i, e); let (al, nr) = self.kept(b2, &x); if al == 0 { continue; }
            let pen = if nr == 0 { self.off } else if nr == 1 { self.off1 } else { 1.0 };
            // the best reply must be above ca0 for this node to reach alpha, whatever the other new tiles bring
            let ca0 = if alpha > f64::MIN && pen > 0.0 { ((alpha - EPS) * wall - sum - (rest - w) * u) / (w * pen) } else { f64::MIN };
            let mut ds: Vec<usize> = Vec::new(); let mut m = al; while m != 0 { ds.push(m.trailing_zeros() as usize); m &= m - 1; }
            if order && !leafmode { ds.sort_by(|&p, &q| self.score4(x[q]).partial_cmp(&self.score4(x[p])).unwrap()); }
            let mut best = f64::MIN;
            for &d in &ds { if leafmode { st.scores += 1; let v = self.score4(x[d]); if v > u { st.viol += 1; } best = f64::max(best, v); }
                else { let ca = if ua == 0.0 { f64::MIN } else { f64::max(ca0, best) }; if let Some(v) = self.pa(x[d], n - 1, ca, ua, uk, order, st, memo) { best = f64::max(best, v); } } }
            if alpha > f64::MIN && best <= ca0 { st.cuts += 1; let f = memo.fl.entry((a, n)).or_insert(alpha); if alpha < *f { *f = alpha; } return None; }
            sum += w * if nr == 0 { self.off * best } else if nr == 1 { self.off1 * best } else { best }; } }
        let v = if tot > 0.0 { sum / tot } else { self.score4(a) };
        memo.ex.insert((a, n), v); Some(v)
    }
    /// the move choice among the rail moves by the look-ahead, with the pruning (prune) or in full: (index of the move, work)
    fn choose_sim(&self, b: Board, prune: bool, ua: f64, uk: f64, order: bool) -> (usize, PStat) {
        let cand = self.allowed(b); let mut st = PStat::default(); let mut memo = PMemo { ex: Default::default(), fl: Default::default() };
        let (mut bi, mut bs) = (0usize, f64::MIN);
        for (k, &(_, a)) in cand.iter().enumerate() { let alpha = if prune { bs } else { f64::MIN };
            if let Some(s) = self.pa(a, self.tiles_ahead, alpha, ua, uk, order, &mut st, &mut memo) { if s > bs { bs = s; bi = k; } } }
        (bi, st)
    }
    /// an upper bound of the mass of touching twins on any board within `k` moves and `spawns` new tiles of board b
    fn pair_bound(&self, b: Board, k: usize, spawns: usize) -> f64 {
        let mut c = [0u64; 18]; for i in 0..16 { c[cell(b, i) as usize] += 1; } c[0] = 0; c[1] += spawns as u64; c[2] += spawns as u64;
        for _ in 0..k { let mut d = c; for e in 2..17 { d[e] = c[e] + c[e - 1] / 2; } c = d; }
        const P: [u64; 17] = [0, 0, 1, 2, 4, 5, 7, 8, 10, 12, 13, 15, 17, 18, 20, 22, 24];
        (1..17).map(|e| (1u64 << e) * P[(c[e] as usize).min(16)]).sum::<u64>() as f64
    }
    fn prune_count(&self, b: Board) {
        if self.allowed(b).is_empty() { return; }
        let n = self.tiles_ahead; let kemp = 16.0 * self.wempabs;
        let extra = 1.0 + self.wemp + self.wsh + 3.0 * self.w14 / 64.0 + (self.w16 + self.w18) / 4.0;
        let (i0, s0) = self.choose_sim(b, false, 0.0, 0.0, false);
        let add = |k: usize, s: &PStat| { PC[k].fetch_add(s.terms, std::sync::atomic::Ordering::Relaxed); PC[k + 1].fetch_add(s.scores, std::sync::atomic::Ordering::Relaxed); PC[k + 2].fetch_add(s.nodes, std::sync::atomic::Ordering::Relaxed); PC[k + 3].fetch_add(s.viol, std::sync::atomic::Ordering::Relaxed); };
        add(0, &s0);
        let pb = self.pair_bound(b, n + 1, n);
        let variants = [(extra + 2.0 * self.wpair, kemp, false), (extra, self.wpair * pb + kemp, false), (extra, self.wpair * pb + kemp, true), (extra, kemp, false), (0.9 * extra, 0.0, false)];
        for (vi, &(ua, uk, order)) in variants.iter().enumerate() { let (i1, s1) = self.choose_sim(b, true, ua, uk, order); add(4 + 4 * vi, &s1);
            if i1 != i0 { PC[30 + vi].fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
        PC[39].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}
static PST:''')
rep("            let Some(fd) = p.choose(fb) else { break };", "            if prunecount { p.prune_count(fb); }\n            let Some(fd) = p.choose(fb) else { break };")
rep("    let slow = std::env::args().any(|x| x == \"--slow\");", "    let slow = std::env::args().any(|x| x == \"--slow\"); let prunecount = std::env::args().any(|x| x == \"--prunecount\");")
rep("    let n = res.len() as f64; println!(\"rails v{}", r'''    if prunecount { let c: Vec<f64> = PC.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); let mv = c[39];
        eprintln!("prunecount: {} boards | full look-ahead: {:.0} boards after a new tile, {:.0} scores, {:.0} nodes per move", mv, c[0] / mv, c[1] / mv, c[2] / mv);
        for (vi, name) in ["bound (1 + 2 wpair) S + 16 wempabs (holds for any board)", "bound S + wpair * twins reachable + 16 wempabs", "the same, replies ordered by their score", "bound S + 16 wempabs (NOT proved: no twins)", "bound 0.9 S (NOT a bound: for the trend)"].iter().enumerate() { let k = 4 + 4 * vi;
            eprintln!("   {:58}: {:6.0} boards after a new tile ({:.3} of full), {:6.0} scores ({:.3}), {:5.0} nodes | scores above the bound: {} | other move chosen: {}", name, c[k] / mv, c[k] / c[0], c[k + 1] / mv, c[k + 1] / c[1], c[k + 2] / mv, c[k + 3], c[30 + vi]); } }
    let n = res.len() as f64; println!("rails v{}''')
open(p, 'w').write(s)
