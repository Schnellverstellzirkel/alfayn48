# restage.py OLDRAW NEWRAW "oldtiles" "oldsums" "oldbigfirst" "newtiles" "newsums" "newbigfirst": a raw table (4-cell blocks per stage, then L5 and P5 pairs from stage bigfirst on)
# rewritten for another list of stages; every new stage is a copy of the old stage that holds its boards.
import sys, numpy as np
a = np.fromfile(sys.argv[1], dtype='<f4'); P = 5 * 65536; B = 1 << 20
ot, os_, ob, nt, ns, nb = [[int(x) for x in v.split(',') if x] for v in sys.argv[3:9]]; ob = ob[0]; nb = nb[0]
cls = [(10, 0, 2048), (11, 2048, 4096), (12, 4096, 8192), (13, 8192, 17408), (14, 16384, 34816), (15, 32768, 65536)]
def stage(tiles, sums, m, s): return sum(1 for t in tiles if m >= t) + sum(1 for x in sums if s >= x)
nold = len(ot) + len(os_) + 1; nnew = len(nt) + len(ns) + 1; assert len(a) == nold * P + 2 * B * (nold - ob), (len(a), nold)
src = {}
for m, lo, hi in cls:
    pts = sorted(set([lo, hi] + [x for x in ns if lo < x < hi] + [x for x in os_ if lo < x < hi]))
    for u, v in zip(pts[:-1], pts[1:]):
        s = (u + v) // 2; n = stage(nt, ns, m, s); o = stage(ot, os_, m, s); src.setdefault(n, o)
assert sorted(src) == list(range(nnew)), sorted(src)
blocks = [a[src[n] * P:(src[n] + 1) * P] for n in range(nnew)]
pairs = [a[nold * P + 2 * B * (src[n] - ob): nold * P + 2 * B * (src[n] - ob + 1)] if src[n] >= ob else np.zeros(2 * B, dtype=np.float32) for n in range(nb, nnew)]
np.concatenate(blocks + pairs).tofile(sys.argv[2]); print('stages', nold, '->', nnew, '| source of each new stage:', [src[n] for n in range(nnew)], '| %.0f MB' % ((nnew * P + 2 * B * (nnew - nb)) * 4 / 1e6))
