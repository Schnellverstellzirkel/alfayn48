# data agent 2026-11-25 23:00: layout fit of the free12 stop value (31744). Features of the real arrival board, all invariant under the 8
# turns. Logistic regression (Newton, small ridge) on the real win label; 10-fold held-out log loss against the constant rate.
# args: f12stop.npz [OUT.txt]  OUT gets 'name coef' lines for repr_freesolve8 FREE_STOPFIT.
import numpy as np, sys
z = np.load(sys.argv[1]); B = z['board']; y = z['real'].astype(float)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def adj(p, q): return abs(p // 4 - q // 4) + abs(p % 4 - q % 4) == 1
NAMES = ['one', 'corner14', 'adj14_13', 'adj13_12', 'adj12_11', 'line4', 'empty', 'small_on_edge', 't5_adj11', 't5_is10', 'small_mono', 'free_adj_small']
def feats(b):
    c = cells(b); pos = {v: c.index(v) for v in (14, 13, 12, 11)}; p14, p13, p12, p11 = pos[14], pos[13], pos[12], pos[11]
    r = lambda p: p // 4; k = lambda p: p % 4
    corner = (r(p14) in (0, 3)) and (k(p14) in (0, 3))
    line = len({r(p) for p in pos.values()}) == 1 or len({k(p) for p in pos.values()}) == 1
    sm = [(v, i) for i, v in enumerate(c) if 0 < v < 11]; sm.sort(reverse=True)
    t5v, t5p = sm[0] if sm else (0, -1)
    edge = sum(1 for v, i in sm if r(i) in (0, 3) or k(i) in (0, 3)) / max(1, len(sm))
    # monotone chain of the small tiles behind the 2048: count of the largest small tiles that form an adjacent descending path from p11
    path = 0; cur = p11; used = {p11}
    for v, i in sm:
        if adj(cur, i) and i not in used: path += 1; cur = i; used.add(i)
        else: break
    fr = sum(1 for i, v in enumerate(c) if v == 0 and any(adj(i, j) for v2, j in sm[:3]))
    return [1.0, float(corner), float(adj(p14, p13)), float(adj(p13, p12)), float(adj(p12, p11)), float(line), float(c.count(0)), edge, float(t5p >= 0 and adj(p11, t5p)), float(t5v == 10), float(path), float(fr)]
X = np.array([feats(b) for b in B]); n, m = X.shape
def fit(X, y, lam=1.0):
    w = np.zeros(X.shape[1]); w[0] = np.log(y.mean() / (1 - y.mean()))
    for _ in range(50):
        p = 1 / (1 + np.exp(-X @ w)); g = X.T @ (p - y) + lam * np.r_[0, w[1:]]; H = (X * (p * (1 - p))[:, None]).T @ X + lam * np.diag(np.r_[0, np.ones(len(w) - 1)])
        st = np.linalg.solve(H, g); w -= st
        if np.abs(st).max() < 1e-8: break
    return w
ll = lambda p, y: -np.mean(y * np.log(p) + (1 - y) * np.log(1 - p))
rng = np.random.default_rng(1); fo = rng.integers(0, 10, n); pc = np.zeros(n); pl = np.zeros(n)
for f in range(10):
    tr = fo != f; w = fit(X[tr], y[tr]); pl[~tr] = 1 / (1 + np.exp(-X[~tr] @ w)); pc[~tr] = y[tr].mean()
print(f'{n} arrivals at 31744, real win {y.mean():.4f}')
print(f'held-out log loss: constant {ll(pc, y):.5f}, layout {ll(pl, y):.5f}, gain {ll(pc, y) - ll(pl, y):.5f} nats a board')
q = np.quantile(pl, [0.1, 0.25, 0.5, 0.75, 0.9]); print('held-out layout value quantiles 10/25/50/75/90 %:', q.round(3))
for lo, hi in [(0, 0.7), (0.7, 0.8), (0.8, 0.85), (0.85, 0.9), (0.9, 1.01)]:
    s = (pl >= lo) & (pl < hi); print(f'  predicted [{lo:.2f}, {hi:.2f}): {int(s.sum())} boards, real win {y[s].mean() if s.any() else float("nan"):.3f}')
w = fit(X, y)
for nm, c, mu in zip(NAMES, w, X.mean(0)): print(f'  {nm:16s} coef {c:+.3f}  mean {mu:.3f}')
if len(sys.argv) > 2:
    with open(sys.argv[2], 'w') as f:
        f.write('# data agent 2026-11-25: free12 stop value by layout, logistic coefficients on the real arrival board (f12stopfit.py)\n')
        for nm, c in zip(NAMES, w): f.write(f'{nm} {c:.6f}\n')
