# runs/speed_apply_tdsums.py FILE: tdlines --eval with --sums through the band reader of src/fasttd.rs (speed agent,
# 2026-11-18, SPEED.md "Ready to merge" item 24). Apply to src/bin/tdlines.rs (the version with --sums and add_big).
# It stops if a line it needs is not found.
# Before: with --sums the evaluation read every board plainly. After: the band reader is told the tile sums
# (`Bands::set_sums`) and reads as without --sums: band sums with --evalsums (the numbers rails --lsums reads from the
# same file, bit for bit), the bits of Net::v without it. With --big the band reader still needs --evalsums.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "set_sums" not in s, "already applied"
rep("let fb = if flag(\"--evalplain\") || !net.sums.is_empty() || (!net.big.is_empty() && !flag(\"--evalsums\")) { None }", "let fb = if flag(\"--evalplain\") || (!net.big.is_empty() && !flag(\"--evalsums\")) { None }")
rep(".map(|mut f| { f.sums = flag(\"--evalsums\"); for bg in &net.big {", ".map(|mut f| { f.sums = flag(\"--evalsums\"); if !net.sums.is_empty() { f.set_sums(&net.sums); } for bg in &net.big {")
open(p, 'w').write(s)
print("speed_apply_tdsums: tdlines --eval with --sums through the band reader in " + p)
