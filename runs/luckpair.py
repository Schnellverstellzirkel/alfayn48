#!/usr/bin/env python3
"""Paired comparison of runs of src/bin/luck.rs that start from the same boards with the same seed (game g of each
file starts on the same board). Usage: luckpair.py BASE FILE [FILE ...]
The band weights are fitted on all the games of BASE (ridge 0.01, bands of 2048). Each game of each file gets its
luck-adjusted outcome with these fixed weights, and the difference FILE - BASE is taken game by game over the games
the two files share. Fixed weights keep each adjusted outcome unbiased, so the mean difference is unbiased too."""
import sys, numpy as np
def rd(f):
    D = np.loadtxt(f, ndmin=2); NB = 33
    L = D[:, 4:4 + NB]; X = np.stack([L[:, i:i + 2].sum(1) for i in range(0, NB, 2)], 1)
    return D[:, 0], X
ZB, XB = rd(sys.argv[1])
keep = XB.std(0) > 0; sd = XB[:, keep].std(0); A = XB[:, keep] / sd; A = A - A.mean(0)
b = np.linalg.solve(A.T @ A + 1e-2 * len(ZB) * np.eye(A.shape[1]), A.T @ (ZB - ZB.mean()))
YB = ZB - (XB[:, keep] / sd) @ b
print(f"base {sys.argv[1]}: {len(ZB)} games, adjusted {100 * YB.mean():.2f}% +- {100 * YB.std(ddof=1) / np.sqrt(len(YB)):.2f}")
for f in sys.argv[2:]:
    Z, X = rd(f); n = min(len(Z), len(ZB)); Y = Z[:n] - (X[:n][:, keep] / sd) @ b
    d = Y - YB[:n]; dp = Z[:n] - ZB[:n]
    print(f"{f}: {n} shared games | adjusted {100 * Y.mean():.2f}% (base on the same games {100 * YB[:n].mean():.2f}%) | difference {100 * d.mean():+.2f} +- {100 * d.std(ddof=1) / np.sqrt(n):.2f} points | plain difference {100 * dp.mean():+.2f} +- {100 * dp.std(ddof=1) / np.sqrt(n):.2f}")
