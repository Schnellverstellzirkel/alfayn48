#!/usr/bin/env python3
"""lfine.py BASE.out TRACE PREFIX MODE... [--minband B] [--save FILE]: do finer bands of the tile sum in the last stage help?
Per-move lucks of the modes from the dumps, the tile sum of the afterstate from the trace (same move order)."""
import sys, time, numpy as np
av = sys.argv[1:]
def opt(name, d):
    if name in av: i = av.index(name); v = av[i + 1]; del av[i:i + 2]; return v
    return d
MINB = int(opt('--minband', 28)); K = int(opt('--folds', 8)); save = opt('--save', None)
base, trace, prefix, modes = av[0], av[1], av[2], av[3:]
D = np.loadtxt(base, ndmin=2); Z = D[:, 0]; n = len(Z); NB = 33; t0 = time.time()
raw = np.fromfile(trace, dtype=np.uint64); z = raw == 0; game = np.cumsum(z) - z; st = np.concatenate([[0], np.flatnonzero(z)[:-1] + 1])
within = np.arange(len(raw)) - st[np.minimum(game, len(st) - 1)]; isx = (~z) & (within % 2 == 1); X = raw[isx]; del raw, z, game, within, isx
ts = np.zeros(len(X), dtype=np.int64)
for i in range(16): e = ((X >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); ts += np.where(e > 0, 1 << e, 0)
OFFS = None
def read(f):
    global OFFS
    rw = np.memmap(f, dtype=np.uint32, mode='r'); f32 = rw.view(np.float32)
    if OFFS is None:
        N = len(rw); offs = []; ords = []; i = 0; CH = 1 << 22; o = 0
        while i < N:
            buf = np.array(rw[i:min(N, i + CH)]); lst = buf.tolist(); j = 0; more = i + CH < N; lim = len(lst) - 4 if more else len(lst)
            while j < lim:
                nx = j + 4 + lst[j + 2]
                if nx > len(lst) and more: break
                if lst[j + 1] >= MINB: offs.append(i + j); ords.append(o)
                o += 1; j = nx
            i += j
        offs = np.array(offs, dtype=np.int64); cnt = np.array(rw[offs + 2]).astype(np.int64)
        start = np.repeat(offs + 4, cnt); wi = np.arange(cnt.sum()) - np.repeat(np.cumsum(cnt) - cnt, cnt)
        OFFS = (offs, cnt, start + wi, np.array(ords), o)
    offs, cnt, idx, ords, tot = OFFS
    return np.array(rw[offs]).astype(np.int64), np.array(rw[offs + 1]).astype(np.int64), cnt, np.array(f32[offs + 3]).astype(np.float64), np.array(f32[idx])
G = B = C = None; LK = {}
for m in modes:
    g, b, c, wb, ws = read(f"{prefix}_{m}.dump")
    if G is None:
        G, B, C = g, b, c; M = len(G); mv = np.repeat(np.arange(M), C); k = np.arange(len(mv)) - np.repeat(np.cumsum(C) - C, C); P = np.where(k % 2 == 0, 0.9, 0.1) / np.repeat(C // 2, C)
    LK[m] = wb - np.bincount(mv, weights=P * ws, minlength=M)
ords, tot = OFFS[3], OFFS[4]; assert tot == len(ts), (tot, len(ts)); T = ts[ords]; assert ((T >> 10).clip(max=32) == B).all(), "tile sums of the trace do not give the bands of the dump"
print(f"{n} games, {M} moves from band {MINB} on, {time.time() - t0:.0f} s | plain {100 * Z.mean():.2f}% +- {100 * Z.std(ddof=1) / np.sqrt(n):.2f}", flush=True)
fold = np.arange(n) % K
def adj(X, lam=1e-2):
    X = X[:, X.std(0) > 0]; X = X / X.std(0); Y = np.empty(n)
    for kk in range(K):
        tr, te = fold != kk, fold == kk
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean())); Y[te] = Z[te] - X[te] @ b
    return Y
merge = lambda X, m=2: np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def show(name, X, lam=1e-2):
    Y = adj(X, lam); print(f"   {name:58s} {X.shape[1]:3d} regressors  {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f}   variance ratio {Z.var(ddof=1) / Y.var(ddof=1):5.2f}", flush=True); return Y
L, R = merge(D[:, 4:4 + NB]), merge(D[:, 4 + NB:4 + 2 * NB])
show("L + R as recorded (33 bands of 1024, merged by 2)", np.hstack([L, R]))
def cols(m, W, lo=30720):
    """sums of the lucks of mode m: bands of 2048 below lo, bands of W from lo to 32768, one band above"""
    fb = np.where(T < lo, (T >> 11) - (MINB >> 1), (lo >> 11) - (MINB >> 1) + np.minimum((T - lo) // W, (32768 - lo) // W)); nb = int(fb.max()) + 1
    col = np.zeros((n, nb)); np.add.at(col, (G, fb), LK[m]); return col
for W in (2048, 1024, 512, 256, 128, 64):
    for use in ([m] for m in modes):
        show(f"L + {use[0]} from band {MINB}, bands of {W} from 30720", np.hstack([L] + [cols(m, W) for m in use]))
    if len(modes) > 1:
        show(f"L + R + {' + '.join(modes[1:])}, bands of {W} from 30720", np.hstack([L, R] + [cols(m, W) for m in modes[1:]]))
        show(f"L + {' + '.join(modes)}, bands of {W} from 30720", np.hstack([L] + [cols(m, W) for m in modes]))
        show(f"the same, ridge 0.05", np.hstack([L] + [cols(m, W) for m in modes]), 0.05)
# the last stage alone (what the continuations of a split run see): games that arrive at SUM, lucks from SUM on
SUM = 31744; arr = np.zeros(n, bool); arr[G[T >= SUM]] = True; ga = np.flatnonzero(arr); za = Z[ga]; fa = np.arange(len(ga)) % K
def adja(X, lam=1e-2):
    X = X[:, X.std(0) > 0]; X = X / X.std(0); Y = np.empty(len(za))
    for kk in range(K):
        tr, te = fa != kk, fa == kk
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (za[tr] - za[tr].mean())); Y[te] = za[te] - X[te] @ b
    return Y
def showa(name, X): Y = adja(X); print(f"   after {SUM}: {name:50s} {X.shape[1]:3d} regressors   variance ratio {za.var(ddof=1) / Y.var(ddof=1):5.2f}", flush=True)
La, Ra = D[ga][:, 4 + 31:4 + NB], D[ga][:, 4 + NB + 31:4 + 2 * NB]
def colsa(m, W):
    sel = T >= SUM; fb = np.minimum((T[sel] - SUM) // W, (32768 - SUM) // W); col = np.zeros((n, int(fb.max()) + 1)); np.add.at(col, (G[sel], fb), LK[m][sel]); return col[ga]
print(f"{len(ga)} games arrive at {SUM}, {100 * za.mean():.2f}% of them win")
showa("L + R as recorded", np.hstack([La, Ra]))
for W in (512, 256, 128, 64):
    for use in (['v2'], ['v1', 'v2'], ['v1', 'v2', 'u2']):
        if all(m in LK for m in use): showa(f"L + R + {' + '.join(use)} in bands of {W}", np.hstack([La, Ra] + [colsa(m, W) for m in use]))
