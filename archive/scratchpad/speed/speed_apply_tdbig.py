# runs/speed_apply_tdbig.py FILE: tdlines --eval with --evalsums on tables with larger shapes (--big) through the band
# reader of src/fasttd.rs (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 21).
# Apply to src/bin/tdlines.rs (the version with --big). It stops if a line it needs is not found.
# Before: with --big the evaluation read every board plainly (Net::v), with or without --evalsums.
# After: with --big and --evalsums the value of a board is its band sums (as without --big): per band the 4-cell shapes
# in their order, then the larger shapes of the board's stage in the order of --big; then the six bands. These are the
# numbers that rails reads from the same file (src/fastline.rs `Shapes` with eval/tdlines_layout_big.txt), bit for bit
# (src/bin/shapecheck.rs). They differ from Net::v by the rounding of f32 only (G2048_BANDCHECK=1 compares every value
# with the plain reading and stops beyond 2e-6 of the size of the terms).
# With --big and without --evalsums: the plain reading, as before. Without --big: nothing changes.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "add_big" not in s, "already applied"
rep("let fb = if flag(\"--evalplain\") || !net.big.is_empty() { None } else {", "let fb = if flag(\"--evalplain\") || (!net.big.is_empty() && !flag(\"--evalsums\")) { None } else {")
rep(".map(|mut f| { f.sums = flag(\"--evalsums\"); f }).filter(|f| f.sums || f.reads() > 17) };",
    ".map(|mut f| { f.sums = flag(\"--evalsums\"); for bg in &net.big { assert!(f.add_big(bg.stage, bg.off, &bg.can, &bg.places), \"--big: a placement of {} does not lie in two rows or two columns\", bg.name); } f }).filter(|f| f.sums || f.reads() > 17) };")
open(p, 'w').write(s)
print("speed_apply_tdbig: tdlines --eval --evalsums with --big through the band reader in " + p)
