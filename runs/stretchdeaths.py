#!/usr/bin/env python3
"""runs/stretchdeaths.py TRACE LO HI [NSHOW]: the boards of a trace with a tile sum in [LO, HI) and no 32768 tile.
Prints the placements of the tiles of 1024 and above (board turned so the largest tile is in the top left corner
and the second largest is on the top row when possible), how often each occurs, the share of the deaths of the
stretch that each placement holds at the death, and how many moves before the death the game left the most
common placement."""
import sys, numpy as np, collections
w = np.fromfile(sys.argv[1], dtype=np.uint64); LO = int(sys.argv[2]); HI = int(sys.argv[3])
z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1)); en = z
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def tsum(c): return sum((1 << e) for e in c if e)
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
def canon(c):
    best = None
    for m in SYM:
        d = [c[m[i]] for i in range(16)]
        key = tuple(d)
        if best is None or key > best: best = key
    return list(best)
def place(c):
    d = canon(c)
    return ' / '.join(' '.join(('%2d' % d[4 * r + q]) if d[4 * r + q] >= 10 else ' .' for q in range(4)) for r in range(4))
cnt = collections.Counter(); dcnt = collections.Counter(); games = 0; deaths = 0; left = []; ex = []
for a, b in zip(st, en):
    if b <= a: continue
    g = w[a:b]; cs = [cells(x) for x in g]; ss = [tsum(c) for c in cs]
    idx = [i for i, s in enumerate(ss) if LO <= s < HI and 15 not in cs[i]]
    if not idx: continue
    games += 1
    pl = [place(cs[i]) for i in idx]
    for p in pl: cnt[p] += 1
    if idx[-1] == len(g) - 1:
        deaths += 1; dcnt[pl[-1]] += 1; ex.append((g, idx, pl))
top = cnt.most_common(1)[0][0]; tot = sum(cnt.values())
print('%d games enter the stretch %d to %d, %d die in it (%.2f%%), %d boards' % (games, LO, HI, deaths, 100 * deaths / games, tot))
print('placements of the tiles of 1024 and above (share of boards | share of the boards at the death):')
for p, c in cnt.most_common(12): print('  %-50s %6.2f%% | %6.2f%%' % (p, 100 * c / tot, 100 * dcnt[p] / max(deaths, 1)))
other = sum(c for p, c in cnt.items() if p not in dict(cnt.most_common(12)))
print('  others %.2f%%' % (100 * other / tot))
# when did the dying games leave the most common placements for good
good = set(p for p, c in cnt.most_common() if c / tot > 0.02)
h = collections.Counter()
for g, idx, pl in ex:
    k = len(pl)
    while k > 0 and pl[k - 1] not in good: k -= 1
    off = len(pl) - k
    h['0 (dies in a common placement)' if off == 0 else '1 to 5' if off <= 5 else '6 to 20' if off <= 20 else '21 to 60' if off <= 60 else 'more than 60'] += 1
print('moves between leaving the common placements (each above 2%% of the boards) and the death:')
for k in ('0 (dies in a common placement)', '1 to 5', '6 to 20', '21 to 60', 'more than 60'): print('  %-32s %4d (%.1f%% of the deaths)' % (k, h[k], 100 * h[k] / max(deaths, 1)))
if len(sys.argv) > 4:
    import random; random.seed(3)
    def show(c): return [' '.join('%2d' % c[4 * r + q] if c[4 * r + q] else ' .' for q in range(4)) for r in range(4)]
    for g, idx, pl in random.sample(ex, min(int(sys.argv[4]), len(ex))):
        offs = [o for o in (60, 40, 30, 22, 16, 12, 9, 7, 5, 4, 3, 2, 1, 0) if o < len(g)]
        print('moves in the stretch', len(idx)); print('  '.join('%-11s' % ('-%d s%d' % (o, tsum(cells(g[-1 - o])))) for o in offs))
        rows = [show(canon(cells(g[-1 - o]))) for o in offs]
        for r in range(4): print('  '.join(x[r] for x in rows))
