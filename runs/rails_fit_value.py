#!/usr/bin/env python3
"""fit.py FEATFILE: what the master's value says each technique term is worth. Differences between the moves of one board:
value difference against feature differences, least squares, per stage (largest tile)."""
import sys, numpy as np
D = np.loadtxt(sys.argv[1]); names = ['reward', 'soft mass', 'hard mass', 'disorder', 'twins', 'empty cells', 'turn gap', 'open top cells', 'deficit', 'register break', 'blocked mass', 'loose 2nd row', 'inverted turn', 'tiles in 2nd row', 'twin under top']
cols = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
use = [int(x) for x in sys.argv[2].split(',')] if len(sys.argv) > 2 else list(range(len(cols)))
key = D[:, 0] * 1e6 + D[:, 1]; _, inv, cnt = np.unique(key, return_inverse=True, return_counts=True)
ok = cnt[inv] >= 2; D, inv = D[ok], inv[ok]
def demean(x): s = np.bincount(inv, x); n = np.bincount(inv); return x - (s / np.maximum(n, 1))[inv]
cur = D[:, 9] - 0.5 * D[:, 10] + 0.5 * D[:, 11] + 8 * D[:, 12] - 1.0 * D[:, 13]      # the book's present score (two-tile look-ahead not included)
for lo, hi in [(9, 9), (10, 10), (11, 11), (12, 12), (9, 13)]:
    m = (D[:, 2] >= lo) & (D[:, 2] <= hi)
    if m.sum() < 2000: continue
    y = demean(D[:, 6])[m]; X = np.stack([demean(D[:, cols[i]])[m] for i in use], 1)
    w, *_ = np.linalg.lstsq(X, y, rcond=None); r2 = 1 - ((y - X @ w) ** 2).sum() / (y ** 2).sum()
    # agreement of the best move
    g = inv[m]; fit = X @ w; cs = demean(cur)[m]
    def agree(sc):
        o = np.lexsort((sc, g)); last = np.r_[g[o][1:] != g[o][:-1], True]; best_sc = o[last]
        o2 = np.lexsort((y, g)); best_y = o2[np.r_[g[o2][1:] != g[o2][:-1], True]]
        return (best_sc == best_y).mean()
    print(f"largest tile 2^{lo}..2^{hi}: {m.sum()} moves, R2 {r2:.3f}, best move agrees with the master: fitted {100 * agree(fit):.1f}%, present book (static) {100 * agree(cs):.1f}%")
    print("   " + " | ".join(f"{names[i]} {w[k]:+.2f}" for k, i in enumerate(use)))
