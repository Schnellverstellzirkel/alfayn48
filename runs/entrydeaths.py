#!/usr/bin/env python3
"""runs/entrydeaths.py TRACE Y: the games of a traced entry run (runs/entrytrace.sh) that die before tile sum Y + 256.
For each death: the largest tile made below the top row since the start (how far the cascade went), the number of
moves played, and the tile sum at the death. The dynamics of a board and of its relabelled copy are the same until
the first tile of 1024 is made, so deaths before that tile are due to the choice of moves alone."""
import sys, numpy as np, collections
w = np.fromfile(sys.argv[1], dtype=np.uint64); Y = int(sys.argv[2])
z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1)); en = z
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def tsum(c): return sum((1 << e) for e in c if e)
n = 0; dead = 0; stage = collections.Counter(); when = collections.Counter(); ex = []
for a, b in zip(st, en):
    if b <= a: continue
    n += 1; g = w[a:b]; c0 = cells(g[0]); cl = cells(g[-1]); s = tsum(cl)
    # the last board to move is recorded: a game that arrived ends 2 or 4 below Y + 256
    if s >= Y + 252: continue
    dead += 1
    top0 = sorted([x for x in c0 if x >= 10], reverse=True); low0 = sorted([x for x in c0 if 6 <= x < 10], reverse=True)
    # how far the cascade went: compare the multiset of tiles of 64 and above at the death with the start
    big = sorted([x for x in cl if x >= 6], reverse=True)
    made10 = sum(1 for x in cl if x >= 10) > len(top0) or sorted([x for x in cl if x >= 10], reverse=True) != top0
    pairs = [x for x in set(big) if big.count(x) >= 2]
    lowl = sorted([x for x in cl if 6 <= x < 10], reverse=True)
    if made10: k = 'a tile of 1024 was made (or the top row changed)'
    elif lowl == low0: k = 'chain as at the start (no 64 added)'
    elif pairs: k = 'a pair of equal tiles of 64 to 512 is on the board (cascade not finished)'
    elif len(lowl) == len(low0) + 1 and set(low0) <= set(lowl): k = 'the 64 is in the chain, no second 64 merged'
    else: k = 'cascade partly done, tiles of 64 to 512: ' + ' '.join(map(str, lowl))
    stage[k] += 1; when['before %d' % Y if s < Y else 'at %d or after' % Y] += 1
    if len(ex) < 400: ex.append((k, g))
print('%d games, %d die before %d (%.2f%%)' % (n, dead, Y + 256, 100 * dead / n))
for k, c in when.most_common(): print('   %-22s %4d (%.2f%% of the games)' % (k, c, 100 * c / n))
for k, c in stage.most_common(): print('   %4d (%.2f%%)  %s' % (c, 100 * c / n, k))
if len(sys.argv) > 3:
    import random; random.seed(1)
    def show(b):
        c = cells(b); return [' '.join('%2d' % c[4 * r + q] if c[4 * r + q] else ' .' for q in range(4)) for r in range(4)]
    for k, g in random.sample(ex, min(int(sys.argv[3]), len(ex))):
        offs = [o for o in (40, 30, 22, 16, 12, 9, 7, 5, 4, 3, 2, 1, 0) if o < len(g)]
        print(k, '| moves', len(g)); print('  '.join('%-11s' % ('-%d s%d' % (o, tsum(cells(g[-1 - o])))) for o in offs))
        rows = [show(g[-1 - o]) for o in offs]
        for r in range(4): print('  '.join(x[r] for x in rows))
