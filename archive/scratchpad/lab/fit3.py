# TD(0) n-tuple fit on the builds of the 64 and 32 from the games of one or two players (3x3 to 512).
# usage: fit3.py OUT.bin NGAMES GAMES1.tsv [GAMES2.tsv]   (two files: NGAMES/2 games from each)
# Rows of a games file: game, step, state (hex), outcome, cost, cost. Fit: Monte Carlo start, then fitted TD(0) rounds,
# targets V(next state in the builds) and the outcome after the last one, least squares per distinct state.
import sys, os, numpy as np
out, N, files = sys.argv[1], int(float(sys.argv[2])), sys.argv[3:]
L = os.path.dirname(os.path.abspath(__file__))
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
P = 12001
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
def load(f):
    c = f[:-4] + '_g3.npz'
    if not os.path.exists(c):
        n = sum(1 for _ in open(f)); GI = np.empty(n, np.int64); ST = np.empty(n, np.int64); S = np.empty(n, np.uint64); W = np.empty(n)
        with open(f) as fh:
            for k, ln in enumerate(fh):
                p = ln.split('\t'); GI[k] = int(p[0]); ST[k] = int(p[1]); S[k] = int(p[2], 16); W[k] = float(p[3])
        np.savez(c, gi=GI, st=ST, s=S, w=W)
    z = np.load(c); return z['gi'], z['st'], z['s'], z['w']
parts = []; per = N // len(files); off = int(os.environ.get('DRAW', '0')) * per   # DRAW = d: games d*per .. (d+1)*per - 1 of each file
for k, f in enumerate(files):
    gi, st, s, w = load(f); inr = (gi >= off) & (gi < off + per); keep = inr & (st >= 0)
    parts.append((gi[keep] + k * 10**9, s[keep], w[keep], len(np.unique(gi[inr])), w[inr & (np.r_[True, gi[1:] != gi[:-1]])].mean()))
gi = np.concatenate([p[0] for p in parts]); S = np.concatenate([p[1] for p in parts]); win = np.concatenate([p[2] for p in parts])
last = np.r_[gi[1:] != gi[:-1], True]
ends = np.nonzero(last)[0]; dist = ends[np.searchsorted(ends, np.arange(len(S)))] - np.arange(len(S))
nl = len(S); lam = 1e-3 * nl / 1e4
us, inv = np.unique(S, return_inverse=True); cnt = np.bincount(inv).astype(float); Fu = feats(us)
agg = lambda y: np.bincount(inv, weights=y) / cnt
x = solve(Fu, agg(win), lam, w=cnt)
for rnd in range(60):
    v = np.clip(x[0] + x[Fu].sum(1), 0, 1)[inv]; y = win.copy()
    for dd in range(1, dist.max() + 1):
        sel = np.nonzero(dist == dd)[0]; y[sel] = v[sel + 1]
    x2 = solve(Fu, agg(y), lam, x, 100, w=cnt); dx = np.abs(x2 - x).max(); x = x2
    if dx < 1e-5: break
# error against V* on the depth-8 heuristic player's visits (mass weighted)
z = np.load(f"{L}/fit_states.npz"); Sv, R = z['S'], z['R']; vs, m = R[:, 1], R[:, 3]
rng = np.random.default_rng(3); te = rng.choice(len(Sv), size=200000, p=m / m.sum())
pred = np.clip(x[0] + x[feats(Sv[te])].sum(1), 0, 1)
cover = np.isin(Sv, us); cm = m[cover].sum() / m.sum()
e = pred - vs[te]; lo = vs[te] < 0.3
bias = f"bias {e.mean():+.3f}, on bad boards (V* < 0.3) {e[lo].mean():+.3f}, on the others {e[~lo].mean():+.3f}"
print(f"td0 {N} games from {[os.path.basename(f) for f in files]}: labels {nl}, distinct {len(us)}, games in the builds {[p[3] for p in parts]}, "
      f"win rate {[round(p[4], 3) for p in parts]}, TD rounds {rnd + 1}; rmse against V* on the depth-8 visits {np.sqrt(np.mean((pred - vs[te])**2)):.4f}; "
      f"share of the depth-8 visit mass on trained states {cm:.3f}; {bias}")
x.astype('<f8').tofile(out)
