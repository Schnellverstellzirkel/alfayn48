# architecture agent 2026-11-25 (coordinator 02:30): G2048_CSMASK=2, a legal move whose children the store does not all hold stays allowed
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""    let csmask = std::env::var("G2048_CSMASK").map_or(false, |v| v == "1");""",
"""    // G2048_CSMASK=2: as 1, and a legal move whose children the store does not all hold (its value is a lower bound) stays allowed
    let csmode: u8 = std::env::var("G2048_CSMASK").ok().map_or(0, |v| v.parse().expect("G2048_CSMASK=1 or 2")); let csmask = csmode > 0;""")
rep("""store advises, uni8q not; 4 held, neither; 5 not held, uni8q advises; 6 not held, uni8q not; 7 held and the played move in the store's set
    let csm: Vec<AtomicU64> = (0..8)""", """store advises, uni8q not; 4 held, neither; 5 not held, uni8q advises; 6 not held, uni8q not; 7 held and the played move in the store's set;
    // 8 held boards where G2048_CSMASK=2 kept a move only because its children are not all held
    let csm: Vec<AtomicU64> = (0..9)""")
rep("""let (q, _) = cs.moves2(b, 0, |x, d| t.mv(x, d).0); let e = umasks[ci].eps;""", """let (q, fw) = cs.moves2(b, 0, |x, d| t.mv(x, d).0); let e = umasks[ci].eps;""")
rep("""let mut m = [false; 4]; for d in 0..4 { if v[d] >= 0.0 { lg[d] = true; if v[d] >= best - e { m[d] = true; } } }""",
"""let mut m = [false; 4]; let mut kp = false; for d in 0..4 { if v[d] >= 0.0 { lg[d] = true; if v[d] >= best - e { m[d] = true; } else if csmode == 2 && fw[d] < 1.0 - 1e-9 { m[d] = true; kp = true; } } }
                            if kp && best > umasks[ci].t.vmin { csm[8].fetch_add(1, Relaxed); }""")
rep("""held boards where the played move is in the store's set {}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7]); } }""",
"""held boards where the played move is in the store's set {}; moves kept as not all held on {} boards", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]); } }""")
open(p, "w").write(s); print("patched")
