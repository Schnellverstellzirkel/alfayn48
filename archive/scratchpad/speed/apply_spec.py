# apply_spec.py FILE: compile the look-ahead of rails twice, once under the assumption that the flags below are off
# (speed agent, 2026-11-17). The body of the code is not changed: the same source is inlined in both copies, and a
# flag that is not in the list keeps its test in both. `spec` is true only when every listed condition holds for
# the player of this run, so the assumptions are facts when the specialised copy runs.
import sys
p=sys.argv[1]; s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1, old; s=s.replace(old,new)
# (condition as the code tests it, negated when the flag is off)
COND = ["self.v == 13", "!(self.feed > 0)", "!self.lift", "!(self.reg > 0)", "!self.need_mx", "!(self.soft > 0.0)", "!(self.wto != 0.0)",
        "!(self.wdef != 0.0)", "!(self.w9 != 0.0)", "!(self.w16 != 0.0)", "!(self.w18 != 0.0)", "self.wemp == 0.0", "self.off1 == 1.0", "self.deep_empties >= 16"]
rep("struct Player { rf:", "struct Player { spec: bool, rf:")
rep("let p = Player { rf: row_feats(),", "let p = Player { spec: false, rf: row_feats(),")
rep("        p.need_mx = p.wemp != 0.0 || (p.v >= 11 && p.w11 != 0.0) || (p.v >= 14 && p.w14 != 0.0) || p.w16 != 0.0 || p.w18 != 0.0; p };",
    "        p.need_mx = p.wemp != 0.0 || (p.v >= 11 && p.w11 != 0.0) || (p.v >= 14 && p.w14 != 0.0) || p.w16 != 0.0 || p.w18 != 0.0; p.spec = p.fast && p.spec_ok() && !std::env::args().any(|x| x == \"--nospec\"); p };")
rep("    fn leaf_0(&self, a: Board, skip4: bool) -> f64 {",
    "    /// the conditions under which the specialised copy of the look-ahead is valid (the flags of the list are off)\n"
    "    fn spec_ok(&self) -> bool { " + " && ".join(COND) + " }\n"
    "    #[inline(always)] unsafe fn assume_spec(&self) { " + " ".join("std::hint::assert_unchecked(%s);" % c for c in COND) + " }\n"
    "    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { if self.spec { unsafe { self.assume_spec(); } self.leaf_b(a, skip4) } else { self.leaf_b(a, skip4) } }\n"
    "    #[inline(always)] fn leaf_b(&self, a: Board, skip4: bool) -> f64 {")
rep("    fn ahead_f_0(&self, a: Board, n: usize) -> f64 {",
    "    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { if self.spec { unsafe { self.assume_spec(); } self.ahead_f_b(a, n) } else { self.ahead_f_b(a, n) } }\n"
    "    #[inline(always)] fn ahead_f_b(&self, a: Board, n: usize) -> f64 {")
open(p,'w').write(s)
