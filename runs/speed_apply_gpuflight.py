# runs/speed_apply_gpuflight.py FILE: give luck the option --gpuflight K (speed agent, 2026-11-17, SPEED.md "Ready to
# merge" item 5). Apply it to src/bin/luck.rs. It stops if a line it needs is not found, and changes nothing then.
#
# With --gpuflight K, K games are in flight at once (the rayon pool gets K threads) and the last chance layer of every
# search of the main game loop is computed by the GPU in batches (src/fastgpu.rs: Flight, GS). The game loop itself is
# not changed: the search object `s` of a game is wrapped in g2048::fastgpu::GS, which answers scores, choose_v, choose,
# state_v, state_vp and after_v with the same f32 as Search and passes everything else on to Search.
# Without --gpuflight the wrapper passes every call to Search unchanged: same program as before.
# Five edits:
#   1. first line of main: the size of the rayon pool
#   2. before the game loop: the batcher (the weights go to the GPU once)
#   3. the search of a game is wrapped
#   4. before the lucks of a move: one request for the values of all new tiles (matters when a table chose the move)
#   5. the summary line counts the CPUs of the process, not the K threads; one line before it reports the batches
import sys
p = sys.argv[1]; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, "not found exactly once: " + old
    s = s.replace(old, new)
rep("fn main() {\n", "fn main() {\n    g2048::fastgpu::flight_pool();   // --gpuflight K: K games in flight (runs/speed_apply_gpuflight.py)\n")
rep("    let r: Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)> = (0..games).into_par_iter().map(|g| {",
    # if runs/speed_apply_fold.py was applied first, the network may be relabelled: the GPU then gets the file order back
    ("    let flight = g2048::fastgpu::Flight::from_args_folded(&net, &a[2], net.fsh());\n" if "speed_apply_fold.py" in s else
     "    let flight = g2048::fastgpu::Flight::from_args(&net, &a[2]);\n") +
    "    let r: Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)> = (0..games).into_par_iter().map(|g| {")
rep("        let mut s = Search::new(&net, &t); s.cprob = cprob; s.sq = sq.as_ref();",
    "        let mut s = Search::new(&net, &t); s.cprob = cprob; s.sq = sq.as_ref();\n"
    "        let s = g2048::fastgpu::GS::new(s, flight);")
rep("            let (eu, u) = if explicit {", "            if explicit { s.prepare_after(x, ply.saturating_sub(2)); }\n            let (eu, u) = if explicit {")
rep("t0.elapsed().as_secs_f64() * rayon::current_num_threads() as f64 / n);",
    "t0.elapsed().as_secs_f64() * g2048::fastgpu::cores() as f64 / n);")
rep("    let n = games as f64; let w = r.iter().filter(|x| x.0).count() as f64; let p = w / n;",
    "    if let Some(f) = flight { println!(\"luck | --gpuflight: {}\", f.report()); }   // before the summary: scripts read the last line\n"
    "    let n = games as f64; let w = r.iter().filter(|x| x.0).count() as f64; let p = w / n;")
open(p, 'w').write(s)
print("speed_apply_gpuflight: applied to " + p)
