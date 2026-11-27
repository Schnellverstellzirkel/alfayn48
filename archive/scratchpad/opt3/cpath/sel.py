# data agent 2026-11-27 14:15: class C cases (row whole, 1024 under the 16384, sq8y V < 0.70) and matched controls (class C, V >= 0.88):
# 3 controls per case from the same trace file with the same entry tile sum (seed 1), else the same trace file
import numpy as np, sys, glob, collections, random
S = sys.argv[1]; random.seed(1)
P = {int(l.split()[0], 16): float(l.split()[1]) for l in open(f'{S}/chain/sq8y_probe_vals.txt')}
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def sym(b, s):
    c = cells(b); o = 0
    for r in range(4):
        for k in range(4):
            rr, kk = r, k
            if s & 4: rr, kk = kk, rr
            if s & 1: kk = 3 - kk
            if s & 2: rr = 3 - rr
            o |= c[4 * rr + kk] << (4 * (4 * r + k))
    return o
def isC(b):
    for s in range(8):
        c = cells(sym(b, s))
        if c[0] == 14 and c[1] == 13 and c[2] == 12 and c[3] == 11 and c[4] == 10: return True
    return False
def ts(b): return sum(1 << t for t in cells(b) if t)
outs = sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_*.out')); bounds = []; g0 = 0
for f in outs: n = sum(1 for _ in open(f)); bounds.append((g0, g0 + n, f.split('/')[-1])); g0 += n
def tfile(g): return next(i for i, (a, b, _) in enumerate(bounds) if a <= g < b)
cases, ctl = [], collections.defaultdict(list)
for l in open(f'{S}/low/arr32640.txt'):
    p = l.split(); g, won, b = int(p[0]), int(p[1]), int(p[3], 16); v = P.get(b)
    if v is None or not isC(b): continue
    if v < 0.70: cases.append((g, won, v, tfile(g), ts(b)))
    elif v >= 0.88: ctl[(tfile(g), ts(b))].append((g, won, v)); ctl[(tfile(g), None)].append((g, won, v))
used = set(); out = []
for g, won, v, tf, s in cases:
    out.append((g, 'case', won, v)); pool = [x for x in ctl[(tf, s)] if x[0] not in used] or [x for x in ctl[(tf, None)] if x[0] not in used]
    for x in random.sample(pool, min(3, len(pool))): used.add(x[0]); out.append((x[0], 'ctl', x[1], x[2]))
with open(f'{S}/cpath/sel.txt', 'w') as f:
    for g, k, won, v in sorted(out): f.write(f'{g} {k} {won} {v:.6f}\n')
c = collections.Counter(k for _, k, _, _ in out); print(len(cases), 'cases,', c['ctl'], 'matched controls; case win', np.mean([x[1] for x in cases]).round(4))
