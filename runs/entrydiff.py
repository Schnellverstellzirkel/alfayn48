#!/usr/bin/env python3
"""runs/entrydiff.py TRACE_A TRACE_B Y_A Y_B [N]: two traced entry runs on the same boards under two labellings (same
seed, so the spawns are the same while the moves are the same). For each game: the first board where the two games
differ once B is mapped back to the labels of A. Prints how long the games agree, what the tile sum is at the split,
and N examples among the games that B loses and A does not."""
import sys, numpy as np, collections, random
A = np.fromfile(sys.argv[1], dtype=np.uint64); B = np.fromfile(sys.argv[2], dtype=np.uint64); YA, YB = int(sys.argv[3]), int(sys.argv[4])
N = int(sys.argv[5]) if len(sys.argv) > 5 else 0
top = {24576: (14, 12, 11, 10), 28672: (14, 13, 11, 10), 30720: (14, 13, 12, 10), 31744: (14, 13, 12, 11)}
back = dict(zip(top[YB], top[YA]))
def split(w):
    z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1)); return [w[a:b] for a, b in zip(st, z)]
ga, gb = split(A), split(B); assert len(ga) == len(gb)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def tsum(c): return sum((1 << e) for e in c if e)
def mapped(b): return tuple(back.get(x, x) if x >= 10 else x for x in cells(b))
def show(c): return [' '.join('%2d' % c[4 * r + q] if c[4 * r + q] else ' .' for q in range(4)) for r in range(4)]
agree = []; at = collections.Counter(); ex = []; nb = 0; na = 0; both = 0
for i, (a, b) in enumerate(zip(ga, gb)):
    da = tsum(cells(a[-1])) < YA + 252; db = tsum(cells(b[-1])) < YB + 252
    na += da; nb += db; both += da and db
    t = 0; L = min(len(a), len(b))
    while t < L and tuple(cells(a[t])) == mapped(b[t]): t += 1
    agree.append(t)
    if t < L:
        s = tsum(cells(a[t - 1])) - YA if t > 0 else -999
        at['before the crossing' if s < 0 else 'at or after it'] += 1
    if db and not da: ex.append((i, t))
n = len(ga); ag = np.array(agree)
print('%d games | A loses %d (%.2f%%), B loses %d (%.2f%%), both %d' % (n, na, 100 * na / n, nb, 100 * nb / n, both))
print('boards in common before the first difference: median %d, quartiles %d %d, never differ %d' % (np.median(ag), np.percentile(ag, 25), np.percentile(ag, 75), sum(1 for i in range(n) if agree[i] >= min(len(ga[i]), len(gb[i])))))
print('first difference:', dict(at))
random.seed(2)
for i, t in random.sample(ex, min(N, len(ex))):
    a, b = ga[i], gb[i]
    print('game %d | agree for %d boards | A plays %d more boards, B %d more and dies' % (i, t, len(a) - t, len(b) - t))
    com = [cells(a[k]) for k in range(max(0, t - 3), t)]
    nxa = [cells(a[k]) for k in range(t, min(len(a), t + 7))]; nxb = [list(mapped(b[k])) for k in range(t, min(len(b), t + 7))]
    for name, seq in (('A', com + nxa), ('B', com + nxb)):
        print('  ' + name + ': ' + '  '.join('%-11s' % ('s%+d' % (tsum(c) - YA)) for c in seq))
        rows = [show(c) for c in seq]
        for r in range(4): print('     ' + '  '.join(x[r] for x in rows))
    last = [list(mapped(b[k])) for k in range(max(t, len(b) - 6), len(b))]
    print('  B, last boards: ' + '  '.join('%-11s' % ('s%+d' % (tsum(c) - YA)) for c in last)); rows = [show(c) for c in last]
    for r in range(4): print('     ' + '  '.join(x[r] for x in rows))
