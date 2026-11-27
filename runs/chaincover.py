#!/usr/bin/env python3
"""runs/chaincover.py TRACE LO HI: for the boards with a tile sum in [LO, HI), how many cells hold a tile of 2^G and
above (G = 6, 7, 8), over all boards and over the boards of the last 50 moves before a death in that range.
A frame of level G with F free cells has G^F contents. Also the most common classes (tiles of 2^G and above with
their cells, up to symmetry) of the boards before a death at level 7."""
import sys, numpy as np, collections
w = np.fromfile(sys.argv[1], dtype=np.uint64); LO = int(sys.argv[2]); HI = int(sys.argv[3])
z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1)); en = z
E = np.stack([((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
S = np.where(E > 0, 1 << E, 0).sum(1)
sel = (S >= LO) & (S < HI) & (E.max(1) < 15) & (w != 0)
pre = np.zeros(len(w), bool); nd = 0
for a, b in zip(st, en):
    if b <= a: continue
    if LO <= S[b - 1] < HI and E[b - 1].max() < 15:
        nd += 1; pre[max(a, b - 50):b] = True
pre &= sel
print('%d boards in the range, %d deaths in it, %d boards in the last 50 moves before those deaths' % (sel.sum(), nd, pre.sum()))
for G in (6, 7, 8):
    nb = (E >= G).sum(1)
    dup = np.array([0])
    print('level %d: cells with a tile of %d and above -> share of all boards | of the boards before a death | contents of a frame' % (G, 1 << G))
    for k in range(2, 12):
        a = (nb[sel] == k).mean(); d = (nb[pre] == k).mean()
        if a > 0.002 or d > 0.002: print('   %2d cells (%2d free): %6.2f%% | %6.2f%% | %.1e' % (k, 16 - k, 100 * a, 100 * d, float(G) ** (16 - k)))
SYM = []
for t in range(2):
    for r in range(4):
        m = []
        for i in range(16):
            y, x = divmod(i, 4)
            if t: y, x = x, y
            for _ in range(r): y, x = x, 3 - y
            m.append(4 * y + x)
        SYM.append(m)
def cls(c, G):
    best = None
    for m in SYM:
        d = tuple(c[m[i]] if c[m[i]] >= G else 0 for i in range(16))
        if best is None or d > best: best = d
    return best
for name, mask in (('before a death', pre), ('all (1 board in 50)', sel & (np.arange(len(w)) % 50 == 0))):
    cnt = collections.Counter(cls(list(E[i]), 7) for i in np.flatnonzero(mask))
    tot = sum(cnt.values()); acc = 0
    print('level 7 classes, boards %s: %d classes over %d boards' % (name, len(cnt), tot))
    for j, (c, n) in enumerate(cnt.most_common(400)):
        acc += n
        if j < 12: print('   %5.2f%% (cum %5.1f%%)  %s' % (100 * n / tot, 100 * acc / tot, ' / '.join(' '.join('%2d' % c[4 * r + q] if c[4 * r + q] else ' .' for q in range(4)) for r in range(4))))
        if j + 1 in (20, 50, 100, 200, 400): print('   the %d most common classes hold %.1f%%' % (j + 1, 100 * acc / tot))
