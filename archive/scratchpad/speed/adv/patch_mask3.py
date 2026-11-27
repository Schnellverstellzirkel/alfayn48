# architecture agent 2026-11-25 (data's finding 09:20): G2048_CSMASK=3, mask 1 on blku's u16 afterstate grid: every legal afterstate mean is
# rounded as blku::pass_a_s stores it (T::of for u16: (x * 65535 + 0.5) as u16, decoded c / 65535 in f32) before best and the eps test
import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
rep("""    // G2048_CSEPS=E:""", """    // G2048_CSMASK=3 (data's finding, 2026-11-25): as 1, with every legal afterstate mean rounded to blku's u16 grid (pass_a_s stores it as
    // u16 and pass_v tests the decoded codes), so that the eps edge falls where uni8q's does
    // G2048_CSEPS=E:""")
rep("""let v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]; vv = v; fv = fw;""",
    """let mut v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
                            if csmode == 3 { for x in v.iter_mut() { if *x >= 0.0 { *x = ((*x * 65535.0 + 0.5) as u16) as f32 * (1.0 / 65535.0); } } } vv = v; fv = fw;""")
open(p, "w").write(s); print("patched")
