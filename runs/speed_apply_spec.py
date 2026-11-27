# runs/speed_apply_spec.py FILE: compile the look-ahead of rails (leaf and ahead_f with kept and score4 inlined) several
# times, each copy under the assumption that some flags are off (speed agent, 2026-11-17, SPEED.md "Ready to merge" item 3).
# Apply it to src/bin/rails.rs after runs/speed_apply_memo.py. It stops if a line it needs is not found.
#
# How it stays right when the techniques change:
# - The body of the code is not touched. The same source is inlined into every copy.
# - A copy only drops the tests of the flags in its list. A flag that is not in FLAGS (a new one) keeps its test in every
#   copy, so new techniques work with no change here. They only gain nothing until they are added to FLAGS.
# - Which copy runs is decided once, from the values of the player of this run (`spec_pick`): copy k is taken only if
#   every condition of its list is true. So the assumptions are facts whenever a specialised copy runs.
# - Copy 0 is the general code. `--nospec` forces it (to compare: the output must be the same bytes).
# Copies: one with every flag of FLAGS off, and one per flag of FREE with that flag left free (a race of variants
# changes one flag at a time). Two or more flags of FLAGS on: the general code runs.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
# name -> the condition that holds when the flag is off, written as the code tests it
FLAGS = { "v": "self.v == 13", "feed": "!(self.feed > 0)", "lift": "!self.lift", "reg": "!(self.reg > 0)", "need_mx": "!self.need_mx",
          "soft": "!(self.soft > 0.0)", "wto": "!(self.wto != 0.0)", "wdef": "!(self.wdef != 0.0)", "w9": "!(self.w9 != 0.0)",
          "w16": "!(self.w16 != 0.0)", "w18": "!(self.w18 != 0.0)", "wemp": "self.wemp == 0.0", "off1": "self.off1 == 1.0",
          "when": "self.deep_empties >= 16" }
FREE = ["soft", "wto", "wdef", "feed", "lift", "w9", "reg", "off1"]
for f in FLAGS: assert FLAGS[f].replace("!", "").replace("(", "").split()[0].split(".")[1] in s, "the player has no field for " + f
copies = [list(FLAGS)] + [[f for f in FLAGS if f != g] for g in FREE]
cond = lambda c: " && ".join(FLAGS[f] for f in c)
assume = lambda c: " ".join("std::hint::assert_unchecked(%s);" % FLAGS[f] for f in c)
rep("struct Player { rf:", "struct Player { spec: u8, rf:")
rep("let p = Player { rf: row_feats(),", "let p = Player { spec: 0, rf: row_feats(),")
rep("|| p.w16 != 0.0 || p.w18 != 0.0; p };", "|| p.w16 != 0.0 || p.w18 != 0.0; p.spec = if p.fast && !std::env::args().any(|x| x == \"--nospec\") { p.spec_pick() } else { 0 }; p };")
pick = "    /// which compiled copy of the look-ahead is valid for this player (0 = the general code); written by runs/speed_apply_spec.py\n    fn spec_pick(&self) -> u8 { " + " ".join("if %s { return %d; }" % (cond(c), k + 1) for k, c in enumerate(copies)) + " 0 }\n"
def dispatch(name, args, call):
    arms = " ".join("%d => { unsafe { %s } self.%s_b(%s) }" % (k + 1, assume(c), name, call) for k, c in enumerate(copies))
    return "    fn %s_0(&self, %s) -> f64 { match self.spec { %s _ => self.%s_b(%s) } }\n    #[inline(always)] fn %s_b(&self, %s) -> f64 {" % (name, args, arms, name, call, name, args)
rep("    fn leaf_0(&self, a: Board, skip4: bool) -> f64 {", pick + dispatch("leaf", "a: Board, skip4: bool", "a, skip4"))
rep("    fn ahead_f_0(&self, a: Board, n: usize) -> f64 {", dispatch("ahead_f", "a: Board, n: usize", "a, n"))
open(p, 'w').write(s)
print("speed_apply_spec: %d specialised copies of leaf and ahead_f in %s" % (len(copies), p))
