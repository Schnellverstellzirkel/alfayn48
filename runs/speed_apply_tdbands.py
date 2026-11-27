# runs/speed_apply_tdbands.py FILE: the evaluation games of tdlines (--eval) read the value of a board band by band
# through src/fasttd.rs `Bands` (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 15). Apply to src/bin/tdlines.rs
# (the version with --shapes and --eval). It stops if a line it needs is not found.
# Same f32 as Net::v, so the same games and the same --eval line (runs/speed_check_tdbands.sh). --evalsums adds band
# by band instead: faster, equal up to the rounding of f32, not bit for bit. Only --eval uses the band reader:
# the kept values are right only while the tables do not change. Shapes that do not fit two rows or two columns next
# to each other fall back to Net::v by themselves.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "fasttd::Bands" not in s, "already applied"
rep("    fn look(&self, t: &Tables, x: Board, k: u32, first: bool, memo: &mut std::collections::HashMap<(Board, u32), f32>) -> f32 {\n        if k == 0 { return self.v(x); }",
    "    fn look(&self, t: &Tables, x: Board, k: u32, first: bool, memo: &mut std::collections::HashMap<(Board, u32), f32>, fb: Option<&g2048::fasttd::Bands>) -> f32 {\n        if k == 0 { return match fb { Some(f) => f.v(x), None => self.v(x) }; }")
rep("let q = r as f32 + self.look(t, z, k - 1, false, memo);", "let q = r as f32 + self.look(t, z, k - 1, false, memo, fb);")
rep("let q = r as f32 + net.look(&t, x, k, true, &mut memo);", "let q = r as f32 + net.look(&t, x, k, true, &mut memo, fb.as_ref());")
rep("    if let Some(eg) = opt(\"--eval\") { let eg: u64 = eg.parse().unwrap();",
    "    if let Some(eg) = opt(\"--eval\") { let eg: u64 = eg.parse().unwrap();\n        // the band reader of src/fasttd.rs (runs/speed_apply_tdbands.py); --evalplain keeps Net::v\n        // --evalsums: the value added band by band (much faster; the same table entries in another order of the\n        // additions, so equal to Net::v up to the rounding of f32 and not bit for bit: the games can differ)\n        let fb = if flag(\"--evalplain\") { None } else { g2048::fasttd::Bands::new(net.w.0 as *const f32, net.per, &net.stages, &net.shapes.iter().map(|s| (s.off, &s.can[..], &s.places[..])).collect::<Vec<_>>()).map(|mut f| { f.sums = flag(\"--evalsums\"); f }).filter(|f| f.sums || f.reads() > 17) }; /* lines and squares alone: Net::v is as fast as the exact band reader */")
open(p, 'w').write(s)
print("speed_apply_tdbands: tdlines --eval through the band reader in " + p)
