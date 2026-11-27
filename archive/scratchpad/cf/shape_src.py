# cf/shape_src.py: in the lost games of an arm with --srclog, which layer played the moves that built a deadly shape
# (played afterstate with exact D2 > 0), and which layer played the last 10 moves. usage: shape_src.py ARM.tr ARM.out ARM.src
import sys, collections
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0]); from fdd import games, d2
names = {0: 'search', 1: 'table one move', 2: 'table changed search', 3: 'table kept search', 4: 'relabelled table', 5: 'frame', 6: 'envelope', 7: 'other'}
import numpy as np
won = [int(l.split()[0]) for l in open(sys.argv[2])]; lost = set(g for g, w in enumerate(won) if not w)
v = np.fromfile(sys.argv[1], dtype='<u8'); z = np.flatnonzero(v == 0); st = np.concatenate(([0], z[:-1] + 1))
tr = [v[a:b].tolist() if g in lost else [] for g, (a, b) in enumerate(zip(st, z))]; src = {}
for l in open(sys.argv[3]):
    p = l.split(None, 1)
    if int(p[0]) not in lost: continue
    p = l.split(); src[(int(p[0]), int(p[2], 16), int(p[3], 16))] = int(p[4])
dead, last, alls = collections.Counter(), collections.Counter(), collections.Counter(); nl = 0
for g, (t, w) in enumerate(zip(tr, won)):
    if w: continue
    nl += 1; n = (len(t) - 1) // 2
    for i in range(max(0, n - 200), n):
        b, x = t[2 * i], t[2 * i + 1]; c = names.get(src.get((g, b, x), -1), 'not logged'); alls[c] += 1
        if i >= n - 10: last[c] += 1
        if d2(x) > 0: dead[c] += 1
print('%d lost games' % nl)
for nm, cn in (('moves to an afterstate with D2 > 0', dead), ('last 10 moves', last), ('last 200 moves', alls)):
    tot = sum(cn.values()); print(nm + ': ' + ', '.join('%s %d (%.0f%%)' % (k, v, 100.0 * v / tot) for k, v in cn.most_common()))
