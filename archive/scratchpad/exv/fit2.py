# networks agent 2026-11-26: exit-value models on the squeeze-table exit pools (exits.npy from build.py), seeds held out (3 folds).
# Targets: W (the real 32768 outcome of a live game from the exit, 3,800 exits) and V (stage success, all 29,530).
# Baseline: Lean's sums1 value (band survivor value x exact one-spawn survival), band values refitted on the training seeds' V.
import sys, numpy as np
D = sys.argv[1]; a = np.load(f'{D}/exits.npy'); n = len(a)
NAMES = ['st11k', 'st12i', 'st13c']; LO = [28928, 26880, 23552]
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def path(c):   # tech A's snake path (free11/snake.py), generalised: boustrophedon from the corner of the largest tile
    i = c.index(max(c)); r, cc = divmod(i, 4)
    if (r, cc) not in ((0, 0), (0, 3), (3, 0), (3, 3)): return None
    dr = 1 if r == 0 else -1; dc = 1 if cc == 0 else -1; rows = c[r * 4 + cc + dc] >= c[(r + dr) * 4 + cc]; P = []
    for k in range(4):
        line = [(r + dr * k, cc + dc * j) if rows else (r + dr * j, cc + dc * k) for j in range(4)]
        if k % 2: line = line[::-1]
        P += [x * 4 + y for x, y in line]
    return P
def feats(y, E):
    c = cells(y); e = sum(1 for x in c if x == 0)
    m = sum(1 for i in range(16) if (i % 4 < 3 and c[i] and c[i + 1] == c[i])) + sum(1 for i in range(12) if c[i] and c[i + 4] == c[i])
    P = path(c); f = {'empty': min(e, 6), 'merges': min(m, 6), 'corner': int(P is not None)}
    nE1 = sum(1 for x in c if x == E - 1); nE2 = sum(1 for x in c if x == E - 2); f['nE1'] = min(nE1, 2); f['nE2'] = min(nE2, 2)
    if P is None: f.update(mono=0, feeder=4, gap=6, slot=3, sdist=4, fall=0); return f
    p = [c[i] for i in P]; mono = 1
    while mono < 16 and p[mono] and p[mono] < p[mono - 1]: mono += 1
    f['mono'] = min(mono, 10)
    seg = p[mono:mono + 4]   # feeder: the cells after the strictly decreasing run (tech A's aligned / reversed / middle / empty)
    if len(seg) == 0 or max(seg) == 0: f['feeder'] = 3; f['gap'] = 6
    else:
        mx = max(seg); j = seg.index(mx); f['feeder'] = 0 if j == 0 else (1 if j >= 2 and seg[0] < mx - 1 else 2); f['gap'] = min(max(p[mono - 1] - mx, 0), 6)
    # the stage slot: the first path cell after the fixed run of tiles above 2^E; home = the largest tile below 2^E sits in it
    k = 0
    while k < 16 and p[k] > E and (k == 0 or p[k] < p[k - 1]): k += 1
    rest = [x for x in p[k:] if x < E]; mr = max(rest) if rest else 0
    f['slot'] = 0 if k < 16 and p[k] == mr and mr > 0 else (1 if k < 16 and p[k] == 0 else 2)
    f['sdist'] = min(next((j for j in range(k, 16) if p[j] == mr), 16) - k, 4) if k < 16 else 4
    f['fall'] = min(max(E - mr, 0), 4)
    return f
F = [feats(a['y'][i], int(a['E'][i])) for i in range(n)]
keys = ['empty', 'merges', 'corner', 'nE1', 'nE2', 'mono', 'feeder', 'gap', 'slot', 'sdist', 'fall']
band = np.array([min((int(a['s'][i]) - LO[a['t'][i]]) // 256, 7) for i in range(n)])
cols = []   # one-hot design: table x 256-band, table x each feature value, s1 terms
def oh(name, v):
    for u in np.unique(v): cols.append((f'{name}={u}', (v == u).astype(float)))
t = a['t'].astype(int); oh('tb', t * 10 + band)
for k in keys:
    v = np.array([F[i][k] for i in range(n)]); oh(k, v); oh(k + 'xt', t * 100 + v)
s1 = a['s1'].astype(float); cols += [('s1', s1), ('s1zero', (s1 < 0.001).astype(float)), ('s1part', ((s1 > 0.001) & (s1 < 0.999)).astype(float))]
import os
HD = None
if os.path.exists(f'{D}/spawn_h3.f32'):
    si = np.load(f'{D}/spawn_idx.npy'); sw = np.load(f'{D}/spawn_w.npy'); HD = np.zeros(n)
    for xs in (1, 2, 3):
        p = 1 / (1 + np.exp(-np.fromfile(f'{D}/spawn_h{xs}.f32', np.float32).astype(float))); hx = np.bincount(si, sw * p, minlength=n); HD[a['seed'] == xs] = hx[a['seed'] == xs]
    hq = np.quantile(HD, [.2, .4, .6, .8, .9, .95]); hb = np.searchsorted(hq, HD); oh('head', hb); oh('headxt', t * 10 + hb); cols.append(('loghead', np.log(HD + 1e-4)))
    print(f'head feature: mean death probability over the spawns, quantiles {np.round(hq, 4).tolist()}', flush=True)
NOHEAD = [i for i, (nm2, _) in enumerate(cols) if not nm2.startswith('head') and nm2 != 'loghead']
X = np.stack([c for _, c in cols], 1); print(f'exit model: {n} exits, {X.shape[1]} one-hot columns', flush=True)
V = (a['v'] >= 1).astype(float); Vh = np.where(a['v'] == 2, 0.5, (a['v'] == 1).astype(float)) if True else V
Wm = a['w'] != 255; W = np.where(Wm, a['w'], 0).astype(float); seed = a['seed'].astype(int)
def logfit(X, y, wt, lam, it=300):
    w = np.zeros(X.shape[1]); b = np.log((y * wt).sum() / ((1 - y) * wt).sum()); lr = 1.0
    for _ in range(it):   # Newton steps with L2
        z = X @ w + b; p = 1 / (1 + np.exp(-z)); g = X.T @ ((p - y) * wt) + lam * w; gb = ((p - y) * wt).sum()
        h = (X * (p * (1 - p) * wt)[:, None]).T @ X + lam * np.eye(X.shape[1]); hb = (p * (1 - p) * wt).sum()
        w -= np.linalg.solve(h, g); b -= gb / hb
    return w, b
def auc(s, y):
    o = np.argsort(s); r = np.empty(len(s)); r[o] = np.arange(1, len(s) + 1)
    _, inv, cnt = np.unique(s, return_inverse=True, return_counts=True); cs = np.cumsum(cnt); r = (cs - (cnt - 1) / 2)[inv]
    n1 = y.sum(); n0 = len(y) - n1; return (r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
def iso(x, y):   # pool adjacent violators, returns a step function
    o = np.argsort(x); xs, ys = x[o], y[o].astype(float); bl = [[ys[0], 1, xs[0]]]
    for v, xx in zip(ys[1:], xs[1:]):
        bl.append([v, 1, xx])
        while len(bl) > 1 and bl[-2][0] / bl[-2][1] > bl[-1][0] / bl[-1][1]: v2, n2, _ = bl.pop(); bl[-1][0] += v2; bl[-1][1] += n2
    xb = np.array([b[2] for b in bl]); yb = np.array([b[0] / b[1] for b in bl]); return lambda q: yb[np.clip(np.searchsorted(xb, q, side='right') - 1, 0, len(yb) - 1)]
ts = a['s'].astype(int)
B = {}
for ti, nm in enumerate(NAMES): B[ti] = [tuple(int(float(x)) for x in l.split()[:2]) for l in open(f'/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census/bands_{nm}_s1.txt')]
predVn = np.zeros(n); predWn = np.zeros(n); predV = np.zeros(n); predW = np.zeros(n); predW2 = np.zeros(n); sumsf = np.zeros(n); sumsW = np.zeros(n)
for fs in (1, 2, 3):
    tr, te = seed != fs, seed == fs
    # sums1 refitted on the training seeds: band survivor value = band V (away 0.5 for st11k) / band sum of s1
    for ti in range(3):
        for lo, hi in B[ti]:
            m = (t == ti) & (ts >= lo) & (ts <= hi); mt = m & tr; val = Vh[mt].sum() / max(s1[mt].sum(), 1e-9); sumsf[m & te] = val * s1[m & te]
    wv, bv = logfit(X[tr], V[tr], np.ones(tr.sum()), 3.0); predV[te] = 1 / (1 + np.exp(-(X[te] @ wv + bv)))
    trw = tr & Wm; ww, bw = logfit(X[trw], W[trw], np.ones(trw.sum()), 10.0); predW[te] = 1 / (1 + np.exp(-(X[te] @ ww + bw)))
    # stacked: the V model's logit (fitted on training seeds) and table x band as the only inputs of the W model
    lv = X @ wv + bv; X2 = np.stack([lv] + [c for nm2, c in cols if nm2.startswith('tb=')], 1); w2, b2 = logfit(X2[trw], W[trw], np.ones(trw.sum()), 3.0)
    predW2[te] = 1 / (1 + np.exp(-(X2[te] @ w2 + b2)))
    for ti in range(3):
        f = iso(sumsf[trw & (t == ti)], W[trw & (t == ti)]); m = te & (t == ti); sumsW[m] = f(sumsf[m])   # sums1 mapped to W per table on the training seeds
    if HD is not None:
        Xn = X[:, NOHEAD]; wq, bq = logfit(Xn[tr], V[tr], np.ones(tr.sum()), 3.0); predVn[te] = 1 / (1 + np.exp(-(Xn[te] @ wq + bq)))
        lq = Xn @ wq + bq; X3 = np.stack([lq] + [c for nm2, c in cols if nm2.startswith('tb=')], 1); w3, b3 = logfit(X3[trw], W[trw], np.ones(trw.sum()), 3.0); predWn[te] = 1 / (1 + np.exp(-(X3[te] @ w3 + b3)))
print('held-out by seed (3 folds). netV>W = V model (with the head if present) mapped to W with table x band; no-head = the same without the head feature')
def wab(p, y, m):   # mean AUC inside the 256-bands of mask m, weighted by band size
    tot = 0; sw = 0
    for ti in range(3):
        for bb in range(8):
            k = m & (t == ti) & (band == bb)
            if k.sum() >= 30 and 0 < y[k].sum() < k.sum(): tot += auc(p[k], y[k]) * k.sum(); sw += k.sum()
    return tot / sw if sw else float('nan')
for nm, m in [('all', np.ones(n, bool))] + [(NAMES[ti], t == ti) for ti in range(3)]:
    mw = m & Wm
    print(f'  {nm:6s} inside 256-bands, AUC on W ({mw.sum()}): sums1 {wab(sumsf, W, mw):.3f} x19x {wab(a["x19"].astype(float), W, mw):.3f} no-head {wab(predWn, W, mw):.3f} netV>W {wab(predW2, W, mw):.3f} head alone {wab(-HD if HD is not None else sumsf, W, mw):.3f}'
          f' | on V ({m.sum()}): sums1 {wab(sumsf, V, m):.3f} no-head {wab(predVn, V, m):.3f} netV {wab(predV, V, m):.3f} head alone {wab(-HD if HD is not None else sumsf, V, m):.3f}', flush=True)
def line(nm, m):
    mw = m & Wm; out = f'  {nm:16s} W n {mw.sum():5d} mean {W[mw].mean():.3f} | AUC W: sums1 {auc(sumsf[mw], W[mw]):.3f} x19x {auc(a["x19"][mw].astype(float), W[mw]):.3f} netW {auc(predW[mw], W[mw]):.3f} netV>W {auc(predW2[mw], W[mw]):.3f}'
    out += f' | Brier W: sums1 iso {np.mean((sumsW[mw] - W[mw]) ** 2):.4f} netW {np.mean((predW[mw] - W[mw]) ** 2):.4f} netV>W {np.mean((predW2[mw] - W[mw]) ** 2):.4f} const {W[mw].var():.4f}'
    out += f' | V n {m.sum()} AUC V: sums1 {auc(sumsf[m], V[m]):.3f} netV {auc(predV[m], V[m]):.3f}'; print(out, flush=True)
line('all', np.ones(n, bool))
for ti, nm in enumerate(NAMES):
    line(nm, t == ti)
    for bb in np.unique(band[t == ti]):
        m = (t == ti) & (band == bb)
        if (m & Wm).sum() >= 100: line(f'  {LO[ti] + 256 * bb}+', m)
# calibration of netV>W and of sums1 (isotonic) on W: 5 bins of predicted value
for nm, p in (('netV>W', predW2), ('no-head', predWn), ('sums1 iso', sumsW)):
    q = np.quantile(p[Wm], [0, .2, .4, .6, .8, 1]); s = []
    for k in range(5):
        m = Wm & (p >= q[k]) & (p <= q[k + 1]); s.append(f'{p[m].mean():.3f}/{W[m].mean():.3f} ({m.sum()})')
    print(f'  calibration {nm:10s} predicted/real by fifth: ' + ' '.join(s))
# what the V model weighs: largest coefficients of the full fit
wv, bv = logfit(X, V, np.ones(n), 3.0); o = np.argsort(-np.abs(wv))[:25]; print('  V model, largest weights: ' + ', '.join(f'{cols[i][0]} {wv[i]:+.2f}' for i in o))
np.save(f'{D}/pred.npy', np.stack([predV, predW, predW2, sumsf, sumsW]))
