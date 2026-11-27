# runs/speed_apply_rluck.py FILE: readings of the rule player with fewer games (speed agent, 2026-11-18, SPEED.md "Ready
# to merge" item 23). Apply to src/bin/rails.rs (the version with --lhand and --pool). It stops if a line it needs is
# not found. Without the new options: unchanged bytes.
# --gamelist FILE [--lwin E] [--gluck2]: one line per game, in the format of runs/luckfit.py:
#     Z 1 MOVES LARGEST L_0 .. L_63 R_0 .. R_63
#   Z = 1 if the game reached a tile of 2^E (--lwin, default 14; with --stopat: if it reached the stop). L_k: the sum of
#   the lucks of the new tiles that came while the tile sum of the board was in [1024 k, 1024 (k + 1)). The luck of a new
#   tile: U(board that came) minus the mean of U over the boards that could have come (0.9 for a 2 and 0.1 for a 4 on
#   every empty cell), U(board) = the best score of the player of that move over its legal replies (0 for a dead
#   board). Its mean is zero by construction, whatever the player. R_k (--gluck2, else 0): the same with the value one
#   tile ahead of the reply in place of its score (about 40 leaves more per move).
#   Fit: runs/speed_rluckfit.py LIST (the luck-adjusted share, its error, the variance ratio).
# --stopat E | --stopsum S [--arrivals FILE]: a game stops at its first board to move with a tile of 2^E (or with a tile
#   sum of S or more, for a stop between two tiles: 24576 = a 16384 and an 8192); FILE gets these boards (u64
#   each, in the order of the games that arrived). The first stage of a two-stage reading.
# --poolrep M (with --pool FILE): game g starts from board g / M of the pool, so every board gets M games with other
#   seeds. The second stage. runs/speed_rluckfit.py --two LIST_A LIST_B M joins the two stages.
# With --stopat the statistics of rails about the end of the games describe the stop boards, not deaths.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found once: " + old
    s = s.replace(old, new)
assert "gamelist" not in s, "already applied"
rep("    let res: Vec<(u32, u64, Vec<Board>)> = (0..games).into_par_iter().map(|g| {",
    "    // --gamelist, --lwin, --gluck2, --stopat, --arrivals, --poolrep (runs/speed_apply_rluck.py): readings with fewer games\n"
    "    let glist: Option<String> = opt(\"--gamelist\"); let lwin: u32 = opt(\"--lwin\").map_or(14, |x| x.parse().unwrap()); let gluck2 = std::env::args().any(|x| x == \"--gluck2\");\n"
    "    let stopat: u32 = opt(\"--stopat\").map_or(99, |x| x.parse().unwrap()); let poolrep: usize = opt(\"--poolrep\").map_or(0, |x| x.parse().unwrap()); let stopsum: u64 = opt(\"--stopsum\").map_or(0, |x| x.parse().unwrap());\n"
    "    let gl: std::sync::Mutex<Vec<(usize, bool, u64, u32, Board, [[f64; 64]; 2])>> = std::sync::Mutex::new(Vec::new());\n"
    "    let res: Vec<(u32, u64, Vec<Board>)> = (0..games).into_par_iter().map(|g| {")
rep("        let mut b = if spool.is_empty() { new_game(&mut rng) } else { spool[(g as usize * spstep) % spool.len()] };",
    "        let mut b = if spool.is_empty() { new_game(&mut rng) } else if poolrep > 0 { spool[(g as usize / poolrep) % spool.len()] } else { spool[(g as usize * spstep) % spool.len()] };\n"
    "        let mut rl = [[0f64; 64]; 2]; let mut arrived = false;")
rep("        loop { let p: &Player = match &p.hand { Some(h) if max_exp(b) >= p.lhand => &**h, _ => &p };   // --lhand: the player of this move",
    "        loop { let p: &Player = match &p.hand { Some(h) if max_exp(b) >= p.lhand => &**h, _ => &p };   // --lhand: the player of this move\n"
    "            if max_exp(b) >= stopat || (stopsum > 0 && (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0u64 } else { 1u64 << e } }).sum::<u64>() >= stopsum) { arrived = true; break; }   // --stopat, --stopsum")
rep("            b = spawn(a, &mut rng); moves += 1;",
    "            b = spawn(a, &mut rng); moves += 1;\n"
    "            if glist.is_some() {   // the luck of the tile that came: U(the board that came) - the mean of U over the boards that could have come\n"
    "                let (af, bf) = if p.v >= 12 { (g2048::blkt::fsym(a, frame), g2048::blkt::fsym(b, frame)) } else { (a, b) };\n"
    "                let band = (((0..16).map(|i| { let e = (a >> (4 * i)) & 15; if e == 0 { 0u64 } else { 1u64 << e } }).sum::<u64>()) >> 10).min(63) as usize;\n"
    "                for k in 0..(if gluck2 { 2 } else { 1 }) {\n"
    "                    let u = |y: Board| -> f64 { let (mut m, mut any) = (f64::MIN, false); for d in 0..4 { let z = p.t.mv(y, d).0; if z != y { any = true; m = f64::max(m, if k == 0 { p.score4(z) } else { p.leaf(z, false) }); } } if any { m } else { 0.0 } };\n"
    "                    let (mut sum, mut tot) = (0f64, 0f64); for i in 0..16 { if (af >> (4 * i)) & 15 != 0 { continue; } for (tile, w) in [(1u64, 0.9f64), (2, 0.1)] { tot += w; sum += w * u(af | tile << (4 * i)); } }\n"
    "                    rl[k][band] += u(bf) - sum / tot; } }")
rep("        (max_exp(b), moves, hist) }).collect();",
    "        if glist.is_some() || stopat < 99 || stopsum > 0 { gl.lock().unwrap().push((g as usize, arrived, moves, max_exp(b), b, rl)); }\n"
    "        (max_exp(b), moves, hist) }).collect();\n"
    "    { let mut v = gl.into_inner().unwrap(); v.sort_by_key(|x| x.0);\n"
    "      if let Some(f) = &glist { use std::fmt::Write as _; let mut o = String::new();\n"
    "          for x in &v { let z = if stopat < 99 || stopsum > 0 { x.1 } else { x.3 >= lwin }; write!(o, \"{} 1 {} {}\", z as u32, x.2, x.3).unwrap(); for k in 0..2 { for j in 0..64 { if x.5[k][j] == 0.0 { o.push_str(\" 0\"); } else { write!(o, \" {:.6e}\", x.5[k][j]).unwrap(); } } } o.push('\\n'); }\n"
    "          std::fs::write(f, o).unwrap(); }\n"
    "      if let Some(f) = opt(\"--arrivals\") { let mut bytes: Vec<u8> = Vec::new(); for x in v.iter().filter(|x| x.1) { bytes.extend_from_slice(&x.4.to_le_bytes()); } std::fs::write(&f, &bytes).unwrap();\n"
    "          println!(\"   --stopat {} --stopsum {}: {} of {} games arrived; their boards are in {}\", stopat, stopsum, v.iter().filter(|x| x.1).count(), v.len(), f); } }")
open(p, 'w').write(s)
print("speed_apply_rluck: rails --gamelist, --stopat, --arrivals, --poolrep in " + p)
