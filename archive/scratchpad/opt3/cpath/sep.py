# data agent 2026-11-27 14:25: class C cases (V < 0.70) against matched controls (V >= 0.88) at every 64 of tile sum from 31744 to 32640.
# Features of the first board at each checkpoint (Lean 11.35 method), z of the difference of means, the first |z| >= 3, who moved there.
import numpy as np, sys, collections
S = sys.argv[1]
grp = {}; 
for l in open(f'{S}/cpath/sel.txt'): p = l.split(); grp[int(p[0])] = p[1]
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
def turned(b):
    for s in range(8):
        c = cells(sym(b, s))
        if c[0] == 14 and c[1] == 13: return c
    for s in range(8):
        c = cells(sym(b, s))
        if c[0] == 14: return c
    return cells(b)
def nonmono(c):
    n = 0
    for k in range(8):
        line = [c[4 * k + j] if k < 4 else c[4 * j + (k - 4)] for j in range(4)]; line = [v for v in line if v]
        n += any(line[i + 1] > line[i] for i in range(len(line) - 1)) and any(line[i + 1] < line[i] for i in range(len(line) - 1))
    return n
def adj(i): r, k = divmod(i, 4); return [4 * rr + kk for rr, kk in ((r - 1, k), (r + 1, k), (r, k - 1), (r, k + 1)) if 0 <= rr < 4 and 0 <= kk < 4]
def dist(c, a, b):
    if a not in c or b not in c: return np.nan
    i, j = c.index(a), c.index(b); return abs(i // 4 - j // 4) + abs(i % 4 - j % 4)
def run(c, top=10):
    if top not in c: return 0
    i = c.index(top); n = 1; v = top
    while v > 1:
        nx = [j for j in adj(i) if c[j] == v - 1]
        if not nx: break
        i = nx[0]; v -= 1; n += 1
    return n
F = ['empty cells', 'non-monotone lines', '16384 in its corner', 'row whole', '1024 under the 16384', 'run down from the 1024', 'd(1024,512)', 'd(512,256)', 'd(256,128)', 'small tiles (64 and under)', '4-spawn share in the window']
def feats(b, n4, nsp):
    c = turned(b)
    return [c.count(0), nonmono(c), int(c[0] == 14), int(c[0] == 14 and c[1] == 13 and c[2] == 12 and c[3] == 11), int(c[4] == 10), run(c), dist(c, 10, 9), dist(c, 9, 8), dist(c, 8, 7), sum(1 for t in c if 0 < t <= 6), n4 / nsp if nsp else np.nan]
X = collections.defaultdict(lambda: {'case': [], 'ctl': []}); W = collections.defaultdict(lambda: {'case': np.zeros(7), 'ctl': np.zeros(7)}); MV = collections.defaultdict(lambda: {'case': [], 'ctl': []})
SR = collections.defaultdict(lambda: {'case': collections.Counter(), 'ctl': collections.Counter()})
NM = ['sq8y', 'uni8q', 'st11k', 'uni6x', 'st13c', 'st12i', 'none']
for l in open(f'{S}/cpath/path.txt'):
    p = l.split(); g, s, b, sr, nm, n4, nsp = int(p[0]), int(p[1]), int(p[2], 16), int(p[3]), int(p[4]), int(p[5]), int(p[6]); cs = np.array([int(x) for x in p[7:14]])
    k = grp[g]; X[s][k].append(feats(b, n4, nsp)); W[s][k] += cs; MV[s][k].append(nm); SR[s][k][NM[sr]] += 1
n1, n0 = len(X[31744]['case']), len(X[31744]['ctl'])
se_auc = np.sqrt((n1 + n0 + 1) / (12 * n1 * n0)); print(f'{n1} cases, {n0} controls. Power: |z| 3 is AUC {0.5 + 3 * se_auc:.3f}, |z| 4 is AUC {0.5 + 4 * se_auc:.3f} (a mean shift of {3 / np.sqrt(n1 * n0 / (n1 + n0)):.3f} and {4 / np.sqrt(n1 * n0 / (n1 + n0)):.3f} SD)')
first = None
for s in sorted(X):
    a = np.array(X[s]['case'], float); c = np.array(X[s]['ctl'], float); zs = []
    for j in range(len(F)):
        x, y = a[:, j][~np.isnan(a[:, j])], c[:, j][~np.isnan(c[:, j])]
        sd = np.sqrt(x.var() / max(len(x), 1) + y.var() / max(len(y), 1)); z = (x.mean() - y.mean()) / sd if sd > 0 else 0.0; zs.append((z, x.mean(), y.mean(), len(x), len(y)))
    big = [(F[j], z) for j, (z, *_) in enumerate(zs) if abs(z) >= 3]
    if big and first is None: first = s
    wc, wk = W[s]['case'], W[s]['ctl']; mv = (np.mean(MV[s]['case']), np.mean(MV[s]['ctl']))
    print(f'-- sum {s}: moves in the window {mv[0]:.1f} cases / {mv[1]:.1f} controls; window moves by uni8q {wc[1] / max(wc.sum(), 1):.3f} / {wk[1] / max(wk.sum(), 1):.3f}, uni6x {wc[3] / max(wc.sum(), 1):.3f} / {wk[3] / max(wk.sum(), 1):.3f}, none {wc[6] / max(wc.sum(), 1):.3f} / {wk[6] / max(wk.sum(), 1):.3f}')
    print('   ' + ' | '.join(f'{F[j]} {m1:.3f}/{m0:.3f} z {z:+.1f}' for j, (z, m1, m0, _, _) in enumerate(zs)))
print('first checkpoint with |z| >= 3 on any feature:', first)
