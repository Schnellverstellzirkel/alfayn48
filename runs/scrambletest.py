#!/usr/bin/env python3
"""Test pools for free large tiles: the same real boards (first board of a game, at tile sum >= S, that holds the tiles
16384, 8192, 4096, 2048 and nothing else above 1024) with the four large tiles moved to each layout.
Usage: scrambletest.py TRACE S N OUTPREFIX   -> OUTPREFIX_<layout>.bin (u64 boards)"""
import sys, numpy as np
trace, S, N, pre = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]; rng = np.random.default_rng(7)
b = np.fromfile(trace, dtype=np.uint64); cut = np.nonzero(b == 0)[0]; starts = np.concatenate([[0], cut[:-1] + 1])
LAY = {'row': None, 'pairs': [0, 4, 3, 7], 'pairsx': [0, 3, 4, 7], 'column': [0, 4, 8, 12], 'block': [0, 1, 5, 4], 'cross': [0, 3, 12, 15], 'random': 'r'}
out = {k: [] for k in LAY}
for s, e in zip(starts, cut):
    g = b[s:e]
    if len(g) == 0: continue
    ex = np.stack([(g >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], axis=1).astype(np.int64)
    ts = np.where(ex > 0, 1 << ex, 0).sum(axis=1)
    ok = (ts >= S) & ((ex == 14).sum(axis=1) == 1) & ((ex == 13).sum(axis=1) == 1) & ((ex == 12).sum(axis=1) == 1) & ((ex == 11).sum(axis=1) == 1) & ((ex == 15).sum(axis=1) == 0)
    if not ok.any(): continue
    i = np.argmax(ok); e0 = ex[i]    # the first board of the last stage: the four large tiles are on the board
    idx = np.argsort(-e0, kind='stable')[:4]; big = [int(e0[j]) for j in idx]; small = [int(e0[j]) for j in range(16) if j not in set(idx.tolist())]
    for k, cells in LAY.items():
        if cells is None: out[k].append(int(g[i])); continue
        if cells == 'r': cells = rng.choice(16, size=4, replace=False).tolist()
        o = [0] * 16
        for c, v in zip(cells, big): o[c] = v
        for c, v in zip([c for c in range(16) if c not in cells], small): o[c] = v
        out[k].append(sum(v << (4 * c) for c, v in enumerate(o)))
    if len(out['row']) >= N: break
for k, v in out.items(): np.array(v, dtype=np.uint64).tofile(f"{pre}_{k}.bin")
print(len(out['row']), "boards per layout, prefix", pre)
x = out['pairs'][0]; print('\n'.join(' '.join('%2d' % ((x >> (4 * (4 * r + c))) & 15) for c in range(4)) for r in range(4)))
