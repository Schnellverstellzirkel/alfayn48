# runs/speed_apply_big30.py FILE: version 30 of rails reads its line table and the move tables of its leaf from blocks
# on 2 MiB pages, as version 31 does through `lt` (src/fastline.rs Tab31; speed agent, 2026-11-18, SPEED.md "Ready to
# merge" item 15). Apply to a src/bin/rails.rs that has runs/speed_apply_v30.py and runs/speed_apply_v31.py applied.
# It stops if a line it needs is not found. Same values, same bytes (runs/speed_check30.sh). --nospec still runs the
# general code; G2048_LHUGE=0 keeps the copies on plain pages.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "else if p.v == 30 { p.lt" not in s, "already applied"
rep("if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); }",
    "if p.v == 31 { p.lt = g2048::fastline::Tab31::new(&p.ml, &p.sq, &p.lstages); } else if p.v == 30 { p.lt = g2048::fastline::Tab31::new(&p.ml[..65536], &[], &[]); }")
rep("30 => g2048::fastline::leaf30(&self.t, &self.ml, a, skip4), ",
    "30 => match &self.lt { Some(lt) => lt.leaf(&self.t, a, skip4), None => g2048::fastline::leaf30(&self.t, &self.ml, a, skip4) }, ")
open(p, 'w').write(s)
print("speed_apply_big30: version 30 reads its tables on 2 MiB pages in " + p)
