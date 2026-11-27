# runs/speed_apply_softtable.py FILE: the soft chain of rails (--soft P) reads its factor 0.5^(P * k) from a table of 16
# numbers in place of calling powf for every break of the order (speed agent, 2026-11-18, SPEED.md "Ready to merge"
# item 9). Apply it to src/bin/rails.rs. It stops if a line it needs is not found, and writes nothing then.
# The table is filled at start with the same expression, (0.5f64).powf(P * k as f64), so every factor is the same
# f64 and every score is the same bits.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found exactly once: " + old
    s = s.replace(old, new)
rep("w *= (0.5f64).powf(self.soft * (e - prev) as f64);", "w *= self.softw[(e - prev) as usize];")
rep("struct Player { ", "struct Player { softw: [f64; 16], ")
rep("let p = Player { ", "let p = Player { softw: [0.0; 16], ")
rep("p.need_mx = p.wemp != 0.0", "for k in 0..16 { p.softw[k] = (0.5f64).powf(p.soft * k as f64); }\n        p.need_mx = p.wemp != 0.0")
open(p, 'w').write(s)
print("speed_apply_softtable: applied to " + p)
