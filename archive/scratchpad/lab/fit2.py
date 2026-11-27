# Label-cost test on 3x3 to 512: n-tuple fits on the builds of the 64 and 32 from several kinds of labels.
# usage: fit2.py DIR KIND N SEED OUT.bin
#   KIND roll1   : N states drawn by visit mass, one rollout of the depth-8 player each; cost = leaves of its searches
#        d2roll1 : the same with rollouts of the depth-2 player
#        search2|search4|search8 : the depth-k heuristic search value (heuristic scale, use with FITRAW); cost = tree leaves
#        tdL     : N whole games of the depth-8 player, TD(lambda) with lambda = L (td1 = Monte Carlo returns), fitted
#                  iteration bootstrapping from the current fit; cost = leaves of all searches in those games
import sys, numpy as np
D, kind, N, seed, out = sys.argv[1], sys.argv[2], int(float(sys.argv[3])), int(sys.argv[4]), sys.argv[5]
import os
def load_states(D):
    # cache: the hex state column as uint64 and the other columns as float64
    if not os.path.exists(f"{D}/fit_states.npz"):
        S, R = [], []
        with open(f"{D}/fit_states.tsv") as fh:
            for ln in fh:
                p = ln.split('\t'); S.append(int(p[0], 16)); R.append([float(v) for v in p[1:]])
        np.savez(f"{D}/fit_states.npz", S=np.array(S, dtype=np.uint64), R=np.array(R))
    z = np.load(f"{D}/fit_states.npz"); return z['S'], z['R']
S, R = load_states(D)
col = lambda j: R[:, j - 1]
vs, vp, m, h = col(2), col(3), col(4), {k: np.nan_to_num(col(c), nan=-1000.0) for k, c in [(2, 6), (4, 7), (8, 8)]}   # dead boards: eval -1000
nk = {2: col(9), 4: col(10), 8: col(11)}; rc8, vp2, rc2 = col(12), col(13), col(14)
pos = {int(s): i for i, s in enumerate(S)}
maps = [lambda r, c: (r, c), lambda r, c: (r, 2 - c), lambda r, c: (2 - r, c), lambda r, c: (2 - r, 2 - c),
        lambda r, c: (c, r), lambda r, c: (c, 2 - r), lambda r, c: (2 - c, r), lambda r, c: (2 - c, 2 - r)]
def feats(S):
    cells = np.stack([((S >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(9)], 1)
    idx = []
    for mp in maps:
        p = [0] * 9
        for r in range(3):
            for c in range(3): r2, c2 = mp(r, c); p[r * 3 + c] = r2 * 3 + c2
        t = np.zeros_like(cells); t[:, p] = cells
        idx.append(1 + t[:, 0] * 100 + t[:, 1] * 10 + t[:, 2])
        idx.append(1001 + t[:, 3] * 100 + t[:, 4] * 10 + t[:, 5])
        idx.append(2001 + t[:, 0] * 1000 + t[:, 1] * 100 + t[:, 3] * 10 + t[:, 4])
    return np.stack(idx, 1).astype(np.int32)
F = feats(S); P = 12001
def solve(Ft, y, lam, x0=None, iters=400, w=None):
    A = lambda x: x[0] + x[Ft].sum(1)
    def AT(r):
        g = np.zeros(P)
        for j in range(Ft.shape[1]): g += np.bincount(Ft[:, j], weights=r, minlength=P)
        g[0] += r.sum(); return g
    wt = np.ones(len(y)) if w is None else w
    H = lambda x: AT(wt * A(x)) + lam * x
    x = np.zeros(P) if x0 is None else x0.copy(); b = AT(wt * y); rr = b - H(x); pp = rr.copy(); rs = rr @ rr
    for it in range(iters):
        if rs < 1e-14 * (b @ b): break
        Hp = H(pp); a = rs / (pp @ Hp); x += a * pp; rr -= a * Hp; rn = rr @ rr
        pp = rr + rn / rs * pp; rs = rn
    return x
rng = np.random.default_rng(seed); prob = m / m.sum(); te = rng.choice(len(S), size=200000, p=prob)
if kind.startswith('td'):
    L = float(kind[2:])
    if not os.path.exists(f"{D}/games.npz"):
        GI, ST, TR, W, C, CI = [], [], [], [], [], []
        with open(f"{D}/games.tsv") as fh:
            for ln in fh:
                p = ln.split('\t'); GI.append(int(p[0])); ST.append(int(p[1])); TR.append(pos[int(p[2], 16)] if int(p[1]) >= 0 else -1)
                W.append(float(p[3])); C.append(float(p[4])); CI.append(float(p[5]))
        np.savez(f"{D}/games.npz", gi=np.array(GI), st=np.array(ST), tr=np.array(TR), w=np.array(W), c=np.array(C), ci=np.array(CI))
    z = np.load(f"{D}/games.npz"); gi, step, trall, win, gc, gci = z['gi'], z['st'], z['tr'], z['w'], z['c'], z['ci']
    keep = gi < N; gi, step, trall, win, gc, gci = gi[keep], step[keep], trall[keep], win[keep], gc[keep], gci[keep]
    first = np.r_[True, gi[1:] != gi[:-1]]; cost = gc[first].sum(); cin = gci[first].sum(); ngames_in = len(np.unique(gi[step >= 0]))
    r = step >= 0; gi, step, win = gi[r], step[r], win[r]; tr = trall[r]
    last = np.r_[gi[1:] != gi[:-1], True]      # last state of the game in the two builds: its successor target is the outcome
    ends = np.nonzero(last)[0]; dist = ends[np.searchsorted(ends, np.arange(len(tr)))] - np.arange(len(tr))
    nl = len(tr); lam = 1e-3 * nl / 1e4
    ut, inv = np.unique(tr, return_inverse=True); cnt = np.bincount(inv).astype(float); Fu = F[ut]
    agg = lambda y: np.bincount(inv, weights=y) / cnt          # same least squares as one row per label
    x = solve(Fu, agg(win), lam, w=cnt)        # Monte Carlo fit (lambda = 1) is the start of the iteration

    if L < 1:
        for rnd in range(60):
            v = np.clip(x[0] + x[Fu].sum(1), 0, 1)[inv]; y = win.copy()
            for dd in range(1, dist.max() + 1):
                sel = np.nonzero(dist == dd)[0]; y[sel] = (1 - L) * v[sel + 1] + L * y[sel + 1]
            x2 = solve(Fu, agg(y), lam, x, 100, w=cnt); dx = np.abs(x2 - x).max(); x = x2
            if dx < 1e-5: break
    info = f"games {N} ({ngames_in} reach the builds, {win[np.r_[True, gi[1:] != gi[:-1]]].mean():.3f} of those win), labels {nl}, distinct {len(np.unique(tr))}, cost {cost:.4g} leaves (from the first state in the builds {cin:.4g})"
    y_mean = win.mean()
else:
    # N draws by visit mass, gathered per distinct state: c draws of state i, labels summed (same least squares as N rows)
    c = rng.multinomial(N, prob); tr = np.nonzero(c)[0]; c = c[tr].astype(float); lam = 1e-3 * N / 1e4
    if kind == 'roll1': y = rng.binomial(c.astype(np.int64), vp[tr]) / c; cost = (c * rc8[tr]).sum()
    elif kind == 'd2roll1': y = rng.binomial(c.astype(np.int64), vp2[tr]) / c; cost = (c * rc2[tr]).sum()
    elif kind.startswith('search'): k = int(kind[6:]); y = h[k][tr]; cost = (c * nk[k][tr]).sum()
    elif kind == 'vstar': y = vs[tr]; cost = float('nan')
    x = solve(F[tr], y, lam, w=c)
    info = f"labels {N}, distinct {len(tr)}, cost {cost:.4g} leaves"
pred = x[0] + x[F[te]].sum(1)
if kind.startswith('search'):
    k = int(kind[6:]); print(f"{kind} N={N}: {info}; rmse against the label {np.sqrt(np.mean((pred - h[k][te])**2)):.3f}; "
                              f"rank correlation with V* {np.corrcoef(np.argsort(np.argsort(pred)), np.argsort(np.argsort(vs[te])))[0,1]:.3f}")
else:
    pred = np.clip(pred, 0, 1)
    print(f"{kind} N={N}: {info}; rmse against V* {np.sqrt(np.mean((pred - vs[te])**2)):.4f}, against V^pi {np.sqrt(np.mean((pred - vp[te])**2)):.4f}")
x.astype('<f8').tofile(out)
