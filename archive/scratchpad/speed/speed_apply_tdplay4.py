# runs/speed_apply_tdplay.py FILE: tdlines --play K through src/fasttd.rs `Bands::play` (speed agent, 2026-11-18, SPEED.md
# "Ready to merge" item 18). Apply to src/bin/tdlines.rs (the version with --play). It stops if a line it needs is not
# found. Two changes:
# 1. The band sums of the look-ahead are read again at every move (`new_move`). Before, a band sum stayed in the table of
#    its thread from one move to the next while the learning steps changed the weights under it, so the look-ahead of a
#    learning game read old values for the bands it had seen before.
# 2. The look-ahead itself is the fast one (shared reads at the last level, a table per move for the levels above), with
#    the same f32 and the same moves as the trainer's `look` on fresh band sums: `--playplain` keeps the trainer's loop,
#    and the two give the same OUT bytes with one thread (runs/speed_check_tdplay.sh).
# `--playkeep K`: a band sum read up to K moves ago is still used (default 0, the exact look-ahead). Faster, and no
# longer the same numbers: the look-ahead then reads values that are up to K learning steps old.
# G2048_MIRRORCHECK=1 in the environment compares every band sum of the copy with the weights and stops at a difference;
# G2048_NOMIRROR=1 reads the weights (the check script runs both).
# G2048_PLAYAUDIT=K in the environment (with --playkeep 0): every move is made as with --playkeep K and made again on
# fresh sums; at the end one line on stderr says how often the move differs and what it loses (about twice the time).
# Without --play nothing changes. --eval is not touched.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "playplain" not in s, "already applied"
rep("    let fbt = if play > 0 {", "    let playfast = !flag(\"--playplain\");   // --playplain: the trainer's own look-ahead loop (runs/speed_apply_tdplay.py)\n    let fbt = if play > 0 {")
rep("if play > 0 { lmemo.clear(); let mut best: Option<(Board, u32, f32)> = None;",
    "if play > 0 { lmemo.clear(); let mut best: Option<(Board, u32, f32)> = match fbt.as_ref() { Some(f) if playfast => f.play(&t, b, play, &mut memo), _ => None };\n                if !(playfast && fbt.is_some()) { if let Some(f) = fbt.as_ref() { f.new_move(); }   // the weights changed at the last move: the band sums are read again")
rep("                for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let q = r as f32 + net.look(&t, x, play, true, &mut lmemo, fbt.as_ref()); if best.map_or(true, |e| q > e.2) { best = Some((x, r, q)); } }",
    "                for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let q = r as f32 + net.look(&t, x, play, true, &mut lmemo, fbt.as_ref()); if best.map_or(true, |e| q > e.2) { best = Some((x, r, q)); } } }")
rep(".map(|mut f| { f.sums = true; f }) } else { None };", ".map(|mut f| { f.sums = true; f.keep = opt(\"--playkeep\").map_or(0, |x| x.parse().unwrap()); f.mirror = true; f }) } else { None };")
# 3. After each of the two learning steps of the game loop the band reader is told which board has learned (`learned`):
#    its look-ahead reads a copy of the weights by plain index. Any new learning step in this loop needs the same call.
rep("if sp >= freeze { net.update(p, -net.v(p)); ups[sp].fetch_add(1, Relaxed); }", "if sp >= freeze { net.update(p, -net.v(p)); if let Some(f) = fbt.as_ref() { f.learned(p); } ups[sp].fetch_add(1, Relaxed); }")
rep("if sp >= freeze { net.update(p, target - net.v(p)); ups[sp].fetch_add(1, Relaxed); }", "if sp >= freeze { net.update(p, target - net.v(p)); if let Some(f) = fbt.as_ref() { f.learned(p); } ups[sp].fetch_add(1, Relaxed); }")
open(p, 'w').write(s)
print("speed_apply_tdplay: tdlines --play through the fast look-ahead in " + p)
