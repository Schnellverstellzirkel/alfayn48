# runs/speed_apply_lshapes.py FILE: rails --v 31 --ltab FILE --lshapes lines,squares,L,T,S [--lstages E,..] [--llayout F]:
# the reader of the tables of any set of shapes, band by band (src/fastline.rs `Shapes`; speed agent, 2026-11-18,
# SPEED.md "Ready to merge" item 16). Apply to a src/bin/rails.rs that has the three scripts speed_apply_v30.py,
# speed_apply_v31.py applied. It stops if a line it needs is not found.
# --lshapes LIST: the file of --ltab holds, per stage, one table of 65,536 f32 per shape of the list, in that order (the
# trainer's file order). --llayout F: the placement lists (default eval/tdlines_layout.txt).
# The value of a board is the sum of its 6 band sums in a fixed order (see src/fastline.rs), the order of the trainer's
# --evalsums. Without --lshapes nothing changes (runs/speed_check30.sh). --nospec runs the general look-ahead on the
# same value.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "fastline::Shapes" not in s, "already applied"
rep("struct Player { spec: u8, lt: Option<g2048::fastline::Tab31>, ", "struct Player { spec: u8, lt: Option<g2048::fastline::Tab31>, lsh: Option<g2048::fastline::Shapes>, ")
rep("let p = Player { spec: 0, lt: None, ", "let p = Player { spec: 0, lt: None, lsh: None, ")
# the old loader of --ltab (lines, or lines and squares) is skipped when --lshapes names the tables of the file
rep("    let (ml, sq) = if let Some(f) = opt(\"--ltab\") {", "    let lshapes: Option<String> = opt(\"--lshapes\");\n    let (ml, sq) = if let Some(f) = opt(\"--ltab\").filter(|_| lshapes.is_none()) {")
rep("if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); }",
    "if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); } if let Some(names) = &lshapes { assert!(p.v == 31, \"--lshapes needs --v 31\"); p.lt = None; p.lsh = Some(g2048::fastline::Shapes::load(&opt(\"--ltab\").expect(\"--lshapes needs --ltab FILE\"), names, &p.lstages, &opt(\"--llayout\").unwrap_or(\"eval/tdlines_layout.txt\".to_string())).unwrap_or_else(|e| panic!(\"--lshapes: {e}\"))); }")
rep("    fn spec_pick(&self) -> u8 { ", "    fn spec_pick(&self) -> u8 { if self.lsh.is_some() { return 32; } ")
rep("    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { match self.spec { ", "    fn leaf_0(&self, a: Board, skip4: bool) -> f64 { match self.spec { 32 => unsafe { self.lsh.as_ref().unwrap_unchecked() }.leaf(&self.t, a, skip4), ")
rep("    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { match self.spec { 30 | 31 => ", "    fn ahead_f_0(&self, a: Board, n: usize) -> f64 { match self.spec { 30 | 31 | 32 => ")
rep("        if self.v == 31 { let ta = transpose(a);", "        if self.v == 31 { if let Some(sh) = &self.lsh { return sh.full(a) as f64; }   // --lshapes: the value band by band (src/fastline.rs)\n            let ta = transpose(a);")
open(p, 'w').write(s)
print("speed_apply_lshapes: rails --lshapes in " + p)
