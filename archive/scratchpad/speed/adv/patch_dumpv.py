# architecture agent 2026-11-25: csmdump also prints the store's four move values and found weights (print only, under G2048_CSDUMP)
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""let held = cs.held(b, 0); let (mut sm, mut lg): (Option<[bool; 4]>, [bool; 4]) = (None, [false; 4]);""",
    """let held = cs.held(b, 0); let (mut sm, mut lg): (Option<[bool; 4]>, [bool; 4]) = (None, [false; 4]); let (mut vv, mut fv) = ([-1f32; 4], [1f64; 4]);""")
rep("""let v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];""", """let v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]; vv = v; fv = fw;""")
rep("""println!("csmdump {} {} {:016x} k {} store {:?} uni8q {:?}", g, moves, b, k, sm, ua);""",
    """println!("csmdump {} {} {:016x} k {} store {:?} uni8q {:?} v {:?} fw {:?}", g, moves, b, k, sm, ua, vv, fv);""")
open(p, "w").write(s); print("patched")
