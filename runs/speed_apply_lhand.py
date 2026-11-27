# runs/speed_apply_lhand.py FILE: rails --lhand E (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 20).
# Apply to src/bin/rails.rs (the version with --pcut and --lshapes). It stops if a line it needs is not found.
# --lhand E (with --v 31 and --ltab, any reader): while the largest tile of the board to move is under 2^E the move is
# chosen by the learned tables; from 2^E on it is chosen by version 30 (its line scores with the weights of the command
# line or the defaults: --mempty, --mmerge, ... as with --v 30), with every other option as given (--ahead, --no4,
# --pcut, ...). The largest tile of the board to move decides, not the boards of the look-ahead: inside one move all
# the leaves are valued by the same function.
# How: a second player (version 30, same options) is kept in the first one; the game loop takes it for the moves from
# 2^E on. The two players have their own exact caches (the cache is emptied when the player changes, once per game).
# The switch is in the game loop of a run of games only (not in --cdump or --eval).
# Without --lhand: unchanged bytes. --lhand 0: the games of --v 30. --lhand 16: the games of the learned tables.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "lhand" not in s, "already applied"
rep("struct Player { spec: u8, pcut: f64,", "struct Player { hand: Option<Box<Player>>, lhand: u32, spec: u8, pcut: f64,")
rep("let p = Player { spec: 0, pcut:", "let p = Player { hand: None, lhand: 99, spec: 0, pcut:")
rep("    let (ml, sq) = if let Some(f) = opt(\"--ltab\").filter(|_| lshapes.is_none())",
    "    let ml30: Vec<f64> = if opt(\"--lhand\").is_some() { ml.clone() } else { Vec::new() };   // version 30's line table, for --lhand\n    let (ml, sq) = if let Some(f) = opt(\"--ltab\").filter(|_| lshapes.is_none())")
rep("p.spec = if p.fast && !std::env::args().any(|x| x == \"--nospec\") { p.spec_pick() } else { 0 }; p };",
    "p.spec = if p.fast && !std::env::args().any(|x| x == \"--nospec\") { p.spec_pick() } else { 0 }; p };\n"
    "    // --lhand E (runs/speed_apply_lhand.py): from a largest tile of 2^E on the move is chosen by version 30 with the same options\n"
    "    // (its line scores with the weights of the command line), before it by the learned tables. The board to move decides.\n"
    "    let p = { let mut p = p; if let Some(e) = opt(\"--lhand\") { assert!(p.v == 31, \"--lhand needs --v 31 (learned tables before 2^E, version 30 from it on)\");\n"
    "        let mut h = Player { v: 30, hand: None, spec: 0, lt: None, lsh: None, rf: row_feats(), ml: ml30.clone(), sq: Vec::new(), lstages: Vec::new(), t: Tables::new(), ..p };\n"
    "        h.fast = true; h.need_mx = h.wemp != 0.0 || (h.v >= 11 && h.w11 != 0.0) || (h.v >= 14 && h.w14 != 0.0) || h.w16 != 0.0 || h.w18 != 0.0;\n"
    "        h.spec = if !std::env::args().any(|x| x == \"--nospec\") { h.spec_pick() } else { 0 };\n"
    "        p.lhand = e.parse().unwrap(); p.hand = Some(Box::new(h)); } p };")
rep("        loop { hist.push(b); if hist.len() > keep { hist.remove(0); }",
    "        loop { let p: &Player = match &p.hand { Some(h) if max_exp(b) >= p.lhand => &**h, _ => &p };   // --lhand: the player of this move\n            hist.push(b); if hist.len() > keep { hist.remove(0); }")
open(p, 'w').write(s)
print("speed_apply_lhand: rails --lhand E in " + p)
