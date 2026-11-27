# runs/speed_apply_cogames.py FILE: with --gpuflight, the games of luck run as coroutines on a few worker threads in
# place of one thread per game (speed agent, 2026-11-18, SPEED.md "Ready to merge" item 8). Apply it to src/bin/luck.rs
# after runs/speed_apply_gpuflight.py. It stops if a line it needs is not found, and writes nothing then.
# Two edits: the parallel loop over the games becomes g2048::fastgpu::par_games(games, flight, |g| { ... }), with the
# same closure. Without --gpuflight par_games runs the closure on the rayon pool exactly as the loop did.
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found exactly once: " + old
    s = s.replace(old, new)
assert "g2048::fastgpu::Flight::from_args" in s, "apply runs/speed_apply_gpuflight.py first"
rep("    let r: Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)> = (0..games).into_par_iter().map(|g| {",
    "    let r: Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)> = g2048::fastgpu::par_games(games, flight, |g| {")
rep("        (won, e14, moves, score, la, lr, arrived, tsum(b), tr)\n    }).collect();", "        (won, e14, moves, score, la, lr, arrived, tsum(b), tr)\n    });")
open(p, 'w').write(s)
print("speed_apply_cogames: applied to " + p)
