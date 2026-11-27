#!/usr/bin/env python3
"""speed_splitfit.py PREFIX[,PREFIX...] M [--pair PREFIX[,PREFIX...]] [--bsuffix SUFFIX ...] [--bcol FILE ...] [--folds K]
The luck-adjusted win rate of a run in two stages (runs/speed_split.sh): N games to the arrival (PREFIX_a.out,
PREFIX_a.pool.idx), then M games from every arrival board (PREFIX_b.out). Several prefixes (other seeds) are joined.
Per game i of stage A: T_i = (arrived) x (mean of the M luck-adjusted outcomes of its continuations). The lucks of
stage B are fitted on the continuations of the other folds of the stage A games, the lucks of stage A on the other
folds too, so every correction has mean zero and the estimate is unbiased. The error bar is sd(T adjusted) / sqrt(N).
--pair: a second player run with the same N, seeds and start boards (game i of stage A against game i): the rate of
  each player and the paired difference (second minus first) with its error.
--bsuffix SUFFIX: more luck columns of the stage B games from the file PREFIX + SUFFIX of every prefix (one line per
  game, as luckcol --fine writes them from the trace of stage B), for both players.
--bcol FILE: the same for one file (first player, one prefix)."""
import sys, numpy as np
av = sys.argv[1:]; K = 8; NB = 33
def take(name):
    out = []
    while name in av: i = av.index(name); out.append(av[i + 1]); del av[i:i + 2]
    return out
for k in take('--folds'): K = int(k)
bcol, bsuf, pair = take('--bcol'), take('--bsuffix'), take('--pair')
P, M = av[0].split(','), int(av[1])
def cols(D): X = np.hstack([D[:, 4:4 + NB], D[:, 4 + NB:4 + 2 * NB]]); return X
def crossfit(y, X, f, lam=1e-2):
    X = X[:, X.std(0) > 0]
    if X.shape[1] == 0: return y.copy()
    X = X / X.std(0); Y = np.empty(len(y))
    for k in range(K):
        tr, te = f != k, f == k; C = X[tr] - X[tr].mean(0)
        b = np.linalg.solve(C.T @ C + lam * tr.sum() * np.eye(X.shape[1]), C.T @ (y[tr] - y[tr].mean())); Y[te] = y[te] - X[te] @ b
    return Y
def player(prefixes, extra):
    As, Bs, Xs, idxs, off = [], [], [], [], 0
    for p in prefixes:
        A = np.loadtxt(p + '_a.out', ndmin=2); B = np.loadtxt(p + '_b.out', ndmin=2); idx = np.loadtxt(p + '_a.pool.idx', dtype=int, ndmin=1)
        assert len(B) == len(idx) * M, (p, len(B), len(idx), M)
        X = cols(B)
        for f in [p + s for s in bsuf] + (extra if len(prefixes) == 1 else []): x = np.loadtxt(f, ndmin=2); assert len(x) == len(B), f; X = np.hstack([X, x])
        As.append(A); Bs.append(B); Xs.append(X); idxs.append(idx + off); off += len(A)
    A, B, XB, idx = np.vstack(As), np.vstack(Bs), np.vstack(Xs), np.concatenate(idxs)
    N, na = len(A), len(idx); fold = np.arange(N) % K; fb = np.repeat(fold[idx], M); ZB = B[:, 0]
    def est(adjb, adja):
        yb = crossfit(ZB, XB, fb) if adjb else ZB
        T = np.zeros(N); T[idx] = yb.reshape(na, M).mean(1)
        return crossfit(T, cols(A), fold) if adja else T
    ma, mb = A[:, 2].mean(), B[:, 2].mean(); mfull = ma + na / N * mb
    return dict(N=N, na=na, win=ZB.mean(), plain=est(False, False), full=est(True, True), bonly=est(True, False), ma=ma, mb=mb, cost=(ma + na / N * M * mb) / mfull)
se = lambda y: y.std(ddof=1) / np.sqrt(len(y))
def show(r, name=""):
    th = r['full'].mean(); eq = th * (1 - th) / (r['full'].var(ddof=1) * r['cost']); pl = r['plain']
    print(f"split{name} | {r['N']} games to the arrival, {r['na']} arrive ({100 * r['na'] / r['N']:.2f}%), {M} continuations each: {100 * r['win']:.2f}% of them win")
    print(f"split{name} | 32768 {100 * th:.2f}% +- {100 * se(r['full']):.2f} luck-adjusted | plain {100 * pl.mean():.2f}% +- {100 * se(pl):.2f} | only stage B adjusted +- {100 * se(r['bonly']):.2f}")
    print(f"split{name} | moves: {r['ma']:.0f} to the arrival, {r['mb']:.0f} per continuation; the run costs {r['N'] * r['cost']:.0f} whole games ({r['cost']:.2f} per game of stage A)")
    print(f"split{name} | at equal cost one whole game of this run is worth {eq:.2f} plain whole games (the plain count without luck is 1; plain split {pl.mean() * (1 - pl.mean()) / (pl.var(ddof=1) * r['cost']):.2f})")
a = player(P, bcol)
if not pair: show(a)
else:
    b = player(pair[0].split(','), []); assert a['N'] == b['N'], "the two players need the same games of stage A"
    show(a, " first"); show(b, " second")
    d, dp = b['full'] - a['full'], b['plain'] - a['plain']
    print(f"split pair | second minus first: {100 * d.mean():+.2f} +- {100 * se(d):.2f} luck-adjusted, paired by game of stage A | plain paired {100 * dp.mean():+.2f} +- {100 * se(dp):.2f} | not paired +- {100 * np.hypot(se(a['full']), se(b['full'])):.2f}")
