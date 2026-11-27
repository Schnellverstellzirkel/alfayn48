#!/usr/bin/env python3
"""Luck-adjusted estimate of the 32768 rate (MATH.md Lemma 117) from the per-game lines of src/bin/luck.rs.
Usage: luckfit.py FILE [FILE ...] [--folds K] [--line] [--fit OTHER] | luckfit.py A [A ...] --pair B [B ...] [--both]
--pair: paired comparison of two players on the same start boards and seeds (game i of the A files against game i of
the B files): the luck-adjusted rate of each, the paired difference B - A with its error, and the plain paired count.
--pair also checks the pairing of the luck columns (architecture agent, 2026-11-23): on the games that are the same in both arms
(same outcome, moves, score and last board) a luck column read through the same function is the same number. The main column
uses each arm's own search values, so it differs between arms whenever the network or the search differs. Every column stays
of mean zero (each arm alone is unbiased), but a column that differs between the arms is not paired: its luck-adjusted
difference loses the cancelling of the shared luck and can be noisier than plain. A line "check" gives the relative
difference of each column on the same games and warns above 0.25. When the second columns agree (--luck2 with one network in
both arms) the read with the second column alone is printed too. --common SUF: a common column for both arms from files
X.SUF beside every X.out (33 numbers per game, as runs of src/bin/luckcol.rs on the traces write them, for example f94
in mode u2 or v1); its read is printed too. The main line stays the last line.
"Same" means the same outcome, moves, score and last board: paths can still differ in the middle and meet again, so even a common
column differs a little on them (gb_f94 against gb_t8w: 803 such games, 88 with the very same path, where the common column differs by 0).
Each read line ends with "gap": the luck-adjusted difference less the plain one, with its error. Both reads are unbiased, so the gap is
their disagreement in units of its own spread.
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
    SUF = sys.argv[sys.argv.index('--common') + 1] if '--common' in sys.argv else None
    fa = [x for x in sys.argv[1:i] if not x.startswith('--') and x != SUF]; fb = [x for x in sys.argv[i + 1:] if not x.startswith('--') and x != SUF]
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
    dz = ZB - ZA; se = lambda v: 100 * v.std(ddof=1) / np.sqrt(n)
    def line(lab, YA, YB):
        d = YB - YA; g = d - dz; return f"{lab}{n} pairs | A {100 * YA.mean():.2f}% +- {se(YA):.2f} | B {100 * YB.mean():.2f}% +- {se(YB):.2f} | B - A luck-adjusted {100 * d.mean():+.2f} +- {se(d):.2f} | plain {100 * dz.mean():+.2f} +- {se(dz):.2f} ({int((dz > 0).sum())} gained, {int((dz < 0).sum())} lost) | gap {100 * g.mean():+.2f} +- {se(g):.2f}"
    # the pairing check: on the same games, does each column read the same luck in both arms?
    RA = np.concatenate([np.loadtxt(f, ndmin=2) for f in fa])[:n]; RB = np.concatenate([np.loadtxt(f, ndmin=2) for f in fb])[:n]; NB = (RA.shape[1] - 4) // 2
    same = np.all(RA[:, :4] == RB[:, :4], 1) & (RA[:, -1] == RB[:, -1])
    def rel(c0):
        a, b = RA[same, c0:c0 + NB].sum(1), RB[same, c0:c0 + NB].sum(1); q = np.sqrt(np.mean(a ** 2)) if len(a) else 0.0
        return np.sqrt(np.mean((a - b) ** 2)) / q if q > 0 else float('nan')
    r1, r2 = rel(4), rel(4 + NB)
    warn = "" if not (r1 > 0.25) else " | WARNING: the main column reads luck through different functions in the two arms (other network or other search): its luck-adjusted difference is not paired; read plain, or a common column (--common, or --luck2 with one network in both arms)"
    print(f"check: {int(same.sum())} of {n} games the same in both arms | relative difference on them: main column {r1:.3f}, second column {r2:.3f}{warn}")
    m2 = lambda X: np.stack([X[:, j:j + 2].sum(1) for j in range(0, X.shape[1], 2)], 1)
    if r2 < 0.02: print(line("second column alone (the same in both arms): ", adj(ZA, m2(RA[:, 4 + NB:4 + 2 * NB])), adj(ZB, m2(RB[:, 4 + NB:4 + 2 * NB]))))
    if SUF:
        cf = lambda fs: np.concatenate([np.loadtxt(f[:-4] + SUF if f.endswith('.out') else f + SUF, ndmin=2) for f in fs])[:n]
        CA, CB = cf(fa), cf(fb); assert len(CA) == n and len(CB) == n, "a common column file has fewer games than its .out"
        a, b = CA[same].sum(1), CB[same].sum(1); rc = np.sqrt(np.mean((a - b) ** 2)) / max(np.sqrt(np.mean(a ** 2)), 1e-300)
        print(line(f"common column {SUF} (relative difference on the same games {rc:.3f}): ", adj(ZA, m2(CA)), adj(ZB, m2(CB))))
        print(line(f"common column {SUF} with the main columns: ", adj(ZA, np.hstack([m2(CA), XA])), adj(ZB, np.hstack([m2(CB), XB]))))
    YA, YB = adj(ZA, XA), adj(ZB, XB); d = YB - YA
    print(f"{n} pairs | A {100 * YA.mean():.2f}% +- {se(YA):.2f} | B {100 * YB.mean():.2f}% +- {se(YB):.2f} | B - A luck-adjusted {100 * d.mean():+.2f} +- {se(d):.2f} | plain {100 * dz.mean():+.2f} +- {se(dz):.2f} ({int((dz > 0).sum())} gained, {int((dz < 0).sum())} lost)")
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
if not LINE: print(f"{n} games | plain count {100 * p:.2f}% +- {100 * se:.2f}")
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
    print(f"32768 {100 * Y.mean():.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f} luck-adjusted with the weights of {FIT} ({len(ZF)} games) | plain count {100 * p:.2f}% +- {100 * se:.2f} | {n} games | variance ratio {Z.var(ddof=1) / Y.var(ddof=1):.1f}")
    sys.exit(0)
if LINE:
    # --both: the second column too (with luck --luck2 it holds the luck read with a win-objective network: variance ratio 2.6 against 1.8 on the full player, 2026-11-17)
    Y = adj(np.hstack([merge(L, 2), merge(R, 2)]) if '--both' in sys.argv else merge(L, 2), 1e-2)
    print(f"32768 {100 * Y.mean():.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f} luck-adjusted | plain count {100 * p:.2f}% +- {100 * se:.2f} | {n} games | variance ratio {Z.var(ddof=1) / Y.var(ddof=1):.1f}")
    sys.exit(0)
print("regressors                         ridge   adjusted rate    variance ratio")
for name, X in [("luck, bands of 1024", L), ("luck, bands of 2048", merge(L, 2)), ("luck, bands of 4096", merge(L, 4)), ("luck, one sum", L.sum(1, keepdims=True)),
                ("relative luck, bands of 1024", R), ("relative luck, bands of 2048", merge(R, 2)), ("relative luck, bands of 4096", merge(R, 4)),
                ("both, bands of 2048", np.hstack([merge(L, 2), merge(R, 2)])), ("both, bands of 4096", np.hstack([merge(L, 4), merge(R, 4)]))]:
    for lam in (1e-4, 1e-2, 1e-1):
        Y = adj(X, lam)
        print(f"{name:34s} {lam:6.0e}  {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f}   {Z.var(ddof=1) / Y.var(ddof=1):5.2f}")
