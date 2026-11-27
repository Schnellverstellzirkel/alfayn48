#!/usr/bin/env python3
"""runs/speed_rluckfit.py: luck-adjusted readings of the rule player from the lists of rails --gamelist (speed agent,
2026-11-18; the method of runs/luckfit.py).
  speed_rluckfit.py LIST [LIST ..] [--folds K]
      the plain share of the games with Z = 1, and the share adjusted by the lucks (bands of the tile sum, ridge
      regression fitted on the other folds of the games, so every correction has mean zero): estimate, error, and the
      variance ratio (how many plain games one adjusted game is worth). --top B: the bands of the tile sum under 1024 B
      only (default 16: the reading of the 16384; 32 for the 32768).
  speed_rluckfit.py --two LIST_A LIST_B M [--costs CA CB]
      the two-stage reading. LIST_A: rails --stopat E --arrivals POOL --gamelist LIST_A (N games from an empty board).
      LIST_B: rails --pool POOL --poolrep M --gamelist LIST_B (M games from every arrival board, in order).
      The estimate of a game of stage A is (arrived) x (the mean of its M continuations), each continuation adjusted
      by its lucks (fitted across the other arrival boards), then the game adjusted by the lucks of stage A.
      --costs: CPU s of a game of stage A and of one continuation, for the gain at equal CPU time.
  speed_rluckfit.py --chain LIST_1 M_2 LIST_2 [M_3 LIST_3 ..] [--cpu SECONDS] [--plaincost SECONDS]
      a reading in several stages (runs/speed_split_rails.sh writes the lists). LIST_1: the first stage, one game per
      start board, Z = arrived at the first stop. LIST_k: M_k games from every board that arrived at stage k - 1, in
      order, Z = arrived at stop k (the last stop is the tile that is judged). The value of a game is (arrived) x
      (the mean of the values of its M continuations); the estimate is the mean value of the games of stage 1, and
      its error comes from their spread, so it is right whatever the continuations share. No luck column is used.
      --cpu: the CPU time of all the stages; --plaincost: the CPU time of one plain game from a start board to its
      end. With both, the gain at equal CPU time against plain games is printed."""
import sys, numpy as np
a = sys.argv[1:]; K = int(a[a.index('--folds') + 1]) if '--folds' in a else 8
TOP = int(a[a.index('--top') + 1]) if '--top' in a else 16   # --top B: only the lucks of the bands under B (tile sum under 1024 B) are used; 16 for the 16384, 32 for the 32768
def load(fs):
    D = np.concatenate([np.loadtxt(f, ndmin=2) for f in fs]); NB = (D.shape[1] - 4) // 2
    L, R = D[:, 4:4 + NB].copy(), D[:, 4 + NB:4 + 2 * NB].copy(); L[:, TOP:] = 0; R[:, TOP:] = 0   # the lucks after the tile is made say nothing about making it
    return D[:, 0], L, R
def merge(X, m): return np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(Z, X, lam, groups=None):
    """Z - b . X with b fitted on the other folds (folds by group: all the games of a group share a fold)"""
    n = len(Z); keep = X.std(0) > 0
    if keep.sum() == 0: return Z.copy()
    X = X[:, keep]; X = X / X.std(0); g = np.arange(n) if groups is None else groups; idx = g % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - X[te] @ b
    return Y
def best(Z, L, R, groups=None, show=None):
    out = []
    for name, X in [("luck, bands of 1024", L), ("luck, bands of 2048", merge(L, 2)), ("luck, bands of 4096", merge(L, 4)), ("luck, one sum", L.sum(1, keepdims=True)),
                    ("second luck, bands of 2048", merge(R, 2)), ("both, bands of 2048", np.hstack([merge(L, 2), merge(R, 2)])), ("both, bands of 4096", np.hstack([merge(L, 4), merge(R, 4)]))]:
        if X.std() == 0: continue
        for lam in (1e-3, 1e-2, 1e-1):
            Y = adj(Z, X, lam, groups); out.append((Z.var(ddof=1) / max(Y.var(ddof=1), 1e-30), name, lam, Y))
            if show: print(f"{name:28s} {lam:6.0e}  {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(len(Z)):.2f}   {out[-1][0]:5.2f}")
    return out
if '--chain' in a:
    i = a.index('--chain'); rest = a[i + 1:]
    items = []; j = 0
    while j < len(rest) and not rest[j].startswith('--'): items.append(rest[j]); j += 1
    lists = [items[0]] + items[2::2]; Ms = [1] + [int(x) for x in items[1::2]]
    Zs = [np.loadtxt(f, ndmin=2)[:, 0] for f in lists]; val = Zs[-1].astype(float); shares = []
    for k in range(len(lists) - 1, 0, -1):
        M = Ms[k]; na = int(Zs[k - 1].sum()); nb = len(val) // M; assert nb <= na, f"stage {k + 1} holds {len(val)} games, more than {M} for each of the {na} arrivals of stage {k}"
        shares.append((k + 1, len(Zs[k]), 100 * Zs[k].mean()))
        up = np.zeros(len(Zs[k - 1])); idx = np.flatnonzero(Zs[k - 1] > 0)
        if nb < na: print(f"note: stage {k + 1} holds the continuations of the first {nb} of the {na} arrivals of stage {k}; the others count as not continued"); up[idx[nb:]] = np.nan
        up[idx[:nb]] = val[:nb * M].reshape(nb, M).mean(1); val = up
    val = val[~np.isnan(val)] if np.isnan(val).any() else val
    n = len(val); est = val.mean(); se = val.std(ddof=1) / np.sqrt(n)
    print(f"stage 1: {len(Zs[0])} games, {100 * Zs[0].mean():.1f}% arrive | " + " | ".join(f"stage {k}: {m} games, {sh:.1f}% arrive" for k, m, sh in reversed(shares)))
    print(f"share of the start boards that reach the last stop: {100 * est:.3f}% +- {100 * se:.3f} ({n} start boards, {int(Zs[-1].sum())} games reached it in the last stage)")
    if est > 0:
        worth = est * (1 - est) / (se * se)   # plain games that give this error
        line = f"plain games for the same error: {worth:.0f}"
        if '--cpu' in a and '--plaincost' in a: cpu = float(a[a.index('--cpu') + 1]); pc = float(a[a.index('--plaincost') + 1]); line += f" = {worth * pc:.0f} CPU s against {cpu:.0f} CPU s spent: gain {worth * pc / cpu:.1f} at equal CPU time"
        print(line)
    sys.exit(0)
if '--two' not in a:
    files = [x for i, x in enumerate(a) if not x.startswith('--') and not (i > 0 and a[i - 1] in ('--folds', '--top'))]
    Z, L, R = load(files); n = len(Z)
    print(f"{n} games | plain share {100 * Z.mean():.2f}% +- {100 * Z.std(ddof=1) / np.sqrt(n):.2f}")
    print("regressors                    ridge   adjusted share   variance ratio"); best(Z, L, R, show=True)
    sys.exit(0)
i = a.index('--two'); fa, fb, M = a[i + 1], a[i + 2], int(a[i + 3])
ZA, LA, RA = load([fa]); ZB, LB, RB = load([fb]); N = len(ZA); arr = np.flatnonzero(ZA > 0); nb = len(ZB) // M
assert nb <= len(arr), f"{len(ZB)} continuations are more than {M} for each of the {len(arr)} games that arrived"
if nb < len(arr): print(f"note: stage B holds the continuations of the first {nb} of the {len(arr)} games that arrived; the games of stage A after them are left out"); keepA = np.arange(N) <= arr[nb - 1]; ZA, LA, RA = ZA[keepA], LA[keepA], RA[keepA]; N = len(ZA); arr = arr[:nb]
ZB, LB, RB = ZB[:nb * M], LB[:nb * M], RB[:nb * M]; grp = np.repeat(np.arange(nb), M)
p_arr = ZA.mean(); pB = ZB.mean(); p = p_arr * pB
def stageA(yb):   # the per-game value of stage A from the per-continuation values, plain and adjusted by the lucks of stage A
    V = np.zeros(N); V[arr] = yb.reshape(nb, M).mean(1); return V
V0 = stageA(ZB); print(f"stage A: {N} games, {len(arr)} arrived ({100 * p_arr:.2f}%) | stage B: {M} continuations each, {100 * pB:.2f}% reach the tile | whole game {100 * V0.mean():.2f}%")
plain_var = V0.mean() * (1 - V0.mean())   # the variance of one plain game
rows = [("two stages, no luck", V0)]
cand = best(ZB, LB, RB, groups=grp)
if cand:
    r, name, lam, YB = max(cand, key=lambda c: c[0]); V1 = stageA(YB); rows.append((f"continuations adjusted ({name}, ridge {lam:g}: {r:.2f} per continuation)", V1))
    candA = best(V1, LA, RA)
    if candA: r2, name2, lam2, V2 = max(candA, key=lambda c: c[0]); rows.append((f"and the game adjusted by the lucks of stage A ({name2}, ridge {lam2:g})", V2))
cA, cB = (float(a[a.index('--costs') + 1]), float(a[a.index('--costs') + 2])) if '--costs' in a else (None, None)
for name, V in rows:
    se = V.std(ddof=1) / np.sqrt(N); worth = plain_var / V.var(ddof=1)
    line = f"{name}: {100 * V.mean():.2f}% +- {100 * se:.2f} | one game of stage A with its {M} continuations is worth {worth:.2f} plain games"
    if cA is not None: cost2 = cA + p_arr * M * cB; cost1 = cA + p_arr * cB; line += f" for the CPU time of {cost2 / cost1:.2f}: gain {worth / (cost2 / cost1):.2f} at equal CPU time"
    print(line)
