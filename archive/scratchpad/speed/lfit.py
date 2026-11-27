#!/usr/bin/env python3
"""lfit.py BASE.out [NAME=FILE.col ...]: variance ratio of the luck-adjusted 32768 rate for choices of luck columns.
BASE.out: the per-game lines of luck (outcome, the luck column L of the search values, the second column R).
FILE.col: 33 band sums per game from luckcol. Same fit as runs/luckfit.py --line: bands of 2048, ridge 0.01, weights
fitted on the other folds (8 folds), so each game is adjusted with weights it did not choose."""
import sys, numpy as np, itertools
D = np.loadtxt(sys.argv[1], ndmin=2); Z = D[:, 0]; n = len(Z); NB = (D.shape[1] - 4) // 2
cols = {'L': D[:, 4:4 + NB], 'R': D[:, 4 + NB:4 + 2 * NB]}
for a in sys.argv[2:]:
    if '=' in a: k, f = a.split('=', 1); cols[k] = np.loadtxt(f, ndmin=2)[:n]
merge = lambda X, m=2: np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(X, lam=1e-2, K=8):
    X = X[:, X.std(0) > 0]; X = X / X.std(0); idx = np.arange(n) % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - X[te] @ b
    return Y
print(f"{n} games | plain count {100 * Z.mean():.2f}% +- {100 * Z.std(ddof=1) / np.sqrt(n):.2f}")
names = list(cols); sets = [c for r in (1, 2, 3) for c in itertools.combinations(names, r)]
rows = []
for s in sets:
    Y = adj(np.hstack([merge(cols[k]) for k in s])); rows.append((Z.var(ddof=1) / Y.var(ddof=1), s, Y))
for ratio, s, Y in sorted(rows, key=lambda r: -r[0])[:int(sys.argv[-1]) if sys.argv[-1].isdigit() else 14]:
    print(f"   {' + '.join(s):28s} {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f}   variance ratio {ratio:5.2f}")
