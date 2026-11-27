# architecture agent 2026-11-25: G2048_CSEPS=E, the store's tolerance in mask mode in place of the I-th table's eps (default: that eps)
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let csmask = csmode > 0;""", """let csmask = csmode > 0;
    // G2048_CSEPS=E: the store's tolerance in mask mode in place of the I-th table's eps (solve A's value grid and uni8q's differ by under one u16 step at the eps edge)
    let cseps: Option<f32> = std::env::var("G2048_CSEPS").ok().map(|v| v.parse().expect("G2048_CSEPS=E"));""")
rep("""let e = umasks[ci].eps;""", """let e = cseps.unwrap_or(umasks[ci].eps);""")
open(p, "w").write(s); print("patched")
