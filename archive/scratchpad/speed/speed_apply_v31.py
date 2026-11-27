# runs/speed_apply_v31.py FILE: the leaf of the look-ahead of rails for version 31 with squares and stages
# (src/fastline.rs, Tab31; speed agent, 2026-11-18, SPEED.md "Ready to merge" item 13). Apply to a src/bin/rails.rs that
# already has runs/speed_apply_v30.py applied. It stops if a line it needs is not found.
# The player gets one more field, `lt`: the tables of --ltab as f32 per stage, built once at the start, or None when the
# tables are not what the fast leaf is exact for (then the general code runs). Copy 31 of the look-ahead is taken when
# v == 31 and `lt` is there, with or without --lstages. --nospec still runs the general code (runs/speed_check30.sh).
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "fastline::Tab31" not in s, "already applied"
rep("struct Player { spec: u8, ", "struct Player { spec: u8, lt: Option<g2048::fastline::Tab31>, ")
rep("let p = Player { spec: 0, ", "let p = Player { spec: 0, lt: None, ")
rep("p.spec = if p.fast && !std::env::args().any(|x| x == \"--nospec\") { p.spec_pick() } else { 0 }; p };",
    "if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); } p.spec = if p.fast && !std::env::args().any(|x| x == \"--nospec\") { p.spec_pick() } else { 0 }; p };")
rep("if self.v == 30 || (self.v == 31 && self.sq.is_empty()) { return 30; } if self.v == 31 && self.sq.len() == 65536 { return 31; } ",
    "if self.v == 30 || (self.v == 31 && self.sq.is_empty() && self.lstages.is_empty()) { return 30; } if self.v == 31 && self.lt.is_some() { return 31; } ")
rep("31 => g2048::fastline::leaf31(&self.t, &self.ml, &self.sq, a, skip4), ", "31 => unsafe { self.lt.as_ref().unwrap_unchecked() }.leaf(&self.t, a, skip4), ")
open(p, 'w').write(s)
print("speed_apply_v31: the leaf of version 31 with squares and stages from src/fastline.rs in " + p)
