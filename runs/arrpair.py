#!/usr/bin/env python3
"""runs/arrpair.py X BASE FILE...: arrival at tile sum X, paired. BASE and the FILEs are game lines of luck from the
same pool with the same seed (FILE may hold fewer games, and may have been stopped at X with --dump). A game arrives
when it won or when its last board has a tile sum of X or more. The lucks of the bands below X are used as control
variates with weights fitted on BASE (runs/luckfit.py does the same for the 32768 rate). Prints the arrival rate of
each file and its paired difference to BASE on the shared games."""
import sys, numpy as np
X = int(sys.argv[1]); base = sys.argv[2]
def load(f):
    D = np.loadtxt(f, ndmin=2); NB = (D.shape[1] - 4) // 2
    return (D[:, 0] > 0) | (D[:, -1] >= X), D[:, 4:4 + NB]
zb, lb = load(base); nb = X // 1024
keep = [k for k in range(nb) if lb[:, k].std() > 0]
A = lb[:, keep]; sd = A.std(0); A = A / sd; A = A - A.mean(0)
w = np.linalg.solve(A.T @ A + 1e-2 * len(zb) * np.eye(len(keep)), A.T @ (zb - zb.mean()))
adj = lambda z, l: z - (l[:, keep] / sd) @ w
yb = adj(zb.astype(float), lb)
print('base %s: %d games, arrival at %d: %.2f%% plain, %.2f%% +- %.2f adjusted' % (base, len(zb), X, 100 * zb.mean(), 100 * yb.mean(), 100 * yb.std(ddof=1) / np.sqrt(len(yb))))
for f in sys.argv[3:]:
    z, l = load(f); n = len(z); y = adj(z.astype(float), l); d = y - yb[:n]; dp = z.astype(float) - zb[:n]
    print('%s: %d shared games | arrival %.2f%% plain | adjusted difference to the base %+.2f +- %.2f points | plain difference %+.2f +- %.2f' % (f, n, 100 * z.mean(), 100 * d.mean(), 100 * d.std(ddof=1) / np.sqrt(n), 100 * dp.mean(), 100 * dp.std(ddof=1) / np.sqrt(n)))
