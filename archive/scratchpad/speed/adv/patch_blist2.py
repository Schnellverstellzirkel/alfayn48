# architecture agent 2026-11-25: G2048_BLIST, a board where the search returns no move (seen on 3 of 600 boards with 600 deep searches in
# flight; the same boards alone get their move) gets a line too: MOVE 9 and SRC 10, so the driver can play it again in a small pool
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let Some((x, rr, _, q)) = s.choose_v(b, ply) else { break };""",
    """let Some((x, rr, _, q)) = s.choose_v(b, ply) else {
                if let Some(bi) = blist { if moves == 0 { let m = umasks[bi].advise(b, |d| t.mv(b, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d)));
                    println!("blist {} {:016x} 9 {} 0 10 9", g, b, m); } }
                break };""")
open(p, "w").write(s); print("patched")
