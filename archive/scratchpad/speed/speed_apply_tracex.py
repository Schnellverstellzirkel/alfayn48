# runs/speed_apply_tracex.py FILE: luck --tracex (with --trace FILE): the trace also holds the afterstate of every move
# and the last board of the game (b0 x0 b1 x1 ... bT xT b_last, then the zero word), which is what src/bin/luckcol.rs
# needs to compute any luck column after the games (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 11).
# Apply to src/bin/luck.rs. It stops if a line it needs is not found. Without --tracex nothing changes: the same --out
# and the same --trace bytes (runs/speed_check_tracex.sh).
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "--tracex" not in s, "already applied"
rep('    let trace = opt("--trace");', '    let trace = opt("--trace");\n    // --tracex (with --trace): the afterstate of every move and the last board of the game are written too\n    // (b0 x0 b1 x1 ... bT xT b_last 0), for src/bin/luckcol.rs (runs/speed_apply_tracex.py)\n    let tracex = a.iter().any(|x| x == "--tracex");')
rep('            if trace.is_some() { tr.push(b); }', '            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }')
rep('        (won, e14, moves, score, la, lr, arrived, tsum(b), tr)', '        if trace.is_some() && tracex { tr.push(b); }\n        (won, e14, moves, score, la, lr, arrived, tsum(b), tr)')
open(p, 'w').write(s)
print("speed_apply_tracex: luck --tracex in " + p)
