#!/usr/bin/env python3
"""speed_splitfit.py PREFIX M [--folds K] [--bcol FILE ...]: the luck-adjusted win rate of a run in two stages (runs/speed_split.sh).
Per game i of stage A: T_i = (arrived) x (mean of the M luck-adjusted outcomes of its continuations). The lucks of
stage B are fitted on the continuations of the other folds of the stage A games, the lucks of stage A on the other
folds too, so every correction has mean zero and the estimate is unbiased. The error bar is sd(T adjusted) / sqrt(N).
--bcol FILE: more luck columns of the stage B games (one line per game, as luckcol writes them from the trace of stage B)."""
import sys, numpy as np
av = sys.argv[1:]; K = 8
if '--folds' in av: i = av.index('--folds'); K = int(av[i + 1]); del av[i:i + 2]
bcol = []
while '--bcol' in av: i = av.index('--bcol'); bcol.append(av[i + 1]); del av[i:i + 2]
P, M = av[0], int(av[1]); NB = 33
A = np.loadtxt(P + '_a.out', ndmin=2); B = np.loadtxt(P + '_b.out', ndmin=2); idx = np.loadtxt(P + '_a.pool.idx', dtype=int, ndmin=1)
N = len(A); na = len(idx); assert len(B) == na * M, (len(B), na, M)
arr = np.zeros(N); arr[idx] = 1; fold = np.arange(N) % K
def cols(D): X = np.hstack([D[:, 4:4 + NB], D[:, 4 + NB:4 + 2 * NB]]); return X[:, X.std(0) > 0]
def crossfit(y, X, f, lam=1e-2):
    if X.shape[1] == 0: return y.copy()
    X = X / X.std(0); Y = np.empty(len(y))
    for k in range(K):
        tr, te = f != k, f == k; C = X[tr] - X[tr].mean(0)
        b = np.linalg.solve(C.T @ C + lam * tr.sum() * np.eye(X.shape[1]), C.T @ (y[tr] - y[tr].mean())); Y[te] = y[te] - X[te] @ b
    return Y
ZB = B[:, 0]; fb = np.repeat(fold[idx], M)
XB = cols(B)
for f in bcol: x = np.loadtxt(f, ndmin=2); assert len(x) == len(B), f; XB = np.hstack([XB, x[:, x.std(0) > 0]])
def estimate(adjb, adja):
    yb = crossfit(ZB, XB, fb) if adjb else ZB
    T = np.zeros(N); T[idx] = yb.reshape(na, M).mean(1)
    return crossfit(T, cols(A), fold) if adja else T
plain, full = estimate(False, False), estimate(True, True)
se = lambda y: y.std(ddof=1) / np.sqrt(N)
ma, mb = A[:, 2].mean(), B[:, 2].mean(); mfull = ma + na / N * mb; cost = (ma + na / N * M * mb) / mfull   # in whole games per stage A game
th = full.mean(); eq = th * (1 - th) / (full.var(ddof=1) * cost)
print(f"split | {N} games to the arrival, {na} arrive ({100 * na / N:.2f}%), {M} continuations each: {100 * ZB.mean():.2f}% of them win")
print(f"split | 32768 {100 * th:.2f}% +- {100 * se(full):.2f} luck-adjusted | plain {100 * plain.mean():.2f}% +- {100 * se(plain):.2f} | only stage B adjusted +- {100 * se(estimate(True, False)):.2f}")
print(f"split | moves: {ma:.0f} to the arrival, {mb:.0f} per continuation; the run costs {N * cost:.0f} whole games ({cost:.2f} per game of stage A)")
print(f"split | at equal cost one whole game of this run is worth {eq:.2f} plain whole games (the plain count without luck is 1; plain split {plain.mean() * (1 - plain.mean()) / (plain.var(ddof=1) * cost):.2f})")
