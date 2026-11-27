#!/usr/bin/env python3
"""pair.py A B [HALF]: paired comparison of two runs of luck with the same pool and seed (per-game files of --out).
A = the original network, B = the decoded 16-bit network. Plain count and luck-adjusted rate of each (the estimate of
runs/luckfit.py --line: lucks in bands of 2048, ridge 0.01, 8 folds), and the paired difference B - A with its
standard error (per-game differences, games are independent)."""
import sys, numpy as np
A, B = np.loadtxt(sys.argv[1], ndmin=2), np.loadtxt(sys.argv[2], ndmin=2)
assert A.shape == B.shape, (A.shape, B.shape)
n = len(A); NB = (A.shape[1] - 4) // 2; K = 8
def merge(X, m): return np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(D, lam=1e-2):
    Z = D[:, 0]; X = merge(D[:, 4:4 + NB], 2); X = X[:, X.std(0) > 0]; X = X / X.std(0)
    idx = np.arange(n) % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k
        M = X[tr] - X[tr].mean(0); b = np.linalg.solve(M.T @ M + lam * tr.sum() * np.eye(X.shape[1]), M.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - X[te] @ b
    return Y
def ms(x): return 100 * x.mean(), 100 * x.std(ddof=1) / np.sqrt(len(x))
ZA, ZB, YA, YB = A[:, 0], B[:, 0], adj(A), adj(B)
print(f"{n} games")
print("plain count      A %.2f%% +- %.2f | B %.2f%% +- %.2f | B - A %+.2f +- %.2f points (paired)" % (*ms(ZA), *ms(ZB), *ms(ZB - ZA)))
print("luck-adjusted    A %.2f%% +- %.2f | B %.2f%% +- %.2f | B - A %+.2f +- %.2f points (paired)" % (*ms(YA), *ms(YB), *ms(YB - YA)))
print("variance ratio of the adjustment: A %.1f, B %.1f | of the pairing on the adjusted difference: %.1f" % (ZA.var(ddof=1) / YA.var(ddof=1), ZB.var(ddof=1) / YB.var(ddof=1), (YA.var(ddof=1) + YB.var(ddof=1)) / (YB - YA).var(ddof=1)))
same = (A[:, 2] == B[:, 2]) & (A[:, 3] == B[:, 3]) & (A[:, -1] == B[:, -1])
print("games with the same number of moves, score and last tile sum in A and B: %d of %d (%.1f%%) | outcome differs in %d games (A won only %d, B won only %d)" % (same.sum(), n, 100 * same.mean(), (ZA != ZB).sum(), ((ZA == 1) & (ZB == 0)).sum(), ((ZA == 0) & (ZB == 1)).sum()))
print("mean score A %.0f, B %.0f | mean moves A %.1f, B %.1f" % (A[:, 3].mean(), B[:, 3].mean(), A[:, 2].mean(), B[:, 2].mean()))
if len(sys.argv) > 3: h = int(sys.argv[3]); print("first %d games of A, plain count: %.2f%%" % (h, 100 * ZA[:h].mean()))
