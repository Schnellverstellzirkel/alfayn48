#!/usr/bin/env python3
"""mkpool.py: pools of boards K moves before the last board to move of the lost games of the two f94 3-ply traces
(games that never hold 16384, 8192, 4096 and 2048 together), by crossing X: last tile sum in [X - 512, X + 512)
(X = 16384: [15360, 16896)). pool_X_kK.bin holds one copy of the boards in a fixed random order; meta_X.txt the list."""
import sys, numpy as np
sys.path.insert(0, '.')
from tr import *
P = '/mnt/steamlibrary/g2048math/pools/'
KS = [8, 32, 128]; XS = [16384, 24576, 28672, 30720]
sel = {X: {K: [] for K in KS} for X in XS}; meta = {X: [] for X in XS}
for f in ('trace_f94_3ply_empty.bin', 'trace_f94_3ply_16384.bin'):
    w, st, en = load(P + f); S, E, M = fields(w)
    has = np.ones(len(w), dtype=bool)
    for k in (14, 13, 12, 11):
        hk = np.zeros(len(w), dtype=bool)
        for i in range(16): hk |= ((w >> np.uint64(4 * i)) & np.uint64(15)) == np.uint64(k)
        has &= hk
    for g, (a, b) in enumerate(zip(st, en)):
        if b <= a or has[a:b].any(): continue
        s = int(S[b - 1])
        for X in XS:
            lo = 15360 if X == 16384 else X - 512
            if lo <= s < X + 512 and b - 1 - max(KS) >= a:
                for K in KS: sel[X][K].append(w[b - 1 - K])
                meta[X].append((f, g, s, int(E[b - 1]), show(w[b - 1])))
rng = np.random.default_rng(9)
for X in XS:
    n = len(meta[X]); perm = rng.permutation(n)
    for K in KS:
        a = np.array(sel[X][K], dtype=np.uint64)[perm]; a.tofile('pool_%d_k%d.bin' % (X, K))
        ts = [sum(1 << e for e in cells(b) if e) for b in a]; mx = [max(cells(b)) for b in a]
        print('X %d K %3d: %d boards, tile sums %d to %d, all hold a 16384: %s, mean empty cells %.2f' % (X, K, n, min(ts), max(ts), all(m == 14 for m in mx), np.mean([cells(b).count(0) for b in a])))
    with open('meta_%d.txt' % X, 'w') as o:
        for i in perm: o.write('%s game %d last tile sum %d empty %d | %s\n' % meta[X][i])
