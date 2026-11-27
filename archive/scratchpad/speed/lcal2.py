#!/usr/bin/env python3
"""lcal2.py BASE.out PREFIX TEST [TEST ...] [--folds K] [--knots N] [--diag TEST]: luck columns from a fitted win model.
TEST is a list of modes joined by commas (u2,v2). PREFIX_MODE.dump are the per-move values of luckcol --dump.
Per group of two bands a logistic model P(win | values of the board) is fitted on the boards that came in the games
of the other folds (values clipped, N hinge terms per mode at quantiles of the training rows). The luck of a move is
model(board that came) - sum of p * model(board that could have come). The model used for a game never saw that game,
so every luck term has mean zero and the estimate stays unbiased."""
import sys, time, numpy as np
av = sys.argv[1:]
def opt(name, d):
    if name in av: i = av.index(name); v = av[i + 1]; del av[i:i + 2]; return v
    return d
PER = int(opt("--per", 2)); MINB = int(opt("--minband", 0)); K = int(opt('--folds', 8)); NK = int(opt('--knots', 3)); diag = opt('--diag', None); SUB = int(opt('--sub', 150000))
base, prefix, tests = av[0], av[1], [t.split(',') for t in av[2:]]
modes = sorted({m for t in tests for m in t})
D = np.loadtxt(base, ndmin=2); Z = D[:, 0]; n = len(Z); NB = 33; t0 = time.time()
OFFS = None
def read(f):
    """one dump through a memory map; only the moves of the bands from MINB on are kept"""
    global OFFS
    raw = np.memmap(f, dtype=np.uint32, mode='r'); f32 = raw.view(np.float32)
    if OFFS is None:
        N = len(raw); offs = []; i = 0; CH = 1 << 22
        while i < N:                       # walk the records chunk by chunk (a chunk is copied to memory, then walked)
            buf = np.array(raw[i:min(N, i + CH)]); j = 0; lim = len(buf) - 4 if i + CH < N else len(buf)
            lst = buf.tolist()
            while j < lim:
                nx = j + 4 + lst[j + 2]
                if nx > len(lst) and i + CH < N: break
                if lst[j + 1] >= MINB: offs.append(i + j)
                j = nx
            i += j
        offs = np.array(offs, dtype=np.int64); cnt = np.array(raw[offs + 2]).astype(np.int64)
        start = np.repeat(offs + 4, cnt); within = np.arange(cnt.sum()) - np.repeat(np.cumsum(cnt) - cnt, cnt)
        OFFS = (offs, cnt, start + within)
    offs, cnt, idx = OFFS
    return np.array(raw[offs]).astype(np.int32), np.array(raw[offs + 1]).astype(np.int32), cnt, np.array(f32[offs + 3]), np.array(f32[idx])
G = B = C = None; WB = {}; WS = {}
for m in modes:
    g, b, c, wb, ws = read(f"{prefix}_{m}.dump")
    if G is None: G, B, C = g, b, c
    WB[m], WS[m] = wb, ws
OFFS = None
M = len(G); NS = int(C.sum()); first = np.cumsum(C) - C
mv = np.repeat(np.arange(M, dtype=np.int32), C)
kk_ = np.arange(NS) - np.repeat(first, C); P = (np.where(kk_ % 2 == 0, 0.9, 0.1) / np.repeat(C // 2, C)).astype(np.float32); del kk_
grp = B // PER; fold_g = np.arange(n) % K; fold_mv = fold_g[G].astype(np.int8); zg = Z[G]
merge = lambda X, m=2: np.stack([X[:, i:i + m].sum(1) for i in range(0, X.shape[1], m)], 1)
def adj(X, lam=1e-2):
    X = X[:, X.std(0) > 0]; X = X / X.std(0); Y = np.empty(n)
    for kk in range(K):
        tr, te = fold_g != kk, fold_g == kk
        A = X[tr] - X[tr].mean(0); b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean()))
        Y[te] = Z[te] - X[te] @ b
    return Y
vr = lambda Y: Z.var(ddof=1) / Y.var(ddof=1)
def show(name, cols, extra=""):
    Y = adj(np.hstack([merge(c) for c in cols])); print(f"   {name:46s} {100 * Y.mean():6.2f}% +- {100 * Y.std(ddof=1) / np.sqrt(n):.2f}   variance ratio {vr(Y):5.2f}{extra}", flush=True)
def bands(x):
    col = np.zeros((n, NB)); np.add.at(col, (G, B), x); return col
print(f"{n} games, {M} moves, {NS} boards that could have come, read in {time.time() - t0:.0f} s | plain count {100 * Z.mean():.2f}% +- {100 * Z.std(ddof=1) / np.sqrt(n):.2f}", flush=True)
L, R = D[:, 4:4 + NB], D[:, 4 + NB:4 + 2 * NB]
show("L (first column of luck)", [L]); show("L + R (the two columns of luck)", [L, R])
def feats(vals, spec):
    cols = [np.ones(len(vals[0]), dtype=np.float32)]
    for v, (lo, hi, mu, sd, kn) in zip(vals, spec):
        x = ((np.clip(v, lo, hi) - mu) / sd).astype(np.float32); cols.append(x)
        for q in kn: cols.append(np.maximum(x - q, 0))
    return np.stack(cols, 1)
def logit_fit(X, y, it=12, lam=1e-3):
    X = X.astype(np.float64); th = np.zeros(X.shape[1]); th[0] = np.log(max(y.mean(), 1e-3) / max(1 - y.mean(), 1e-3))
    for _ in range(it):
        p = 1 / (1 + np.exp(-np.clip(X @ th, -30, 30))); Wt = p * (1 - p) + 1e-9; reg = lam * len(y) * np.eye(X.shape[1]); reg[0, 0] = 0
        th = th + np.linalg.solve((X * Wt[:, None]).T @ X + reg, X.T @ (y - p) - reg @ th)
    return th
sig = lambda t: 1 / (1 + np.exp(-np.clip(t, -30, 30)))
rng = np.random.default_rng(1)
# per group: the rows of the boards that came and of the boards that could have come
groups = []
for gq in np.unique(grp):
    ib = np.flatnonzero(grp == gq); lo, hi = first[ib[0]], first[ib[-1]] + C[ib[-1]]
    groups.append((gq, ib))
grp_s = np.repeat(grp.astype(np.int8), C); fold_s = np.repeat(fold_mv, C)
PB = {tuple(t): np.zeros(M) for t in tests}; EW = {tuple(t): np.zeros(M) for t in tests}
for gq, ib in groups:
    isb = np.flatnonzero(grp_s == gq); fb, fs, zz = fold_mv[ib], fold_s[isb], zg[ib]
    vb = {m: WB[m][ib] for m in modes}; vs = {m: WS[m][isb] for m in modes}
    # known outcomes are not fitted: a board without a move is lost (w = 0 exactly in every mode), a board where a move
    # makes the 32768 is won (the win modes give 1e6 or more). Both are functions of the board alone.
    vm = [m for m in modes if not m.startswith('u')]
    deadb, deads = vb[modes[0]] == 0, vs[modes[0]] == 0
    wonb = np.zeros(len(ib), bool); wons = np.zeros(len(isb), bool)
    for m in vm: wonb |= vb[m] >= 1e6; wons |= vs[m] >= 1e6
    openb = ~deadb & ~wonb
    for t in tests:
        pbg = np.zeros(len(ib)); psg = np.zeros(len(isb), dtype=np.float32)
        for kk in range(K):
            tr = np.flatnonzero((fb != kk) & openb)
            if len(tr) > SUB: tr = rng.choice(tr, SUB, replace=False)
            if len(tr) < 200 or zz[tr].min() == zz[tr].max(): pbg[fb == kk] = zz[tr].mean() if len(tr) else 0; psg[fs == kk] = pbg[fb == kk][0] if (fb == kk).any() else 0; continue
            spec = []
            for m in t:
                x = vb[m][tr]; lo, hi = np.quantile(x, [0.002, 0.998]); mu, sd = x.mean(), x.std() + 1e-9
                kn = [(q - mu) / sd for q in np.quantile(x, np.linspace(0, 1, NK + 2)[1:-1])] if NK else []
                spec.append((lo, hi, mu, sd, kn))
            th = logit_fit(feats([vb[m][tr] for m in t], spec), zz[tr])
            te = np.flatnonzero(fb == kk); pbg[te] = sig(feats([vb[m][te] for m in t], spec) @ th)
            ts = np.flatnonzero(fs == kk); th32 = th.astype(np.float32)
            for a in range(0, len(ts), 2000000):
                s = ts[a:a + 2000000]; psg[s] = sig(feats([vs[m][s] for m in t], spec) @ th32)
        pbg[deadb] = 0; psg[deads] = 0; pbg[wonb] = 1; psg[wons] = 1
        PB[tuple(t)][ib] = pbg; EW[tuple(t)][ib] = np.bincount(mv[isb] - ib[0], weights=P[isb] * psg, minlength=ib[-1] - ib[0] + 1)[ib - ib[0]]
    print(f"   group {gq}: {len(ib)} moves, {time.time() - t0:.0f} s", file=sys.stderr, flush=True)
FIT = {}
for t in tests:
    pb, ew = PB[tuple(t)], EW[tuple(t)]; col = bands(pb - ew); FIT[tuple(t)] = col; name = " ".join(t)
    Yd = Z - col.sum(1)
    show("fitted " + name, [col], f"   | with coefficient 1: {vr(Yd):5.2f}"); show("L + fitted " + name, [L, col]); show("L + R + fitted " + name, [L, R, col])
if diag:
    t = tuple(diag.split(',')); pb, ew = PB[t], EW[t]
    same = np.concatenate([[False], G[1:] == G[:-1]]); delta = np.where(same, ew - np.concatenate([[0], pb[:-1]]), 0.0)   # E[w(next) | move] - w(board): the error of the model on the move
    lastrec = np.concatenate([G[1:] != G[:-1], [True]]); firstrec = ~same
    start = np.zeros(n); start[G[firstrec]] = ew[firstrec]; end = np.zeros(n); end[G[lastrec]] = pb[lastrec]
    lk, dl = bands(pb - ew), bands(delta); tot = Z.var(ddof=1)
    print(f"where the variance of the outcome goes with the fitted model of {' '.join(t)} (parts of the variance of a game, {tot:.4f}):")
    print(f"   start {start.var(ddof=1) / tot:6.3f} | luck {lk.sum(1).var(ddof=1) / tot:6.3f} | model error on the moves {dl.sum(1).var(ddof=1) / tot:6.3f} | end (outcome minus the model on the last board) {(Z - end).var(ddof=1) / tot:6.3f} | outcome minus luck {(Z - lk.sum(1)).var(ddof=1) / tot:6.3f}")
    for b in range(0, NB, 2):
        a, d = lk[:, b:b + 2].sum(1), dl[:, b:b + 2].sum(1)
        if a.std() == 0: continue
        print(f"   bands {b:2d}-{b + 1:2d}: luck {a.var(ddof=1) / tot:6.3f} | model error on the moves {d.var(ddof=1) / tot:6.3f} (mean {d.mean():+.4f})")
