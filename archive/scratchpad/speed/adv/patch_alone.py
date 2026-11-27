# architecture agent 2026-11-25 (coordinator 09:25): G2048_CSALONE=1, the store stands alone in the place of a table that is not loaded
# (PLAYER_DROP=uni8q): it sits before the I-th table of the list as loaded, takes eps from G2048_CSEPS and vmin 0, and a board it does not
# hold or does not advise on asks the I-th table onward (the tables after the dropped one)
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let csmask = csmode > 0;""", """let csmask = csmode > 0;
    // G2048_CSALONE=1 (coordinator 2026-11-25): the store stands in for a table that is not loaded (PLAYER_DROP=uni8q, the store before the I-th
    // table as loaded): eps from G2048_CSEPS, vmin 0, and a board it does not hold or does not advise on asks the I-th table onward. Mask modes only.
    let csalone = std::env::var("G2048_CSALONE").map_or(false, |v| v == "1"); assert!(!csalone || csmask, "G2048_CSALONE needs G2048_CSMASK");""")
rep("""let e = cseps.unwrap_or(umasks[ci].eps);""", """let e = if csalone { cseps.expect("G2048_CSALONE needs G2048_CSEPS") } else { cseps.unwrap_or(umasks[ci].eps) };""")
rep("""if best > umasks[ci].t.vmin && m != lg {""", """if best > (if csalone { 0.0 } else { umasks[ci].t.vmin }) && m != lg {""")
rep("""None => { csc[10].fetch_add(1, Relaxed); ask(ci + 1) } } }""", """None => { csc[10].fetch_add(1, Relaxed); ask(if csalone { ci } else { ci + 1 }) } } }""")
open(p, "w").write(s); print("patched")
