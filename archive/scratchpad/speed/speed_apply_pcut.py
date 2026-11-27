# runs/speed_apply_pcut.py FILE: rails --pcut P for versions 30 and 31 (every reader): the look-ahead stops deepening a
# path whose probability has fallen under P (src/fastline.rs `ahead_pcut`; speed agent, 2026-11-18, SPEED.md "Ready to
# merge" item 17). Apply to a src/bin/rails.rs with the scripts of items 10, 13 and 16 applied. It stops if a line it
# needs is not found.
# Without --pcut nothing changes (runs/speed_check30.sh, runs/speed_check_lshapes.sh). With it the result is a
# function of the flags alone: no dependence on the threads or on the order of evaluation (runs/speed_check_pcut.sh).
# Intended use: `--ahead 6 --pcut 1e-3` without --no4 (the 4 is then dropped by its own small probability).
# At the end of a run with --pcut one line on stderr gives the nodes and leaves per move.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "ahead_pcut" not in s, "already applied"
rep("struct Player { spec: u8, ", "struct Player { spec: u8, pcut: f64, ")
rep("let p = Player { spec: 0, ", "let p = Player { spec: 0, pcut: opt(\"--pcut\").map_or(0.0, |x| x.parse().unwrap()), ")
rep("    fn ahead(&self, a: Board, n: usize) -> f64 { if self.fast { return self.ahead_f(a, n); }",
    "    fn ahead(&self, a: Board, n: usize) -> f64 {\n        // --pcut P (versions 30 and 31): a path of probability under P is valued by its score at once (src/fastline.rs)\n        if self.pcut > 0.0 && self.v >= 30 { return g2048::fastline::ahead_pcut(&self.t, &|x| self.score4(x), &|x, s4| self.leaf(x, s4), self.pcut, self.tiles_ahead, self.no4, self.deep_empties, self as *const Player as u64, a, n, 1.0); }\n        if self.fast { return self.ahead_f(a, n); }")
rep("    fn choose(&self, b: Board) -> Option<usize> {", "    fn choose(&self, b: Board) -> Option<usize> { if self.pcut > 0.0 { g2048::fastline::pcut_move(); }")
rep("fn main() {", "fn main() { let _pcut_report = g2048::fastline::PcutReport;")
open(p, 'w').write(s)
print("speed_apply_pcut: rails --pcut in " + p)
