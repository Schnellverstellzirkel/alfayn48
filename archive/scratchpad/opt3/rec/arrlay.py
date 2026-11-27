# data agent 2026-11-27 16:35 (coordinator: record-table status): the layout of the large tiles at the 31744 arrival, d8 (macroxue, 989
# traced games from empty) against ours (53,466 arrivals of the base traces): distinct arrangements of the tiles of 1024 and more up to
# symmetry, and the shape of the four largest (one line, a 2x2 square, other). Sizes a list-restricted exact table from d8's arrivals.
import numpy as np, glob, collections
def nibs(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def canon_big(c):
    g = [[v if v >= 10 else 0 for v in c[r * 4:r * 4 + 4]] for r in range(4)]; out = []
    for _ in range(4):
        g = [list(r) for r in zip(*g[::-1])]
        for h in (g, [r[::-1] for r in g]): out.append(tuple(sum(h, [])))
    return min(out)
def shape(c):
    top = sorted(range(16), key=lambda i: -c[i])[:4]; rs = {i // 4 for i in top}; cs = {i % 4 for i in top}
    if len(rs) == 1 or len(cs) == 1: return 'line'
    if len(rs) == 2 and len(cs) == 2 and max(rs) - min(rs) == 1 and max(cs) - min(cs) == 1: return 'square'
    return 'other'
def tsum(c): return sum(1 << v for v in c if v)
def report(name, boards):
    A = collections.Counter(); Sh = collections.Counter(); n = 0
    for b in boards:
        c = nibs(b); n += 1; A[canon_big(c)] += 1; Sh[shape(c)] += 1
    top = A.most_common(); cum = np.cumsum([v for _, v in top]) / n
    print(f'{name}: {n} arrivals at 31744; shape of the four largest: ' + ', '.join(f'{k} {100 * v / n:.1f}%' for k, v in Sh.most_common()) + f'; arrangements of the tiles of 1024 and more: {len(A)} distinct, the top one holds {100 * cum[0]:.1f}%, 10 hold {100 * cum[min(9, len(cum) - 1)]:.1f}%, 90% in {int(np.searchsorted(cum, 0.9)) + 1}, 99% in {int(np.searchsorted(cum, 0.99)) + 1}')
    for a, v in top[:3]: print('   ', ' / '.join(' '.join(f'{x:2d}' for x in a[r * 4:r * 4 + 4]) for r in range(4)), f'  {100 * v / n:.1f}%')
d8 = []
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    w = np.fromfile(f, '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1])
    for a, b in zip(s0, z):
        B = w[a:b][0::2]
        for x in B[max(0, len(B) - 2500):].tolist() if len(B) else []:
            if tsum(nibs(x)) >= 31744: d8.append(x); break
report('d8', d8)
report('ours', [int(l.split()[3], 16) for l in open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/opt3u/arr31744.txt')])
