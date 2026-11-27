# techniques agent: after each carry of the largest tile (2^k first appears), is it off the corner, and for how much tile sum
import sys, numpy as np, collections
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
R = collections.defaultdict(list)
for a, e in zip(st, z):
    g = d[a:e]; bs = g[0:-1:2]; last = ex(g[-1]); fin = max(last); fs = sum(1 << v for v in last if v)
    cur = None
    for t, b in enumerate(bs):
        c = ex(b); m = max(c)
        if cur is None or m > cur[0]:
            if cur and cur[0] >= 12: R[cur[0]].append((cur[1], cur[2], cur[3], True))
            pos = c.index(m); off = pos not in (0, 3, 12, 15)
            cur = [m, off, 0, sum(1 << v for v in c if v)]
        elif cur[1] and cur[2] == 0 and c.index(m) in (0, 3, 12, 15):
            cur[2] = sum(1 << v for v in c if v) - cur[3]
    if cur and cur[0] >= 12: R[cur[0]].append((cur[1], cur[2], cur[3], False))
for k in sorted(R):
    v = R[k]; off = [x for x in v if x[0]]; on = [x for x in v if not x[0]]
    back = [x[1] for x in off if x[1] > 0]
    pl = lambda L: sum(1 for x in L if not x[3]) / max(len(L), 1) * 100
    print(f"carry to {1<<k}: {len(v)} carries, off the corner {len(off)/len(v)*100:.0f}%, back in the corner after {np.median(back) if back else 0:.0f} of tile sum (median, n {len(back)}), never back {sum(1 for x in off if x[1]==0)} | game ends at this rung: off {pl(off):.1f}% (n {len(off)}), on {pl(on):.1f}% (n {len(on)})")
