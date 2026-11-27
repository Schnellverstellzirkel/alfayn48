# runs/speed_apply_memo.py FILE: add the exact look-ahead cache (g2048::fastmemo) to src/bin/rails.rs or to a copy of it (speed agent,
# 2026-11-17, SPEED.md "Ready to merge" item 1). Three functions get a cached wrapper and keep their body under the name NAME_0.
import sys
p=sys.argv[1]; s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1, old; s=s.replace(old,new)
M="g2048::fastmemo::"; T="self as *const Player as usize"
rep("    #[inline(always)] fn score4(&self, a: Board) -> f64 { let f = &*self.rf;",
    "    #[inline(always)] fn score4(&self, a: Board) -> f64 { "+M+"cached("+T+", "+M+"SCORE, a, || self.score4_0(a)) }\n    #[inline(always)] fn score4_0(&self, a: Board) -> f64 { let f = &*self.rf;")
rep("    fn leaf(&self, a: Board, skip4: bool) -> f64 { let sp",
    "    fn leaf(&self, a: Board, skip4: bool) -> f64 { "+M+"cached("+T+", "+M+"LEAF + skip4 as usize, a, || self.leaf_0(a, skip4)) }\n    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { let sp")
rep("    fn ahead_f(&self, a: Board, n: usize) -> f64 { let skip4",
    "    fn ahead_f(&self, a: Board, n: usize) -> f64 { if n <= 1 { self.ahead_f_0(a, n) } else { "+M+"cached("+T+", "+M+"AHEAD + n, a, || self.ahead_f_0(a, n)) } }\n    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { let skip4")
open(p,'w').write(s)
