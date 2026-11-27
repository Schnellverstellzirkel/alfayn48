# runs/speed_apply_tdtiles.py FILE: tdlines --tiles N: the learning games are played N new tiles ahead through
# src/fasttd.rs (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 14). Apply to src/bin/tdlines.rs.
# It stops if a line it needs is not found. The tables, the learning rule and the report are not touched; only the
# choice of the move of a learning game changes when --tiles is given. --tiles 1 plays the same games as --ahead2
# (same OUT bytes with one thread: runs/speed_check_td.sh). Without --tiles nothing changes.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "--tiles" not in s, "already applied"
rep('let squares = flag("--squares"); let deep = flag("--ahead2");', 'let squares = flag("--squares"); let deep = flag("--ahead2");\n    // --tiles N: the training games are played N new tiles ahead (tile 2 only), the rule of --ahead2 carried deeper\n    // (src/fasttd.rs; N = 1 is --ahead2). The learning rule is the same.\n    let tiles: usize = opt("--tiles").map_or(0, |x| x.parse().unwrap());')
rep('    let t = Tables::new(); let report: u64', '    let view = g2048::fasttd::View { w: net.w.0 as *const f32, lcan: &net.lcan, scan: &net.scan, squares, stages: &stages, per, reach };\n    let t = Tables::new(); let report: u64')
rep('(None, 0, 0); let mut top = max_exp(b);', '(None, 0, 0); let mut top = max_exp(b); let mut memo = g2048::fasttd::Memo::new();')
rep('        loop { match net.choose(&t, b, deep) {', '        loop { match (if tiles > 0 { view.choose(&t, b, tiles, &mut memo) } else { net.choose(&t, b, deep) }) {')
open(p, 'w').write(s)
print("speed_apply_tdtiles: tdlines --tiles N in " + p)
