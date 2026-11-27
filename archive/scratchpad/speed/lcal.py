#!/usr/bin/env python3
"""lcal.py BASE.out PREFIX MODE [MODE ...] [--folds K]: luck columns from a fitted function of the board.
PREFIX_MODE.dump: the per-move values of luckcol --dump (the same moves in the same order in every dump).
For every move the values w_m(board) of the modes m are known for the board that came and for every board that could
have come. A logistic model P(win | values of the board) is fitted per band of 2048 of the tile sum on the boards that
came in the games of the other folds, and the luck of a move is model(board that came) - sum of p * model(board that
could have come). The model used for a game never saw that game, so each luck has mean zero and the estimate stays
unbiased. Prints the variance ratio of the luck-adjusted rate for the raw columns and for the fitted one."""
import sys, numpy as np
K = int(sys.argv[sys.argv.index('--folds') + 1]) if '--folds' in sys.argv else 8
av = sys.argv[1:]
if '--folds' in av: i = av.index('--folds'); del av[i:i + 2]
args = [a for a in av if not a.startswith('--')]; base, prefix, modes = args[0], args[1], args[2:]
D = np.loadtxt(base, ndmin=2); Z = D[:, 0]; n = len(Z); NB = 33
OFFS = None
def read(f):
    """one dump: (game, band, count, w of the board that came, w of every board that could have come). The record
    offsets are found once (all the dumps of a trace have the same moves in the same order)."""
    global OFFS
    raw = np.fromfile(f, dtype=np.uint32); f32 = raw.view(np.float32)
    if OFFS is None:
        offs = np.empty(len(raw) // 5 + 1, dtype=np.int64); i = 0; k = 0; N = len(raw)
        while i < N: offs[k] = i; k += 1; i += 4 + int(raw[i + 2])
        offs = offs[:k]; cnt = raw[offs + 2].astype(np.int64)
        start = np.repeat(offs + 4, cnt); within = np.arange(cnt.sum()) - np.repeat(np.cumsum(cnt) - cnt, cnt)
        OFFS = (offs, cnt, start + within)
    offs, cnt, idx = OFFS; assert offs[-1] + 4 + cnt[-1] == len(raw), "the dumps do not hold the same moves"
    return raw[offs].astype(np.int64), raw[offs + 1].astype(np.int64), cnt, f32[offs + 3].astype(np.float64), f32[idx].copy()
G = B = C = None; WB = {}; WS = {}
for m in modes:
    g, b, c, wb, ws = read(f"{prefix}_{m}.dump")
    if G is None: G, B, C = g, b, c
    WB[m], WS[m] = wb, ws
if G.max() + 1 < n:   # the dumps hold the first games only (luckcol --games): the fit uses these games
    n = int(G.max() + 1); D = D[:n]; Z = Z[:n]
# derived modes: the deeper value v3 only where the afterstate has at most E empty cells (the choice is made before the new
# tile comes, so the luck keeps its mean of zero), v2 elsewhere
if 'v2' in modes and 'v3' in modes:
    for E in (1, 2, 3, 4, 6):
        deep = C <= 2 * E; ds = np.repeat(deep, C); nm = f"va{E}"
        WB[nm] = np.where(deep, WB['v3'], WB['v2']); WS[nm] = np.where(ds, WS['v3'], WS['v2']); modes.append(nm)
        print(f"   va{E}: v3 on {100 * deep.mean():.1f}% of the moves, {100 * (C[deep] ** 2).sum() / (C ** 2).sum():.1f}% of the cost of v3 everywhere (by the square of the new tiles)")
M = len(G); mv = np.repeat(np.arange(M), C)                      # move of every candidate board
ne = np.repeat(C // 2, C); k = np.arange(len(mv)) - np.repeat(np.cumsum(C) - C, C)
P = np.where(k % 2 == 0, 0.9, 0.1) / ne                           # probability of every candidate board
merge = lambda X, m=2: np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(X, lam=1e-2):
    X = X[:, X.std(0) > 0]; X = X / X.std(0); idx = np.arange(n) % K; Y = np.empty(n)
    for kk in range(K):
        tr, te = idx != kk, idx == kk
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - X[te] @ b
    return Y
def column(wb, ws):                                               # band sums per game of w(came) - E w
    luck = wb - np.bincount(mv, weights=P * ws, minlength=M); col = np.zeros((n, NB)); np.add.at(col, (G, B), luck); return col
def show(name, cols):
    Y = adj(np.hstack([merge(c) for c in cols])); print(f"   {name:44s} {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f}   variance ratio {Z.var(ddof=1) / Y.var(ddof=1):5.2f}")
print(f"{n} games, {M} moves | plain count {100 * Z.mean():.2f}% +- {100 * Z.std(ddof=1) / np.sqrt(n):.2f}")
L, R = D[:, 4:4 + NB], D[:, 4 + NB:4 + 2 * NB]
show("L (first column of luck)", [L]); show("L + R (the two columns of luck)", [L, R])
raw = {m: column(WB[m], WS[m]) for m in modes}
for m in modes: show(f"{m} alone", [raw[m]]); show(f"L + {m}", [L, raw[m]])
if len(modes) > 1: show("L + " + " + ".join(modes), [L] + [raw[m] for m in modes])
# the fitted model: logistic regression per band group on the standardised values of the board that came
grp = B // 2; fold_of_game = np.arange(n) % K; fold_mv = fold_of_game[G]; zg = Z[G]
sc = {m: (WB[m].mean(), WB[m].std() + 1e-9) for m in modes}
grp_s = np.repeat(grp, C); fold_s = np.repeat(fold_mv, C)
def logit_fit(X, y, it=25, lam=1e-3):
    th = np.zeros(X.shape[1])
    for _ in range(it):
        p = 1 / (1 + np.exp(-np.clip(X @ th, -30, 30))); Wt = p * (1 - p) + 1e-9
        H = (X * Wt[:, None]).T @ X + lam * len(y) * np.eye(X.shape[1]); th = th + np.linalg.solve(H, X.T @ (y - p) - lam * len(y) * th)
    return th
def fitted(use):
    pb = np.zeros(M); ps = np.zeros(len(mv), dtype=np.float32)
    for gq in np.unique(grp):
        ing = grp == gq; ings = grp_s == gq
        FBg = np.stack([np.ones(ing.sum())] + [(WB[m][ing] - sc[m][0]) / sc[m][1] for m in use], 1)
        FSg = np.stack([np.ones(ings.sum(), dtype=np.float32)] + [((WS[m][ings] - sc[m][0]) / sc[m][1]).astype(np.float32) for m in use], 1)
        fb, fs, zz = fold_mv[ing], fold_s[ings], zg[ing]; pbg = np.zeros(ing.sum()); psg = np.zeros(ings.sum(), dtype=np.float32)
        for kk in range(K):
            tr = fb != kk
            if tr.sum() < 200 or zz[tr].min() == zz[tr].max(): continue
            th = logit_fit(FBg[tr], zz[tr])
            pbg[fb == kk] = 1 / (1 + np.exp(-np.clip(FBg[fb == kk] @ th, -30, 30))); sel = fs == kk
            psg[sel] = 1 / (1 + np.exp(-np.clip(FSg[sel] @ th.astype(np.float32), -30, 30)))
        pb[ing] = pbg; ps[ings] = psg
    return column(pb, ps)
import itertools
tests = [list(modes)] + [[m] for m in modes] + [list(c) for c in itertools.combinations(modes, 2)] if len(modes) > 1 else [list(modes)]
for use in tests:
    fit = fitted(use)
    show("fitted win probability of " + " ".join(use), [fit]); show("L + fitted " + " ".join(use), [L, fit])
