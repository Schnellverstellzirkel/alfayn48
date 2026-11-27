# cal2.py: x19x's P of the exit afterstates against the live player's real win from them, by band of P
import sys, numpy as np
M = "/mnt/steamlibrary/g2048math/u6log/cal/"; p = np.fromfile(M + "exitpool.bin.p", dtype="<f4").astype(float)
w = np.array([int(l.split()[0]) for l in open(M + "exitpool.out")], dtype=float); n = min(len(p), len(w)); p, w = p[:n], w[:n]
print(f"cal2: {n} games from uni6x list-exit afterstates: mean P {p.mean():.4f}, real win {w.mean():.4f} +- {w.std() / np.sqrt(n):.4f}, P - win {p.mean() - w.mean():+.4f}")
for lo, hi in zip([0, .5, .6, .7, .75, .8, .85, .9, .95], [.5, .6, .7, .75, .8, .85, .9, .95, 9]):
    m = (p >= lo) & (p < hi)
    if m.sum() >= 30: print(f"   P {lo:.2f} to {hi:.2f}: {m.sum():5d} games, mean P {p[m].mean():.4f}, real win {w[m].mean():.4f} +- {w[m].std() / np.sqrt(m.sum()):.4f}, P - win {p[m].mean() - w[m].mean():+.4f}")
