# runs/speed_apply_lsums.py FILE: rails --lsums S1,S2,.. (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 24).
# Apply to src/bin/rails.rs (the version with --lshapes). It stops if a line it needs is not found.
# --lsums S1,S2,.. (with --lshapes): stages cut by the tile sum after the stages by the largest tile. The stage of a
# board = the number of exponents of --lstages that its largest tile has reached + the number of tile sums of --lsums
# that its tile sum has reached. The file holds one block of tables per stage in that order (tdlines --sums), and the
# larger shapes of the layout name their stage by this number. At most 16 stages. --lhand still goes by the largest
# tile of the board to move. Without --lsums: unchanged bytes.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "lsums" not in s, "already applied"
rep("let lstages: Vec<u32> = opt(\"--lstages\").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());",
    "let lstages: Vec<u32> = opt(\"--lstages\").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());\n"
    "    let lsums: Vec<u64> = opt(\"--lsums\").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());   // stages by the tile sum (runs/speed_apply_lsums.py)\n"
    "    assert!(lsums.is_empty() || opt(\"--lshapes\").is_some(), \"--lsums needs --lshapes\");")
rep("p.lsh = Some(g2048::fastline::Shapes::load(&opt(\"--ltab\").expect(\"--lshapes needs --ltab FILE\"), names, &p.lstages, &opt(\"--llayout\")",
    "p.lsh = Some(g2048::fastline::Shapes::load_sums(&opt(\"--ltab\").expect(\"--lshapes needs --ltab FILE\"), names, &p.lstages, &lsums, &opt(\"--llayout\")")
open(p, 'w').write(s)
print("speed_apply_lsums: rails --lsums in " + p)
