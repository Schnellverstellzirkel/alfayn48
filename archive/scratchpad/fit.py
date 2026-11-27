# n-tuple fit on 3x3 states: bias + sum over 8 symmetries of edge line (row 0), middle line (row 1), top-left 2x2 square.
# usage: fit.py STATES.tsv KIND(vstar|roll1|roll8) N SEED OUT.bin
import sys, numpy as np
f, kind, N, seed, out = sys.argv[1], sys.argv[2], int(float(sys.argv[3])), int(sys.argv[4]), sys.argv[5]
d = np.loadtxt(f, dtype=str, delimiter='\t')
S = np.array([int(x, 16) for x in d[:, 0]], dtype=np.uint64); vs = d[:, 2].astype(float); vp = d[:, 3].astype(float); m = d[:, 4].astype(float)
cells = np.stack([((S >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(9)], 1)
maps = [lambda r, c: (r, c), lambda r, c: (r, 2 - c), lambda r, c: (2 - r, c), lambda r, c: (2 - r, 2 - c),
        lambda r, c: (c, r), lambda r, c: (c, 2 - r), lambda r, c: (2 - c, r), lambda r, c: (2 - c, 2 - r)]
def feats(cells):
    idx = []
    for mp in maps:
        p = [0] * 9
        for r in range(3):
            for c in range(3): r2, c2 = mp(r, c); p[r * 3 + c] = r2 * 3 + c2
        t = np.zeros_like(cells); t[:, p] = cells      # transformed board: t[p[i]] = s[i]
        idx.append(1 + t[:, 0] * 100 + t[:, 1] * 10 + t[:, 2])
        idx.append(1001 + t[:, 3] * 100 + t[:, 4] * 10 + t[:, 5])
        idx.append(2001 + t[:, 0] * 1000 + t[:, 1] * 100 + t[:, 3] * 10 + t[:, 4])
    return np.stack(idx, 1)
F = feats(cells); P = 12001
rng = np.random.default_rng(seed); prob = m / m.sum()
tr = rng.choice(len(S), size=N, p=prob); te = rng.choice(len(S), size=200000, p=prob)
if kind == 'vstar': y = vs[tr]
else: r = int(kind[4:]); y = rng.binomial(r, vp[tr]) / r
Ft = F[tr]; lam = 1e-3 * N / 1e4
def A(x): return x[0] + x[Ft].sum(1)
def AT(r): g = np.bincount(Ft.ravel(), weights=np.repeat(r, Ft.shape[1]), minlength=P); g[0] += r.sum(); return g
def H(x): return AT(A(x)) + lam * x
x = np.zeros(P); b = AT(y); rr = b - H(x); pp = rr.copy(); rs = rr @ rr
for it in range(400):
    Hp = H(pp); a = rs / (pp @ Hp); x += a * pp; rr -= a * Hp; rn = rr @ rr
    if rn < 1e-12 * (b @ b): break
    pp = rr + rn / rs * pp; rs = rn
pred = np.clip(x[0] + x[F[te]].sum(1), 0, 1)
print(f"{kind} N={N}: rmse against V* on visits {np.sqrt(np.mean((pred - vs[te])**2)):.4f}, against V^pi {np.sqrt(np.mean((pred - vp[te])**2)):.4f}; "
      f"distinct training states {len(np.unique(tr))}; V* mean {vs[te].mean():.3f}, V^pi mean {vp[te].mean():.3f}; cg iterations {it + 1}")
x.astype('<f8').tofile(out)
