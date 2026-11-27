# data agent 2026-11-27 13:50: exclusive classes of the 32640 entries under sq8y V 0.70, with point shares
import numpy as np, sys, collections
S = sys.argv[1]; TOP = 0.8944; REACH = 0.876
exec(open(f'{S}/low/low.py').read().split('NM = [')[0].split('P = {}')[1].join(['', '']) if False else '')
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
def nonmono(c):
    n = 0
    for k in range(8):
        line = [c[4 * k + j] if k < 4 else c[4 * j + (k - 4)] for j in range(4)]; line = [v for v in line if v]
        n += any(line[i + 1] > line[i] for i in range(len(line) - 1)) and any(line[i + 1] < line[i] for i in range(len(line) - 1))
    return n
rows = [(int(l.split()[1]), int(l.split()[3], 16)) for l in open(f'{S}/low/arr32640.txt')]
won = np.array([r[0] for r in rows]); v = np.array([P.get(r[1], np.nan) for r in rows]); ok = ~np.isnan(v); N = ok.sum(); low = ok & (v < 0.70)
def cls(b):
    for s in range(8):
        x = sym(b, s); c = cells(x)
        if c[0] == 14 and c[1] == 13: break
    else:
        return ('A 16384 off its corner or 8192 not beside it', None)
    e = c.count(0); nm = nonmono(c)
    if not (c[2] == 12 and c[3] == 11):
        p = c.index(11) if 11 in c else -1
        return (f'B row broken, 2048 in cell {p}', None)
    p1 = c.index(10)
    sub = 'C row whole, 1024 under the 16384 (cell 4)' if p1 == 4 else f'D row whole, 1024 in cell {p1}'
    return (sub, (min(e, 3), min(nm, 3)))
C = [cls(r[1]) for r in rows]
print(f'{low.sum()} entries under 0.70 of {N}; mean V {v[low].mean():.4f}; real win {won[low].mean():.4f}; {100 * (TOP - v[low]).sum() / N:.2f} points of the 32640 win')
print('class: entries under 0.70 / all entries of the class, mean V of the low ones, their real win, points of the 32640 win, points a game')
cnt = collections.Counter(C[i][0] for i in np.where(low)[0])
for k in sorted(cnt, key=lambda k: -(TOP - v[low & np.array([c[0] == k for c in C])]).sum()):
    m = low & np.array([c[0] == k for c in C]); a = ok & np.array([c[0] == k for c in C]); pts = 100 * (TOP - v[m]).sum() / N
    if m.sum() >= 20: print(f'  {k:48s} {m.sum():5d} / {a.sum():6d}  V {v[m].mean():.3f}  win {won[m].mean():.3f}  {pts:.2f}  {pts * REACH:.2f}')
rest = [k for k in cnt if cnt[k] < 20]; m = low & np.array([c[0] in rest for c in C]); print(f'  {"other classes under 20 entries each":48s} {m.sum():5d}           V {v[m].mean():.3f}  win {won[m].mean():.3f}  {100 * (TOP - v[m]).sum() / N:.2f}')
key = 'C row whole, 1024 under the 16384 (cell 4)'
print(f'inside {key}: (empty cells capped 3, non-monotone lines capped 3), low entries / all, V of all, V of the low')
cc = collections.Counter(C[i][1] for i in np.where(ok)[0] if C[i][0] == key)
for f in sorted(cc):
    a = ok & np.array([c == (key, f) for c in C]); m = a & low
    print(f'  {str(f):8s} low {m.sum():5d} / {a.sum():6d} ({m.sum() / a.sum():.3f})  V all {v[a].mean():.3f}  V low {v[m].mean() if m.any() else float("nan"):.3f}  pts {100 * (TOP - v[m]).sum() / N:.2f}')
