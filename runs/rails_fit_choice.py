#!/usr/bin/env python3
"""fit2.py FEATFILE [cols]: the worth of each technique term that best predicts the master's CHOICE (softmax over the legal
moves of each board), per stage. Weights are printed relative to the chain mass (= 1)."""
import sys, numpy as np
from scipy.optimize import minimize
D = np.loadtxt(sys.argv[1]); names = {7: 'reward', 8: 'soft mass', 9: 'hard mass', 10: 'disorder', 11: 'twins', 12: 'empty cells', 13: 'turn gap', 14: 'open top cells', 15: 'deficit', 16: 'register break', 17: 'blocked mass', 18: 'loose 2nd row', 19: 'inverted turn', 20: 'tiles in 2nd row', 21: 'twin under top'}
use = [int(x) for x in sys.argv[2].split(',')] if len(sys.argv) > 2 else [9, 10, 11, 12, 13, 14, 15, 19, 21]
key = D[:, 0] * 1e6 + D[:, 1]; _, inv, cnt = np.unique(key, return_inverse=True, return_counts=True)
ok = cnt[inv] >= 2; D, inv = D[ok], inv[ok]; _, inv = np.unique(inv, return_inverse=True)
def run(lo, hi):
    m = (D[:, 2] >= lo) & (D[:, 2] <= hi)
    if m.sum() < 3000: return
    d = D[m]; _, g = np.unique(inv[m], return_inverse=True); ng = g.max() + 1
    vmax = np.full(ng, -1e30); np.maximum.at(vmax, g, d[:, 6]); best = (d[:, 6] >= vmax[g] - 1e-6).astype(float)
    best /= np.bincount(g, best)[g]
    X = d[:, use]; mu = np.bincount(g, minlength=ng)[:, None]; Xc = X - (np.stack([np.bincount(g, X[:, k], ng) for k in range(X.shape[1])], 1) / mu)[g]
    sd = Xc.std(0) + 1e-9; Z = Xc / sd
    def nll(w):
        s = Z @ w; smax = np.full(ng, -1e30); np.maximum.at(smax, g, s); e = np.exp(s - smax[g]); den = np.bincount(g, e, ng); p = e / den[g]
        return -(best * np.log(p + 1e-12)).sum() / ng + 1e-4 * (w @ w), (Z.T @ (p - best)) / ng + 2e-4 * w
    r = minimize(nll, np.zeros(len(use)), jac=True, method='L-BFGS-B'); w = r.x / sd
    def agree(sc):
        o = np.lexsort((sc, g)); pick = o[np.r_[g[o][1:] != g[o][:-1], True]]; return (d[pick, 6] >= vmax[g[pick]] - 1e-6).mean()
    cur = d[:, 9] - 0.5 * d[:, 10] + 0.5 * d[:, 11] + 8 * d[:, 12] - 1.0 * d[:, 13]
    k = use.index(9) if 9 in use else 0; wn = w / abs(w[k])
    print(f"largest tile 2^{lo}..2^{hi}: {ng} boards | picks the master's move: fitted {100 * agree(X @ w):.1f}%, present book (static) {100 * agree(cur):.1f}%, the player's actual move {100 * (d[d[:, 5] == 1, 6] >= vmax[g[d[:, 5] == 1]] - 1e-6).mean():.1f}%")
    print("   " + " | ".join(f"{names[c]} {wn[i]:+.2f}" for i, c in enumerate(use)))
for lo, hi in [(9, 9), (10, 10), (11, 11), (12, 12), (9, 13)]: run(lo, hi)
