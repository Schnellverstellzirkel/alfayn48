# apply.py VARIANT: turn the snapshot of rails.rs (src/bin/railsx.rs) into a memo variant
import sys
variant=sys.argv[1]
p='src/bin/railsx.rs'; s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1, old; s=s.replace(old,new)
FM="g2048::fastmemo::"
rep("fn leaf(&self, a: Board, skip4: bool) -> f64 { let sp = self.t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);",
    "fn leaf(&self, a: Board, skip4: bool) -> f64 { let tag = self as *const Player as usize; if let Some(v) = "+FM+"get(tag, skip4 as usize, a) { return v; }\n        let sp = self.t.spawned(a); let (mut sum, mut tot) = (0f64, 0f64);"+(" let (mut lk, mut lv) = ([[0u64; 8]; 4], [[0f64; 8]; 4]);" if variant in ('line','both') else ""))
hash_sc="if let Some(s) = "+FM+"get(tag, "+FM+"SCORE, x[d]) { s } else { let s = self.score4(x[d]); "+FM+"put(tag, "+FM+"SCORE, x[d], s); s }"
old="let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; best = f64::max(best, self.score4(x[d])); }"
if variant=='line':
    rep(old,"let q = (if e == 1 { 0 } else { 4 }, i >> 2, i & 3); let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1;\n                    let c = q.0 + if d < 2 { q.1 } else { q.2 }; let s = if lk[d][c] == x[d] { lv[d][c] } else { let s = self.score4(x[d]); lk[d][c] = x[d]; lv[d][c] = s; s }; best = f64::max(best, s); }")
elif variant=='both':
    rep(old,"let q = (if e == 1 { 0 } else { 4 }, i >> 2, i & 3); let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1;\n                    let c = q.0 + if d < 2 { q.1 } else { q.2 }; let s = if lk[d][c] == x[d] { lv[d][c] } else { let s = "+hash_sc+"; lk[d][c] = x[d]; lv[d][c] = s; s }; best = f64::max(best, s); }")
elif variant=='hash':
    rep(old,"let mut best = f64::MIN; let mut m = al; while m != 0 { let d = m.trailing_zeros() as usize; m &= m - 1; let s = "+hash_sc+"; best = f64::max(best, s); }")
rep("        if tot > 0.0 { sum / tot } else { self.score4(a) } }\n    /// `ahead` on the fast path",
    "        let v = if tot > 0.0 { sum / tot } else { self.score4(a) }; "+FM+"put(tag, skip4 as usize, a, v); v }\n    /// `ahead` on the fast path")
rep("if n <= 1 || count_empty(a) as u64 > self.deep_empties { return self.leaf(a, skip4); }\n        let sp = self.t.spawned(a);",
    "if n <= 1 || count_empty(a) as u64 > self.deep_empties { return self.leaf(a, skip4); }\n        let tag = self as *const Player as usize; if let Some(v) = "+FM+"get(tag, n, a) { return v; }\n        let sp = self.t.spawned(a);")
rep("        if tot > 0.0 { sum / tot } else { self.score4(a) } }\n    fn ahead(&self",
    "        let v = if tot > 0.0 { sum / tot } else { self.score4(a) }; "+FM+"put(tag, n, a, v); v }\n    fn ahead(&self")
open(p,'w').write(s)
