# data agent 2026-11-27 16:30 (coordinator): stage loss budget of the live player (stack5, key 5ba50e4da816) against the old live conf
# (a81d905e0877), the five cached controls each, 20,000 games from empty on the same seeds. An out line is "won flag moves score, 33 luck
# bands of 1024, 33 relative luck bands, final tile sum": the last column is the tile sum of the last board, so it is the death sum of a
# lost game. Share of games lost per stage of the death sum, binomial se; paired difference new - old per stage, plain and luck-adjusted
# (luckfit.py's cross-fitted ridge on the luck bands of 2048, applied to each stage's loss indicator, each arm by itself).
import numpy as np, sys
T = '/mnt/steamlibrary/g2048math/traces/base'
def load(key):
    D = np.concatenate([np.loadtxt(f'{T}/c_{key}_empty_4000_{i}.out', ndmin=2) for i in range(1, 6)]); NB = (D.shape[1] - 4) // 2
    L = D[:, 4:4 + NB]; X = np.stack([L[:, j:j + 2].sum(1) for j in range(0, NB, 2)], 1); return D[:, 0], D[:, -1], X, D
def adj(Z, X, K=8, lam=1e-2):   # runs/luckfit.py --pair
    n = len(Z); X = X[:, X.std(0) > 0]; idx = np.arange(n) % K; Y = np.empty(n)
    for k in range(K):
        tr, te = idx != k, idx == k; sd = X[tr].std(0); sd = np.where(sd > 0, sd, 1.0)
        A = (X[tr] - X[tr].mean(0)) / sd; b = np.linalg.solve(A.T @ A + lam * tr.sum() * np.eye(X.shape[1]), A.T @ (Z[tr] - Z[tr].mean())); Y[te] = Z[te] - (X[te] / sd) @ b
    return Y
(zo, so, xo, Do), (zn, sn, xn, Dn) = load('a81d905e0877'), load('5ba50e4da816'); n = len(zo); assert len(zn) == n
se = lambda v: 100 * v.std(ddof=1) / np.sqrt(len(v))
print(f'{n} games each. Win: old {100 * zo.mean():.2f} +- {se(zo):.2f}, stack5 {100 * zn.mean():.2f} +- {se(zn):.2f}; paired stack5 - old plain {100 * (zn - zo).mean():+.2f} +- {se(zn - zo):.2f}, luck-adjusted {100 * (adj(zn, xn) - adj(zo, xo)).mean():+.2f} +- {se(adj(zn, xn) - adj(zo, xo)):.2f}')
print(f'same game in both arms (outcome, moves, score, final sum): {int((np.all(Do[:, :4] == Dn[:, :4], 1) & (so == sn)).sum())} of {n}; other outcome: {int((zn > zo).sum())} gained, {int((zn < zo).sum())} lost')
try:   # the final-sum column against the traces of the old conf (spawn map file: game, won, tile sum of the last traced board)
    R = np.loadtxt('/mnt/steamlibrary/g2048math/chain/smap/ours.txt', usecols=(0, 1, 2))[:n]
    print(f'check on the old conf: final-sum column = tile sum of the last traced board on {int((R[:, 2] == so).sum())} of {n} games ({int(((R[:, 2] == so) & (zo == 0)).sum())} of {int((zo == 0).sum())} lost games)')
except Exception as e: print('trace check skipped:', e)
ST = [('before 16384', 0, 16384), ('16384-30719', 16384, 30720), ('30720-31743', 30720, 31744), ('31744-32255', 31744, 32256), ('32256 and after', 32256, 10 ** 9),
      ('| 16384-31743', 16384, 31744), ('| 31744 and after', 31744, 10 ** 9), ('| all losses', 0, 10 ** 9)]
LEAN = {'before 16384': '1.53 / 1.14', '| 16384-31743': '5.72 / 2.84', '| 31744 and after': '16.51 / 17.39', '| all losses': '23.77 / 21.36'}
print('stage of the death sum: old | stack5 | paired stack5 - old, plain | luck-adjusted | Lean 9.89 (ours r4 / d8)')
for nm, lo, hi in ST:
    yo = ((zo == 0) & (so >= lo) & (so < hi)).astype(float); yn = ((zn == 0) & (sn >= lo) & (sn < hi)).astype(float); d = yn - yo; da = adj(yn, xn) - adj(yo, xo)
    print(f'  {nm:18s}: {100 * yo.mean():5.2f} +- {se(yo):.2f} | {100 * yn.mean():5.2f} +- {se(yn):.2f} | {100 * d.mean():+.2f} +- {se(d):.2f} | {100 * da.mean():+.2f} +- {se(da):.2f} | {LEAN.get(nm, "")}')
# where the changed outcomes sit: games won by one arm only, by the death stage of the losing arm
print('games with another outcome, by the death stage of the arm that lost:')
for nm, lo, hi in ST[:5]:
    g = int(((zn == 1) & (zo == 0) & (so >= lo) & (so < hi)).sum()); l = int(((zn == 0) & (zo == 1) & (sn >= lo) & (sn < hi)).sum()); print(f'  {nm:18s}: stack5 saved {g}, stack5 lost {l}, net {g - l:+d} games ({100 * (g - l) / n:+.3f} points)')
print('finer, inside 16384-30719 (Lean 9.89 ours r4: 16384-28671 2.63, 28672-30719 1.03):')
for nm, lo, hi in (('16384-24575', 16384, 24576), ('24576-28671', 24576, 28672), ('28672-30719', 28672, 30720), ('16384-28671', 16384, 28672)):
    yo = ((zo == 0) & (so >= lo) & (so < hi)).astype(float); yn = ((zn == 0) & (sn >= lo) & (sn < hi)).astype(float); d = yn - yo; da = adj(yn, xn) - adj(yo, xo)
    print(f'  {nm:18s}: {100 * yo.mean():5.2f} +- {se(yo):.2f} | {100 * yn.mean():5.2f} +- {se(yn):.2f} | {100 * d.mean():+.2f} +- {se(d):.2f} | {100 * da.mean():+.2f} +- {se(da):.2f}')
