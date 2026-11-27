# layout sequence of the tiles of 256 and more (oriented) from the six-tile arrival, for a few games of a shape
import sys, numpy as np
sys.path.insert(0, '/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); want = sys.argv[1]; nmax = int(sys.argv[2]); wonw = sys.argv[3]
def show(c): return ' / '.join(' '.join(('%d' % (1 << int(v)) if v else '.') for v in c[4 * r:4 * r + 4]) for r in range(4))
n = 0
for l in open('/mnt/steamlibrary/g2048math/techA/loss/free/c6.txt'):
    l = l.split()
    if l[5] != want or l[1] != wonw: continue
    gi = int(l[0]); g = d[st[gi]:z[gi]]; G = g[0::2]; ka = len(G) - 1 - int(l[2]); ab = int(G[ka])
    mp = [m for m in MAPS if cells(apply(m, ab))[0] == 14 and cells(apply(m, ab))[1] == 13][0]
    C = ((G[ka:, None] >> sh) & np.uint64(15)).astype(np.int64); O = np.zeros_like(C)
    for i in range(16): O[:, mp[i]] = C[:, i]
    print('game', gi, 'won', l[1]); last = None
    for t in range(len(O)):
        lay = tuple((c, int(O[t][c])) for c in range(16) if O[t][c] >= 8)
        if lay != last: print(f'  t {t:3d} sum {sum(1 << int(v) for v in O[t] if v)}: {show(O[t])}'); last = lay
    n += 1
    if n >= nmax: break
