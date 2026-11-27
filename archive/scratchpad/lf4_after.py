#!/usr/bin/env python3
"""Luck-adjusted estimate of the 32768 rate (MATH.md Lemma 117) from the per-game lines of src/bin/luck.rs.
Usage: luckfit.py FILE [FILE ...] [--folds K] [--line] [--fit OTHER] | luckfit.py A [A ...] --pair B [B ...] [--both]
--pair: paired comparison of two players on the same start boards and seeds (game i of the A files against game i of
the B files): the luck-adjusted rate of each, the paired difference B - A with its error, and the plain paired count.
--line prints one line only: the estimate with the lucks in bands of 2048 and ridge 0.01.
--fit OTHER: the weights are fitted on the games of the file OTHER (another run, for example a larger run of a
player close to this one) and applied to every game of FILE. Fixed weights keep the estimate unbiased, and a small
run no longer pays for the noise of its own fit. One line is printed.
Every game gives its outcome Z (won or not) and, per band of the tile sum, the sum of the lucks of its spawns. Each
luck has mean zero, so Z - b . L is an unbiased estimate of the rate for any fixed weights b. The weights are fitted
by ridge regression on the other folds of the games (cross-fitting), so the games they are applied to did not choose
them. The table gives, per choice of regressors and ridge strength, the adjusted rate, its standard error, and the
variance ratio (how many plain games one adjusted game is worth)."""
import sys, numpy as np
if '--pair' in sys.argv:
    import numpy as np
    i = sys.argv.index('--pair'); both = '--both' in sys.argv
    fa = [x for x in sys.argv[1:i] if not x.startswith('--')]; fb = [x for x in sys.argv[i + 1:] if not x.startswith('--')]
    def load(fs):
        D = np.concatenate([np.loadtxt(f, ndmin=2) for f in fs]); NB = (D.shape[1] - 4) // 2
        m = lambda X: np.stack([X[:, j:j + 2].sum(1) for j in range(0, X.shape[1], 2)], 1)
        X = np.hstack([m(D[:, 4:4 + NB]), m(D[:, 4 + NB:4 + 2 * NB])]) if both else m(D[:, 4:4 + NB])
        return D[:, 0], X
    def adj(Z, X, K=8, lam=1e-2):
        n = len(Z); X = X[:, X.std(0) > 0]; idx = np.arange(n) % K; Y = np.empty(n)
        for k in range(K):
            tr, te = idx != k, idx == k
            sd = X[tr].std(0); sd = np.where(sd > 0, sd, 1.0)   # the scale from the training folds only (MATH.md Lemma 137)
            A = (X[tr] - X[tr].mean(0)) / sd; b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
            Y[te] = Z[te] - (X[te] / sd) @ b
        return Y
    (ZA, XA), (ZB, XB) = load(fa), load(fb); n = min(len(ZA), len(ZB)); ZA, XA, ZB, XB = ZA[:n], XA[:n], ZB[:n], XB[:n]
    YA, YB = adj(ZA, XA), adj(ZB, XB); d = YB - YA; dz = ZB - ZA; se = lambda v: 100 * v.std(ddof=1) / np.sqrt(n)
    print(f"{n} pairs | A {100 * YA.mean():.4f}% +- {se(YA):.4f} | B {100 * YB.mean():.4f}% +- {se(YB):.4f} | B - A luck-adjusted {100 * d.mean():+.4f} +- {se(d):.4f} | plain {100 * dz.mean():+.4f} +- {se(dz):.4f} ({int((dz > 0).sum())} gained, {int((dz < 0).sum())} lost)")
    sys.exit(0)
FIT = sys.argv[sys.argv.index('--fit') + 1] if '--fit' in sys.argv else None
args = [a for a in sys.argv[1:] if not a.startswith('--') and a != FIT]
LINE = '--line' in sys.argv
K = int(sys.argv[sys.argv.index('--folds') + 1]) if '--folds' in sys.argv else 8
if '--folds' in sys.argv: args.remove(str(K))
D = np.concatenate([np.loadtxt(f, ndmin=2) for f in args])
Z = D[:, 0]; n = len(Z); NB = (D.shape[1] - 4) // 2
L, R = D[:, 4:4 + NB], D[:, 4 + NB:4 + 2 * NB]
p = Z.mean(); se = Z.std(ddof=1) / np.sqrt(n)
if not LINE: print(f"{n} games | plain count {100 * p:.4f}% +- {100 * se:.4f}")
def merge(X, m): return np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(X, lam):
    X = X[:, X.std(0) > 0]
    idx = np.arange(n) % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k
        sd = X[tr].std(0); sd = np.where(sd > 0, sd, 1.0)   # the scale from the training folds only (MATH.md Lemma 137): no bias of order 1/n
        A = (X[tr] - X[tr].mean(0)) / sd; b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - (X[te] / sd) @ b
    return Y
if FIT:
    F = np.loadtxt(FIT, ndmin=2); ZF = F[:, 0]; XF = merge(F[:, 4:4 + NB], 2); X = merge(L, 2)
    keep = XF.std(0) > 0; sd = XF[:, keep].std(0); A = XF[:, keep] / sd; A = A - A.mean(0)
    b = np.linalg.solve(A.T @ A + 1e-2 * len(ZF) * np.eye(A.shape[1]), A.T @ (ZF - ZF.mean()))
    Y = Z - (X[:, keep] / sd) @ b
    print(f"32768 {100 * Y.mean():.4f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.4f} luck-adjusted with the weights of {FIT} ({len(ZF)} games) | plain count {100 * p:.4f}% +- {100 * se:.4f} | {n} games | variance ratio {Z.var(ddof=1) / Y.var(ddof=1):.1f}")
    sys.exit(0)
if LINE:
    # --both: the second column too (with luck --luck2 it holds the luck read with a win-objective network: variance ratio 2.6 against 1.8 on the full player, 2026-11-17)
    Y = adj(np.hstack([merge(L, 2), merge(R, 2)]) if '--both' in sys.argv else merge(L, 2), 1e-2)
    print(f"32768 {100 * Y.mean():.4f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.4f} luck-adjusted | plain count {100 * p:.4f}% +- {100 * se:.4f} | {n} games | variance ratio {Z.var(ddof=1) / Y.var(ddof=1):.1f}")
    sys.exit(0)
print("regressors                         ridge   adjusted rate    variance ratio")
for name, X in [("luck, bands of 1024", L), ("luck, bands of 2048", merge(L, 2)), ("luck, bands of 4096", merge(L, 4)), ("luck, one sum", L.sum(1, keepdims=True)),
                ("relative luck, bands of 1024", R), ("relative luck, bands of 2048", merge(R, 2)), ("relative luck, bands of 4096", merge(R, 4)),
                ("both, bands of 2048", np.hstack([merge(L, 2), merge(R, 2)])), ("both, bands of 4096", np.hstack([merge(L, 4), merge(R, 4)]))]:
    for lam in (1e-4, 1e-2, 1e-1):
        Y = adj(X, lam)
        print(f"{name:34s} {lam:6.0e}  {100 * Y.mean():6.4f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.4f}   {Z.var(ddof=1) / Y.var(ddof=1):5.4f}")
