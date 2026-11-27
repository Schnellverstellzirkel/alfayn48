# AUC of the best 1-ply value against the win, with the tile sum held fixed (z-score of the value inside each exact tile sum)
import sys, numpy as np
a = np.loadtxt(sys.argv[1], dtype=np.float64)
s = a[:, 0].astype(np.int64); v = a[:, 1]; g = a[:, 2]; w = a[:, 3].astype(np.int64)
print('lines', len(s), 'win fraction %.4f' % w.mean())
def zs(x):
    n = np.bincount(s); m = np.bincount(s, x) / np.maximum(n, 1); q = np.bincount(s, x * x) / np.maximum(n, 1) - m * m
    sd = np.sqrt(np.maximum(q, 0)); return (x - m[s]) / np.where(sd[s] > 0, sd[s], 1), sd
def auc(x, y):
    o = np.argsort(x, kind='stable'); r = np.empty(len(x)); r[o] = np.arange(1, len(x) + 1)
    n1 = y.sum(); n0 = len(y) - n1
    return (r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0) if n1 and n0 else float('nan')
z, sd = zs(v); zg, _ = zs(g)
print('band    boards   win    AUC raw value   AUC value at fixed tile sum   AUC gap at fixed sum   sd(v) in band   mean sd(v) at fixed sum')
for b in range(s.min() // 1024 * 1024, s.max() + 1, 1024):
    k = (s >= b) & (s < b + 1024)
    if k.sum() < 1000: continue
    us = np.unique(s[k])
    print(f"{b:6d} {k.sum():8d}  {w[k].mean():.3f}   {auc(v[k], w[k]):.4f}          {auc(z[k], w[k]):.4f}                 {auc(zg[k], w[k]):.4f}        {v[k].std():9.0f}  {sd[us].mean():9.0f}")
