#!/usr/bin/env python3
"""Restart pool with the large tiles moved to other layouts (training of free large tiles, journal 2026-11-12 23:40).
Usage: scramblepool.py TRACE OLDPOOL OUT [SEED]
TRACE: boards of real games (u64, a zero word between games). OLDPOOL: an existing pool file of 49152 entries
(16384 boards then 32768 afterstates). OUT gets 16384 boards (12288 scrambled, 4096 of the old base) and the old
afterstates. A scrambled board keeps the tiles of a real board: its large tiles (2048 and above, at least the three
largest) go to the cells of a layout, in rank order or in random order, and the other tiles fill the remaining
cells in their old reading order."""
import sys, numpy as np
trace, old, out = sys.argv[1:4]; rng = np.random.default_rng(int(sys.argv[4]) if len(sys.argv) > 4 else 20261112)
b = np.fromfile(trace, dtype=np.uint64); b = b[b != 0]
ex = np.stack([(b >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], axis=1).astype(np.int64)
tsum = np.where(ex > 0, 1 << ex, 0).sum(axis=1)
keep = np.nonzero((tsum >= 16384) & (ex.max(axis=1) == 14))[0]
# uniform over the tile sum: one board per bin of 4 in tile sum, then a sample
bins = (tsum[keep] - 16384) // 4; order = rng.permutation(len(keep)); first = {}
for i in order:
    first.setdefault(int(bins[i]), int(keep[i]))
cand = np.array(sorted(first.values())); print(len(b), "boards,", len(keep), "from the first 16384 on,", len(cand), "bins of tile sum")
LAY = {  # cells in the order the ranks take them (largest first) when the order is kept
    'pairs':  [0, 4, 3, 7, 8, 11],          # two vertical pairs in the two top corners (2442 turned), then below them
    'pairsx': [0, 3, 4, 7, 8, 11],          # the same cells, the ranks alternate between the corners
    'T':      [0, 4, 3, 7, 2, 6],           # X.XX / X.XX
    'column': [0, 4, 8, 12, 1, 5],          # a column, then beside it
    'block':  [0, 1, 5, 4, 8, 9],           # 2 by 2 corner block, snake order
    'row':    [0, 1, 2, 3, 7, 6],           # the row our player uses, then the snake
}
names = list(LAY); probs = np.array([0.2, 0.1, 0.15, 0.15, 0.1, 0.05]); prand = 1 - probs.sum()
def scramble(e):
    idx = np.argsort(-e, kind='stable'); k = int((e >= 11).sum()); k = min(max(k, 3), 6)
    big = [int(e[i]) for i in idx[:k]]; small = [int(e[i]) for i in range(16) if i not in set(idx[:k].tolist())]
    u = rng.random()
    if u < prand: cells = rng.choice(16, size=k, replace=False).tolist(); kind = 'random'
    else:
        kind = names[rng.choice(len(names), p=probs / probs.sum())]; cells = LAY[kind][:k]
        if rng.random() < 0.4: cells = rng.permutation(cells).tolist()
    o = [0] * 16
    for c, v in zip(cells, big): o[c] = v
    free = [c for c in range(16) if c not in cells]
    if rng.random() < 0.5: rng.shuffle(small)          # half of the boards also lose the order of their small tiles
    for c, v in zip(free, small): o[c] = v
    return sum(int(v) << (4 * c) for c, v in enumerate(o)), kind
pick = rng.choice(cand, size=12288, replace=len(cand) < 12288); outb = []; cnt = {}
for i in pick:
    x, kind = scramble(ex[i]); outb.append(x); cnt[kind] = cnt.get(kind, 0) + 1
oldp = np.fromfile(old, dtype=np.uint64); assert len(oldp) == 49152
base = rng.choice(oldp[:16384], size=4096, replace=False)
res = np.concatenate([np.array(outb, dtype=np.uint64), base, oldp[16384:]]); assert len(res) == 49152
res.tofile(out); print("wrote", out, "| layouts", cnt)
for x in outb[:3]:
    print('\n'.join(' '.join('%2d' % ((x >> (4 * (4 * r + c))) & 15) for c in range(4)) for r in range(4)), '\n')
