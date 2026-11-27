# runs/speed_apply_v30.py FILE: the leaf of the look-ahead of rails for version 30 (line scores) from src/fastline.rs
# (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 10). Apply to src/bin/rails.rs after runs/speed_apply_spec.py.
# It stops if a line it needs is not found. Copy 30 of the look-ahead is taken when v == 30, or v == 31 without the
# table of the squares (the same eight line reads from self.ml); copy 31 when v == 31 with the squares (--ltab with
# 131,072 numbers). Nothing else is assumed: with v >= 30 `kept` keeps every legal move and `score4_0` is the line sum
# (plus the squares), whatever the other flags are.
# --nospec still runs the general code (the output must be the same bytes: runs/speed_check30.sh).
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "fastline::leaf30" not in s, "already applied"
assert "sq: Vec<f64>" in s, "this script needs the rails.rs with version 31 (the field sq)"
rep("    fn spec_pick(&self) -> u8 { ", "    fn spec_pick(&self) -> u8 { if self.v == 30 || (self.v == 31 && self.sq.is_empty()) { return 30; } if self.v == 31 && self.sq.len() == 65536 { return 31; } ")
rep("    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { match self.spec { ", "    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { match self.spec { 30 => g2048::fastline::leaf30(&self.t, &self.ml, a, skip4), 31 => g2048::fastline::leaf31(&self.t, &self.ml, &self.sq, a, skip4), ")
rep("    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { match self.spec { ", "    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { match self.spec { 30 | 31 => { unsafe { std::hint::assert_unchecked(self.v >= 30); } self.ahead_f_b(a, n) } ")
open(p, 'w').write(s)
print("speed_apply_v30: the leaf of version 30 from src/fastline.rs in " + p)
