#!/usr/bin/env python3
"""runs/entrypool.py TRACE X BACK OUTPREFIX: from a trace (luck --trace), the first board of each game with a tile sum
of X - BACK or more (and below X) whose tiles of 128 and above sit in the most frequent placement of these boards.
Writes OUTPREFIX.bin (the boards as they are) and OUTPREFIX_to<Y>.bin for every other crossing Y of the list
24576, 28672, 30720, 31744: the same boards with the tiles of 1024 and above relabelled to the top row of the
crossing Y (same cells, same small tiles), when the two top rows hold their tiles in the same cells. A relabelled
board is a legal board of the other stage with the same geometry, so a difference in what happens next is due to
the stage (network tables, values of the future) and not to the content of the board."""
import sys, numpy as np, collections
trace, X, BACK, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
w = np.fromfile(trace, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1)); en = z
S = np.zeros(len(w), dtype=np.int64)
for i in range(16):
    e = ((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); S += np.where(e > 0, 1 << e, 0)
perms = []
for t in range(8):
    p = [0] * 16
    for r in range(4):
        for c in range(4):
            a, b = r, c
            if t & 1: a, b = b, a
            if t & 2: b = 3 - b
            if t & 4: a = 3 - a
            p[4 * r + c] = 4 * a + b
    perms.append(p)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def canon(b):
    e = cells(b); best = None
    for p in perms:
        f = [0] * 16
        for i in range(16): f[p[i]] = e[i]
        k = tuple(-(x if x >= 7 else 0) for x in f)
        if best is None or k < best[0]: best = (k, f)
    return tuple(-x for x in best[0]), best[1]
top = {24576: (14, 12, 11, 10), 28672: (14, 13, 11, 10), 30720: (14, 13, 12, 10), 31744: (14, 13, 12, 11)}
rows = []
for a, b in zip(st, en):
    if b <= a: continue
    s = S[a:b]; j = int(np.searchsorted(s, X - BACK))
    if j >= b - a or s[j] >= X: continue
    rows.append(canon(w[a + j]))
cnt = collections.Counter(k for k, _ in rows); std = cnt.most_common(1)[0][0]
keep = [f for k, f in rows if k == std]
print('%d boards at tile sum %d, %d in the placement %s' % (len(rows), X - BACK, len(keep), ' / '.join(' '.join(str(x) if x else '.' for x in std[4 * r:4 * r + 4]) for r in range(2))))
def pack(f): return sum(int(x) << (4 * i) for i, x in enumerate(f))
np.array([pack(f) for f in keep], dtype=np.uint64).tofile(out + '.bin')
for Y, ty in top.items():
    if Y == X: continue
    tx = top[X]; m = dict(zip(tx, ty))
    np.array([pack([m.get(x, x) if x >= 10 else x for x in f]) for f in keep], dtype=np.uint64).tofile('%s_to%d.bin' % (out, Y))
