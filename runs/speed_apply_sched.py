#!/usr/bin/env python3
"""runs/speed_apply_sched.py [RAILS_RS]: rails --carries S1,S2,.. [--near F] [--nearlo F] [--nearhi F] --midahead K --midpcut P (speed agent, 2026-11-19).

A schedule of the look-ahead by the place of the board in its band of tile sum. The carries are tile sums in rising
order; a band is the stretch between two carries that follow each other. A board whose tile sum lies in the first
share --nearlo or in the last share --nearhi of its band (--near F sets both, default 0.25) is near a carry and keeps
--ahead and --pcut; a board in the middle of a
band looks K tiles ahead with the cutoff P. Boards under the first carry or from the last carry on keep --ahead and
--pcut. Only the player of the learned tables (--v 31) follows the schedule; the hand-set part of --lhand does not.
Needs --pcut. The code of the schedule is in src/fastline.rs (sched_init_args, sched_pick).
Without --carries no byte of the output changes. Check: runs/speed_check_sched.sh RAILS_OLD RAILS_NEW LTAB5.
"""
import sys
p = sys.argv[1] if len(sys.argv) > 1 else 'src/bin/rails.rs'
s = open(p).read()
if 'sched_pick' in s: print('already applied'); sys.exit(0)
def rep(old, new, cnt=1):
    global s
    assert s.count(old) == cnt, (old[:70], s.count(old)); s = s.replace(old, new)
rep("fn main() { let _pcut_report = g2048::fastline::PcutReport;", "fn main() { let _pcut_report = g2048::fastline::PcutReport; g2048::fastline::sched_init_args();")
rep("    fn choose(&self, b: Board) -> Option<usize> { if self.pcut > 0.0 { g2048::fastline::pcut_move(); }",
    "    fn choose(&self, b: Board) -> Option<usize> { if self.pcut > 0.0 { g2048::fastline::pcut_move(); }\n"
    "        // --carries (runs/speed_apply_sched.py): the depth and the cutoff of this move, by the place of the board in its band of tile sum\n"
    "        let (ska, spc) = if self.v == 31 && self.pcut > 0.0 { g2048::fastline::sched_pick(b, self.tiles_ahead, self.pcut) } else { (self.tiles_ahead, self.pcut) };")
rep("            for &(d, a) in cand { let s = self.ahead(a, self.tiles_ahead); if s > bs { bs = s; best = (d, a); } }", "            for &(d, a) in cand { let s = self.ahead_s(a, ska, spc); if s > bs { bs = s; best = (d, a); } }")
rep("        for &(d, a) in cand { let mut s = if self.v >= 5 { self.ahead(a, self.tiles_ahead) } else { self.score(a) };", "        for &(d, a) in cand { let mut s = if self.v >= 5 { self.ahead_s(a, ska, spc) } else { self.score(a) };")
rep("    fn ahead(&self, a: Board, n: usize) -> f64 {\n",
    "    // the look-ahead of a move with the depth and the cutoff of the schedule (--carries); the usual call when they are those of the command line\n"
    "    fn ahead_s(&self, a: Board, tiles: usize, pcut: f64) -> f64 {\n"
    "        if tiles == self.tiles_ahead && pcut == self.pcut { return self.ahead(a, tiles); }\n"
    "        g2048::fastline::ahead_pcut(&self.t, &|x| self.score4(x), &|x, s4| self.leaf(x, s4), pcut, tiles, self.no4, self.deep_empties, (self as *const Player as u64) ^ (tiles as u64) << 56, a, tiles, 1.0) }\n"
    "    fn ahead(&self, a: Board, n: usize) -> f64 {\n")
open(p, 'w').write(s); print('applied to', p)
