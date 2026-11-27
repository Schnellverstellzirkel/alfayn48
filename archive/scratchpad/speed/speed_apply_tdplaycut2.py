# runs/speed_apply_tdplaycut.py FILE: tdlines --playcut P (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 19).
# Apply to a src/bin/tdlines.rs that has runs/speed_apply_tdplay.py. It stops if a line it needs is not found.
# --playcut P (with --play K, K >= 2): in the look-ahead of the learning games a board after a new tile whose path has a
# probability under P is not looked into: my replies to it are worth their reward plus their table value. The
# probability of a path is 1 at the boards after my move, times 0.9 / (empty cells) for a first new tile 2, 0.1 / (empty
# cells) for a first new tile 4, 1 / (empty cells) for a later new tile (always a 2). Without --playcut: unchanged bytes.
# G2048_CUTAUDIT=1 in the environment makes every move again without the cut and says at the end (one line on stderr) how
# often the cut picks another move and what that move loses by the numbers of the full look-ahead (about twice the time).
# G2048_PLAYCHECK=1 in the environment compares every move with the plain definition of the look-ahead and stops at a
# difference (slow).
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "playcut" not in s, "already applied"
rep("f.mirror = true; f })", "f.mirror = true; f.pcut = opt(\"--playcut\").map_or(0.0, |x| x.parse().unwrap()); f })")
rep("    let playfast = !flag(\"--playplain\");", "    let playfast = !flag(\"--playplain\"); assert!(playfast || opt(\"--playcut\").is_none(), \"--playcut: with the fast look-ahead only\");")
open(p, 'w').write(s)
print("speed_apply_tdplaycut: tdlines --playcut P in " + p)
