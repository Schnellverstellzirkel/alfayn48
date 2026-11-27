# cf/shape_tab.py: moves into D2 > 0 afterstates in lost games, by (layer code, table index, tile-sum band, empty cells of the board).
import sys, collections, numpy as np
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0]); from fdd import d2, emp
won = [int(l.split()[0]) for l in open(sys.argv[2])]; lost = set(g for g, w in enumerate(won) if not w)
def tsum(x): return sum((1 << ((x >> (4 * i)) & 15)) for i in range(16) if (x >> (4 * i)) & 15)
c = collections.Counter(); allc = collections.Counter()
for l in open(sys.argv[3]):
    p = l.split()
    if int(p[0]) not in lost: continue
    b, x, code, li = int(p[2], 16), int(p[3], 16), int(p[4]), int(p[5])
    if len(emp(x)) > 2: continue
    band = 'under 31744' if tsum(b) < 31744 else 'from 31744'
    k = (code, li, band, len(emp(b))); allc[k] += 1
    if d2(x) > 0: c[k] += 1
for k, v in sorted(c.items(), key=lambda z: -z[1])[:20]: print('code %d table %d %s, board with %d empty: %d moves into D2 > 0, of %d moves to at most 2 empty' % (k + (v, allc[k])))
