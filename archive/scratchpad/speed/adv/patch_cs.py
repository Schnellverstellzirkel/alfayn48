# architecture agent 2026-11-24: the chain-store move advisor (G2048_CHAINSTORE) in luck.rs and the 2-ply read in chainstore.rs
import sys
root = sys.argv[1]
def sub(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        n = s.count(old); assert n == 1, (path, n, old[:80]); s = s.replace(old, new)
    open(path, 'w').write(s)
cs_add = r'''    /// `leaf`, with None where no stored value reads the board (`leaf` reads 0 there); a dead board is Some(0)
    #[inline] pub fn leaf_found(&self, b: u64, l0: usize) -> Option<f32> {
        if !has_move(b) { return Some(0.0); }
        let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;
        loop { let s = self.sc.get(l)?; if !s.present { return None; }
            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);
            if j == 0 || (lab && near) { if let Some(v) = s.get(self.canon(b)) { return Some(v); } let (k1, k2) = self.bagkey(b, g); return s.bag(k1, k2); }
            if near { if let Some(v) = s.get(self.canon(b)) { return Some(v); } }
            b = shift(b, j); l += 1; } }
    /// the 2-ply read of a board to move at scale l0 of the Full scheme, as data's repr_store2ply: per move, the expectation over
    /// the spawns (2 at 0.9, 4 at 0.1, cells in order) of the leaf values; 1 when the afterstate holds 2^(15-l0) or the dup cascade
    /// from 2^(10-l0); -1 for an illegal move. Second array: the spawn weight that a stored value reads (1 for won and illegal moves).
    pub fn moves2(&self, b: u64, l0: usize, mv: impl Fn(u64, usize) -> u64) -> ([f64; 4], [f64; 4]) {
        let (target, dup) = (15 - l0 as u64, 10 - l0 as u64); let (mut q, mut f) = ([-1f64; 4], [1f64; 4]);
        for d in 0..4 { let a = mv(b, d); if a == b { continue; }
            if (0..16).any(|i| (a >> (4 * i)) & 15 == target) || crate::blku::doubled_t(a, dup, target) { q[d] = 1.0; continue; }
            let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64; let (mut s, mut w) = (0f64, 0f64);
            for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; }
                for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { if let Some(v) = self.leaf_found(a | tile << (4 * i), l0) { s += p / ne * v as f64; w += p / ne; } } }
            q[d] = s; f[d] = w; }
        (q, f) }
    /// where a leaf would be read
'''
sub(f'{root}/src/chainstore.rs', [("    /// where a live board is read, with no memory access", cs_add + "    /// where a live board is read, with no memory access")])
L = f'{root}/src/bin/luck.rs'
load_old = "    let ucnt: Vec<(AtomicU64, AtomicU64)> = umasks.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();\n"
load_new = load_old + r'''    // G2048_CHAINSTORE=PATH:I (architecture agent 2026-11-24, coordinator's order): a chain store (src/chainstore.rs) in place of
    // the I-th --umask table's mask. On a board where that table is the first to advise and the store holds the board, the move
    // is the best 2-ply move over the store's values (children it does not hold read 0, as data's repr_store2ply), when that
    // best value is above 0. Elsewhere the search decides over every legal move, at the table's depth (the table's mask is not read;
    // the boards where it allows every legal move are played as without the store, and no lower table is asked in its place).
    // G2048_CSCHECK=1: the store's move is found and compared, the table's move is played (the bytes of the run without the store).
    // G2048_CSDUMP=1: one line for each board where the store's move is not one the table allows.
    let chainstore: Option<(g2048::chainstore::ChainStore, usize)> = std::env::var("G2048_CHAINSTORE").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_CHAINSTORE=PATH:I");
        let cs = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().unwrap(); assert!(i < umasks.len(), "G2048_CHAINSTORE: no --umask table {i}");
        let (h, bg, n) = cs.bytes(); println!("luck | G2048_CHAINSTORE {p}: {n} boards, {h} bytes of hash and values, {bg} of bags, in place of --umask {i}"); (cs, i) });
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1"); let csdump = std::env::var("G2048_CSDUMP").map_or(false, |v| v == "1");
    // 0 advised by the table, 1 held by the store, 2 answered, 3 full (every legal move's children read), 4 answered and allowed,
    // 5 full and allowed, 6 answered and the table's played move, 7 full and the table's played move, 8 value given up on full boards
    // where the move is not allowed (1e-9 units), 9 store moves played, 10 boards passed on (not held or not answered)
    let csc: Vec<AtomicU64> = (0..11).map(|_| AtomicU64::new(0)).collect();
'''
hdr_old = "            if pm.is_none() && !loff { if let Some((li, adv)) = umasks.iter().enumerate().filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (li, x))) {\n"
hdr_new = r'''            let umadv = if pm.is_none() && !loff { umasks.iter().enumerate().filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (li, x))) } else { None };
            let mut cschk: Option<(usize, bool)> = None;
            let umadv = match (umadv, &chainstore) { (Some((li, adv)), Some((cs, ci))) if li == *ci => { csc[0].fetch_add(1, Relaxed);
                    let held = cs.sc[0].get(cs.canon(b)).is_some(); let mut ans: Option<(usize, bool)> = None;
                    if held { csc[1].fetch_add(1, Relaxed); let (q, f) = cs.moves2(b, 0, |x, d| t.mv(x, d).0); let mut bd = 4usize;
                        for d in 0..4 { if q[d] >= 0.0 && (bd == 4 || q[d] > q[bd]) { bd = d; } }
                        if bd < 4 && q[bd] > 0.0 { let full = (0..4).all(|d| f[d] >= 1.0 - 1e-9); csc[2].fetch_add(1, Relaxed); if full { csc[3].fetch_add(1, Relaxed); }
                            let al = adv[bd]; if al { csc[4].fetch_add(1, Relaxed); if full { csc[5].fetch_add(1, Relaxed); } }
                            if full && !al { let qa = (0..4).filter(|&d| adv[d] && q[d] >= 0.0).map(|d| q[d]).fold(f64::MIN, f64::max); if qa > f64::MIN { csc[8].fetch_add(((q[bd] - qa).max(0.0) * 1e9) as u64, Relaxed); } }
                            if csdump && !al { println!("csdump {} {} {:016x} {} {} q {:.6} {:.6} {:.6} {:.6} f {:.4} {:.4} {:.4} {:.4}", g, moves, b, (0..4).fold(0, |m, d| m | ((adv[d] as u32) << d)), bd, q[0], q[1], q[2], q[3], f[0], f[1], f[2], f[3]); }
                            ans = Some((bd, full)); } }
                    if cscheck { cschk = ans; Some((li, adv)) }
                    else { match ans { Some((d, _)) => { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; uli = li as u8; csc[9].fetch_add(1, Relaxed); None }
                        None => { csc[10].fetch_add(1, Relaxed); Some((li, [true; 4])) } } } }
                (x, _) => x };
            if let Some((li, adv)) = umadv {
'''
end_old = "                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); fum = true; uli = li as u8; ucnt[li].0.fetch_add(1, Relaxed); if nd != bd { uch = true; ucnt[li].1.fetch_add(1, Relaxed); } } } } }\n"
end_new = "                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); fum = true; uli = li as u8; ucnt[li].0.fetch_add(1, Relaxed); if nd != bd { uch = true; ucnt[li].1.fetch_add(1, Relaxed); } } } }\n" + \
  "            if let (Some((d, full)), Some((z, _))) = (cschk, pm) { if t.mv(b, d).0 == z { csc[6].fetch_add(1, Relaxed); if full { csc[7].fetch_add(1, Relaxed); } } }\n"
pr_old = "    for (i, c) in ucnt.iter().enumerate() { println!(\"luck | --umask {}: {} moves with advice, {} changed\", i, c.0.load(Relaxed), c.1.load(Relaxed)); }\n"
pr_new = pr_old + r'''    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_CHAINSTORE{}: {} boards advised by the table, {} held by the store, {} answered ({} full), the move allowed on {} ({} of the full), the table's played move on {} ({} of the full), value given up on full boards {:.6}; store moves played {}, boards passed on {}",
            if cscheck { " (check: the table's moves played)" } else { "" }, c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8] as f64 * 1e-9, c[9], c[10]); }
'''
sub(L, [(load_old, load_new), (hdr_old, hdr_new), (end_old, end_new), (pr_old, pr_new)])
print("patched")
