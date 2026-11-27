# pairring2.py (copy of pairring.py on ring0b, the control replayed on luck_v43b): the targeted-ring pair. ring0b = stack5 (control), ring1 = stack5 with sqX asked before sq8y; the same
# 50,948 entries at 32640+, seed 1127. Paired 32768 difference with its SE, games gained and lost, and the tile sum where each
# changed game's boards first differ (from the traces).
import numpy as np
L = "/mnt/steamlibrary/g2048math/lean_sq"
w0 = np.array([l.startswith("1") for l in open(f"{L}/ring0b.out")], float); w1 = np.array([l.startswith("1") for l in open(f"{L}/ring1.out")], float)
d = w1 - w0; n = len(d); print(f"ring1 against ring0 on {n} entries: 32768 {w1.mean():.4f} against {w0.mean():.4f}, paired {100*d.mean():+.3f} +- {100*d.std(ddof=1)/np.sqrt(n):.3f} points; gained {int((d > 0).sum())}, lost {int((d < 0).sum())}")
def games(f):
    t = np.fromfile(f, dtype="<u8"); z = np.flatnonzero(t == 0); st = np.r_[0, z[:-1] + 1]; return [t[a:b] for a, b in zip(st, z)]
def ts(b): return sum((1 << int((b >> (4 * i)) & 15)) if (b >> (4 * i)) & 15 else 0 for i in range(16))
g0, g1 = games(f"{L}/ring0b.tr"), games(f"{L}/ring1.tr"); div = []; ndiff = 0
for i in range(min(len(g0), len(g1))):
    a, b = g0[i], g1[i]; m = min(len(a), len(b)); k = next((j for j in range(m) if a[j] != b[j]), None)
    if k is None and len(a) == len(b): continue
    ndiff += 1; k = m if k is None else k; div.append((ts(int(a[min(k, len(a) - 1)])), d[i]))
s = np.array([x for x, _ in div]); print(f"games whose play differs: {ndiff}; first difference at tile sum quartiles {np.quantile(s, [0.1, 0.25, 0.5, 0.75, 0.9]).tolist() if len(s) else []}")
for lo, hi in ((32640, 32740), (32740, 32776), (32776, 32849)):
    m = (s >= lo) & (s < hi); print(f"  first difference at {lo}-{hi}: {int(m.sum())} games, paired sum {int(sum(v for x, v in div if lo <= x < hi)):+d}")
