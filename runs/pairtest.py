#!/usr/bin/env python3
"""runs/pairtest.py (scheduling agent, 2026-11-25): the reads of runs/pairtest.sh.

  pairtest.py look CONTROL TREAT N K k     the paired read of the first n games at look k of K (N games in all); exit 10
                                          when the luck-adjusted gain crosses the O'Brien-Fleming bound (a clear gain)
  pairtest.py bound K k [N n]             print the bound of look k

The control arm is the live conf's cached base (runs/sched/bases.py), so only the treatment is played. The band weights of the
luck adjustment are fitted once on the control's first N games (ridge 0.01, bands of 2048, as runs/luckpair.py), and the same
fixed weights adjust both arms, so every adjusted outcome is unbiased and the mean paired difference is unbiased at every look.

Group-sequential stop, gains only: at look k (information fraction t = n / N) the test stops when z = d / se is at least
c_K / sqrt(t), the one-sided O'Brien-Fleming bound with overall alpha 0.025 (c_K from Jennison and Turnbull, equal looks).
A flat or negative read never stops: it runs to N, so no small gain is cut short and every read keeps its full precision.
"""
import sys, math
import numpy as np
C_OBF = {1: 1.960, 2: 1.977, 3: 2.004, 4: 2.024, 5: 2.040, 6: 2.053, 8: 2.072, 10: 2.087}
def c_obf(K): return C_OBF[K] if K in C_OBF else C_OBF[max(k for k in C_OBF if k <= K)]
def bound(K, n, N): return c_obf(K) / math.sqrt(n / N)
def rd(f, n=None):
    D = np.loadtxt(f, ndmin=2, max_rows=n); NB = 33
    L = D[:, 4:4 + NB]; X = np.stack([L[:, i:i + 2].sum(1) for i in range(0, NB, 2)], 1)
    return D[:, 0], X
def look(control, treat, N, K, k):
    ZB, XB = rd(control, N)
    if len(ZB) < N: sys.exit(f'pairtest: the control has {len(ZB)} games, fewer than {N}')
    keep = XB.std(0) > 0; sd = XB[:, keep].std(0); A = XB[:, keep] / sd; A = A - A.mean(0)
    b = np.linalg.solve(A.T @ A + 1e-2 * len(ZB) * np.eye(A.shape[1]), A.T @ (ZB - ZB.mean()))
    YB = ZB - (XB[:, keep] / sd) @ b
    Z, X = rd(treat); n = len(Z)
    if n > N: Z, X, n = Z[:N], X[:N], N
    Y = Z - (X[:, keep] / sd) @ b
    d = Y - YB[:n]; dp = Z - ZB[:n]
    se = d.std(ddof=1) / math.sqrt(n); sep = dp.std(ddof=1) / math.sqrt(n)
    z = d.mean() / se if se > 0 else 0.0; bd = bound(K, n, N); diff = int((dp != 0).sum())
    stop = z >= bd and n < N
    print(f"look {k} of {K}: {n} of {N} games | adjusted {100 * d.mean():+.2f} +- {100 * se:.2f} points (treatment {100 * Y.mean():.2f}%, control {100 * YB[:n].mean():.2f}%)"
          f" | plain {100 * dp.mean():+.2f} +- {100 * sep:.2f} | {diff} games with another outcome | z {z:+.2f}, gain bound {bd:.2f}"
          + (' | CLEAR GAIN: stop' if stop else ''), flush=True)
    return 10 if stop else 0
if __name__ == '__main__':
    a = sys.argv[1:]
    if not a: sys.exit(__doc__)
    if a[0] == 'look': sys.exit(look(a[1], a[2], int(a[3]), int(a[4]), int(a[5])))
    if a[0] == 'bound':
        K, k = int(a[1]), int(a[2]); N, n = (int(a[3]), int(a[4])) if len(a) > 4 else (K, k)
        print(f"{bound(K, n, N):.3f}")
    else: sys.exit(__doc__)
