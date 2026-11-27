# e32join.py (Lean 2026-11-27, data's sq8y values of 12:50): join chain/entry32640_sq8y.txt (entry32640.bin order) with each entry's
# real outcome and fam.py's class (A snake, B top row whole, K 2x2 block, C top row broken, D no corner pair). AUC and calibration.
import numpy as np, glob, sys
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/pi')
M = "/mnt/steamlibrary/g2048math"; L = [l.split() for l in open(f"{M}/lean_sq/sqexit2.txt")]; ent = {int(l[0]): int(l[3]) for l in L}
src = open(sys.path[0] + '/fam.py').read(); ns = {}; exec(src[:src.index('rows = []')], ns); cls = ns['cls']; nib = ns['nib']
def ts(b): n = nib(b); return np.where(n > 0, 1 << n, 0).sum(1)
bo, wo = [], []; g0 = 0
for tr in sorted(glob.glob(f"{M}/traces/base/c_a81d905e0877_*.tr")):
    d = np.fromfile(tr, dtype="<u8"); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; won = [l.startswith('1') for l in open(tr[:-3] + '.out')]
    assert len(won) == len(z), tr
    for gi, (a, b) in enumerate(zip(st, z)):
        g = g0 + gi
        if g not in ent: continue
        bd = d[a:b][0::2]; k = np.flatnonzero(ts(bd) == ent[g])
        if len(k): bo.append(bd[k[0]]); wo.append(won[gi])
    g0 += len(z)
bo = np.array(bo, dtype=np.uint64); wo = np.array(wo, float); E = np.fromfile(f"{M}/lean_sq/entry32640.bin", "<u8"); assert (bo == E).all()
D = [l.split() for l in open(f"{M}/chain/entry32640_sq8y.txt") if not l.startswith('#')]; assert len(D) == len(E)
assert all(int(x[0], 16) == int(e) for x, e in zip(D, E)); v = np.array([float(x[1]) for x in D])
def auc(s, y):
    r = np.argsort(np.argsort(s, kind='mergesort')).astype(float) + 1
    # midranks for ties
    o = np.argsort(s, kind='mergesort'); ss = s[o]; i = 0
    while i < len(ss):
        j = i
        while j + 1 < len(ss) and ss[j + 1] == ss[i]: j += 1
        r[o[i:j + 1]] = (i + j) / 2 + 1; i = j + 1
    n1 = y.sum(); n0 = len(y) - n1; return (r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
c, _ = cls(nib(E.astype(np.uint64)))
print(f"all: {len(E)} entries, real win {wo.mean():.4f}, sq8y value {v.mean():.4f}, AUC {auc(v, wo):.3f}")
for k in "ABKCD":
    m = c == k
    if m.sum(): print(f"class {k}: {m.sum()} ({m.mean() * 100:.1f}%), real {wo[m].mean():.4f} +- {wo[m].std() / np.sqrt(m.sum()):.4f}, value {v[m].mean():.4f}, AUC inside {auc(v[m], wo[m]) if 0 < wo[m].sum() < m.sum() else float('nan'):.3f}")
for lo, hi in ((0, 0.5), (0.5, 0.7), (0.7, 0.8), (0.8, 0.85), (0.85, 0.88), (0.88, 0.9), (0.9, 1.01)):
    m = (v >= lo) & (v < hi)
    if m.sum(): print(f"value {lo:.2f}-{hi:.2f}: {m.sum()}, value mean {v[m].mean():.4f}, real {wo[m].mean():.4f} +- {wo[m].std() / np.sqrt(m.sum()):.4f}")
