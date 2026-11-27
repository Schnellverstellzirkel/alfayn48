# casc_sum (Lean 2026-11-27): summary of casc.txt, ours against d8 at the 2048 cascade, and the split by the 4-spawn share in 30592..30719
import numpy as np, collections, math
L = '/mnt/steamlibrary/g2048math/lean_sq'
R = collections.defaultdict(list)
for l in open(f'{L}/casc.txt'):
    p = l.split(); R[p[0]].append(list(map(int, p[1:])))
GRID = list(range(30592, 30848, 32))
def ols(y, x):
    X = np.stack([np.ones(len(x)), x], 1); b, *_ = np.linalg.lstsq(X, y, rcond=None); r = y - X @ b; XtXi = np.linalg.inv(X.T @ X)
    V = XtXi @ (X.T * r ** 2) @ X @ XtXi; return b[1], math.sqrt(V[1, 1])
for src in ('ours', 'd8'):
    a = np.array(R[src]); g, won, lost, n4, nsp, ntile, ndist, run, m2048, e64, e128, full = a[:, :12].T; eg = a[:, 12:]
    r30720 = ntile >= 0; sh = np.where(nsp > 0, n4 / np.maximum(nsp, 1), np.nan)
    print(f"== {src}: {len(a)} games at 30592 with a 16384; win {won.mean():.4f}; reach 30720 {r30720.sum()}; die in 30720..31743: {lost[r30720].sum()} ({100 * lost[r30720].mean():.2f}%)")
    ok = m2048 >= 0
    print(f"   first board at 30720: tiles under the 2048 {ntile[r30720].mean():.2f}, distinct exponents {ndist[r30720].mean():.2f}, run 1024, 512, ... {run[r30720].mean():.2f} tiles")
    print(f"   moves to the 2048 merge: median {np.median(m2048[ok]):.0f}, mean {m2048[ok].mean():.1f}, p90 {np.percentile(m2048[ok], 90):.0f} ({ok.sum()} games); empty cells before the 64 merge {e64[e64 >= 0].mean():.2f}, before the 128 merge {e128[e128 >= 0].mean():.2f}")
    print(f"   full boards (0 empty) visited in 30592..30847 per game {full.mean():.2f}; empty cells at " + ", ".join(f"{q}: {eg[:, i][eg[:, i] >= 0].mean():.2f}" for i, q in enumerate(GRID)))
    print(f"   4-spawn share in 30592..30719: mean {np.nanmean(sh):.4f}; split:")
    for lo, hi in ((0, .06), (.06, .10), (.10, .14), (.14, 1.01)):
        m = (sh >= lo) & (sh < hi) & r30720
        if m.sum() == 0: continue
        print(f"      share {lo:.2f}-{hi:.2f}: {m.sum():6d} games, die in the window {100 * lost[m].mean():5.2f}%, moves to the 2048 {m2048[m & ok].mean():5.1f}, empty before the 128 merge {e128[m & (e128 >= 0)].mean():.2f}, full visits {full[m].mean():.1f}, empty at 30752 {eg[m, 5][eg[m, 5] >= 0].mean():.2f}")
    m = r30720 & (nsp > 0)
    for nm, y in (('die in the window (points)', 100 * lost[m].astype(float)), ('moves to the 2048', np.where(ok[m], m2048[m], np.nan)), ('full visits', full[m].astype(float))):
        k = ~np.isnan(y); b, se = ols(y[k], n4[m][k].astype(float)); print(f"   slope per extra 4 spawn in 30592..30719: {nm} {b:+.3f} +- {se:.3f}")
