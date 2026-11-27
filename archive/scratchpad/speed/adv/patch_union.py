# architecture agent 2026-11-24 (coordinator: the union chain store as the advisor): several member tables, the chain's own "held"
# test (a stored value at the scale the board resolves to, through the gap shift), per-table counts, and a moves2 check in chainstore check
import sys
root = sys.argv[1]
def sub(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        n = s.count(old); assert n == 1, (path, n, old[:80]); s = s.replace(old, new)
    open(path, 'w').write(s)
sub(f'{root}/src/chainstore.rs', [("    /// the 2-ply read of a board to move at scale l0 of the Full scheme,",
 "    /// the store holds a board to move: the scale it resolves to (through the gap shift, as `leaf`) has its value stored; a bag\n"
 "    /// read does not count, and a dead board is not held\n"
 "    #[inline] pub fn held(&self, b: u64, l0: usize) -> bool {\n"
 "        if !has_move(b) { return false; }\n"
 "        let (mut b, mut l) = (b, l0); let lab = self.scheme == 1;\n"
 "        loop { let Some(s) = self.sc.get(l) else { return false }; if !s.present { return false; }\n"
 "            let g = s.g; let last = l + 1 == self.sc.len(); let j = lowest_missing(b, g); let near = j != 0 && (last || g - j <= self.d);\n"
 "            if j == 0 || (lab && near) { return s.get(self.canon(b)).is_some(); }\n"
 "            if near && s.get(self.canon(b)).is_some() { return true; }\n"
 "            b = shift(b, j); l += 1; } }\n"
 "    /// the 2-ply read of a board to move at scale l0 of the Full scheme,")])
L = f'{root}/src/bin/luck.rs'
sub(L, [
 ("    // G2048_CHAINSTORE=PATH:I (architecture agent 2026-11-24, coordinator's order): a chain store (src/chainstore.rs) in place of\n    // the I-th --umask table's mask. On a board where that table is the first to advise and the store holds the board, the move\n",
  "    // G2048_CHAINSTORE=PATH:I[,J...] (architecture agent 2026-11-24, coordinator's order): a chain store (src/chainstore.rs) in place of\n    // the masks of the listed --umask tables (the union's members). On a board where a listed table is the first to advise and the\n    // store holds the board (a stored value at the scale it resolves to through the gap shift; a bag read does not count), the move\n"),
 ("    let chainstore: Option<(g2048::chainstore::ChainStore, usize)> = std::env::var(\"G2048_CHAINSTORE\").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect(\"G2048_CHAINSTORE=PATH:I\");\n        let cs = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().unwrap(); assert!(i < umasks.len(), \"G2048_CHAINSTORE: no --umask table {i}\");\n        let (h, bg, n) = cs.bytes(); println!(\"luck | G2048_CHAINSTORE {p}: {n} boards, {h} bytes of hash and values, {bg} of bags, in place of --umask {i}\"); (cs, i) });\n",
  "    let chainstore: Option<(g2048::chainstore::ChainStore, Vec<usize>)> = std::env::var(\"G2048_CHAINSTORE\").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect(\"G2048_CHAINSTORE=PATH:I[,J...]\");\n        let cs = g2048::chainstore::ChainStore::load(p).unwrap(); let ix: Vec<usize> = i.split(',').map(|x| x.parse().expect(\"G2048_CHAINSTORE: table numbers\")).collect();\n        for &i in &ix { assert!(i < umasks.len(), \"G2048_CHAINSTORE: no --umask table {i}\"); }\n        let (h, bg, n) = cs.bytes(); println!(\"luck | G2048_CHAINSTORE {p}: {n} boards in {} scales, {h} bytes of hash and values, {bg} of bags, in place of --umask {ix:?}\", cs.sc.len()); (cs, ix) });\n    let cst: Vec<(AtomicU64, AtomicU64)> = umasks.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();   // per table: advised, answered by the store\n"),
 ("            let umadv = match (umadv, &chainstore) { (Some((li, adv)), Some((cs, ci))) if li == *ci => { csc[0].fetch_add(1, Relaxed);\n                    let held = cs.sc[0].get(cs.canon(b)).is_some(); let mut ans: Option<(usize, bool)> = None;\n",
  "            let umadv = match (umadv, &chainstore) { (Some((li, adv)), Some((cs, ci))) if ci.contains(&li) => { csc[0].fetch_add(1, Relaxed); cst[li].0.fetch_add(1, Relaxed);\n                    let held = cs.held(b, 0); let mut ans: Option<(usize, bool)> = None;\n"),
 ("                            ans = Some((bd, full)); } }\n", "                            ans = Some((bd, full)); cst[li].1.fetch_add(1, Relaxed); } }\n"),
 ("    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();\n",
  "    if let Some((_, ix)) = &chainstore { for &i in ix { println!(\"luck | G2048_CHAINSTORE --umask {i}: {} boards advised, {} answered by the store\", cst[i].0.load(Relaxed), cst[i].1.load(Relaxed)); } }\n    if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();\n"),
])
B = f'{root}/src/bin/chainstore.rs'
sub(B, [
 ("            let (mut reads, mut diff, mut dec, mut decdiff, mut maxd) = (0u64, 0u64, 0u64, 0u64, 0f64);",
  "            let (mut reads, mut diff, mut dec, mut decdiff, mut maxd) = (0u64, 0u64, 0u64, 0u64, 0f64); let (mut m2d, mut m2m) = (0u64, 0u64);"),
 ("                    if qa.iter().any(|&x| x >= 0.0) { dec += 1; if argmax(&qa) != argmax(&qb) { decdiff += 1; } } }\n",
  "                    if qa.iter().any(|&x| x >= 0.0) { dec += 1; if argmax(&qa) != argmax(&qb) { decdiff += 1; } }\n"
  "                    // the play read (ChainStore::moves2, as the luck advisor calls it) must give the same sums as this loop\n"
  "                    let (qm, _) = st.moves2(b, l, |x, d| t.mv(x, d).0); if (0..4).any(|d| qm[d].to_bits() != qb[d].to_bits()) { m2d += 1; } if argmax(&qm) != argmax(&qb) { m2m += 1; } }\n"),
 ("            println!(\"check: {reads} child reads, {diff} differ from repr_store2ply's read (largest {maxd:.3e}); {dec} decisions, {decdiff} with another move; {:.0} s\", t0.elapsed().as_secs_f64());\n",
  "            println!(\"check: {reads} child reads, {diff} differ from repr_store2ply's read (largest {maxd:.3e}); {dec} decisions, {decdiff} with another move; {:.0} s\", t0.elapsed().as_secs_f64());\n"
  "            println!(\"moves2 (the play read): {m2d} roots with a move value other than the store's sums, {m2m} with another move\");\n"),
])
print("patched")
