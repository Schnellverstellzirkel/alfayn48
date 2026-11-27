# networks agent 2026-11-26: death-time head. Logistic n-tuple model of "the game dies within H moves" on boards to move, trained on the
# base traces (live conf a81d905e0877, seeds 1 to 3) without the 400 test games of tech A's list; boards with tile sum 16384 to 32767.
# Tuples on the canonical orientation (largest packed of the 8 symmetries): 4 rows, 4 columns, 9 squares, plus one-hot empty cells,
# adjacent equal pairs and tile-sum band. Scores the test rows (rows.txt) into head.f32. head.py DIR H
import sys, numpy as np, time
D = sys.argv[1]; H = int(sys.argv[2]) if len(sys.argv) > 2 else 20
TR = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{}'
test = set(l.split()[0] for l in open(f'{D}/../dvs/boards.txt'))
rng = np.random.default_rng(7); SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
def cells(b): return ((b[:, None] >> SH) & np.uint64(15)).astype(np.int64)
def tsum(c): return np.where(c > 0, 1 << c, 0).sum(1)
P8 = []
g = np.arange(16).reshape(4, 4)
for t in (g, g.T):
    for f in (t, t[::-1], t[:, ::-1], t[::-1, ::-1]): P8.append(f.reshape(-1))
def canon(c):
    best = None; bk = None
    for p in P8:
        cc = c[:, p]  # lexicographic max over the 16 nibbles, cell 0 most significant
        k = np.zeros(len(c), dtype=np.uint64)
        for i in range(16): k = (k << np.uint64(4)) | cc[:, i].astype(np.uint64)
        if best is None: best, bk = cc.copy(), k
        else: m = k > bk; best[m] = cc[m]; bk = np.where(m, k, bk)
    return best
TUP = [[4 * r + x for x in range(4)] for r in range(4)] + [[4 * y + c for y in range(4)] for c in range(4)] + \
      [[4 * r + c, 4 * r + c + 1, 4 * r + c + 4, 4 * r + c + 5] for r in range(3) for c in range(3)]
NT = len(TUP); OFF_E = NT * 65536; OFF_M = OFF_E + 17; OFF_S = OFF_M + 25; NW = OFF_S + 17
def feats(b):
    c = cells(b); e = (c == 0).sum(1); cc = canon(c)
    m = np.zeros(len(b), dtype=np.int64)
    for r in range(4):
        for x in range(3):
            a, z = c[:, 4 * r + x], c[:, 4 * r + x + 1]; m += (a == z) & (a > 0)
            a, z = c[:, 4 * x + r], c[:, 4 * x + r + 4]; m += (a == z) & (a > 0)
    s = np.clip((tsum(c) - 16384) // 1024, 0, 16)
    X = np.empty((len(b), NT + 3), dtype=np.int64)
    for j, t in enumerate(TUP): X[:, j] = j * 65536 + cc[:, t[0]] + 16 * cc[:, t[1]] + 256 * cc[:, t[2]] + 4096 * cc[:, t[3]]
    X[:, NT] = OFF_E + e; X[:, NT + 1] = OFF_M + np.minimum(m, 24); X[:, NT + 2] = OFF_S + s
    return X
t0 = time.time(); Bs, Ys, Gs = [], [], []; nl = nw = 0
for seed in (1, 2, 3):
    d = np.fromfile(TR.format(seed) + '.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(TR.format(seed) + '.out')]
    for gi in range(len(z)):
        if f'{seed}_{gi}' in test: continue
        B = d[st[gi]:z[gi]:2]
        if len(B) < 50: continue
        ts = tsum(cells(B[-1:]))[0]
        if ts < 16384: continue
        T = tsum(cells(B)); win = np.flatnonzero((T >= 16384) & (T < 32768))
        if len(win) == 0: continue
        if won[gi]: pick = rng.choice(win, min(200, len(win)), replace=False); y = np.zeros(len(pick)); nw += 1
        else:
            last = win[win >= len(B) - 1 - 80]; early = win[win < len(B) - 1 - 80]
            pick = np.r_[last, rng.choice(early, min(200, len(early)), replace=False) if len(early) else []].astype(np.int64)
            y = ((len(B) - 1 - pick) < H).astype(float); nl += 1
        Bs.append(B[pick]); Ys.append(y); Gs.append(np.full(len(pick), seed * 10000 + gi))
    del d
B = np.concatenate(Bs); Y = np.concatenate(Ys); G = np.concatenate(Gs)
print(f'head: {nl} lost and {nw} won training games, {len(B)} boards, {int(Y.sum())} within {H} moves of death ({time.time()-t0:.0f} s)', flush=True)
X = feats(B); print(f'features {time.time()-t0:.0f} s', flush=True)
gid = np.unique(G); val = np.isin(G, rng.choice(gid, len(gid) // 10, replace=False)); tr = ~val
def auc(s, y):
    o = np.argsort(s, kind='mergesort'); r = np.empty(len(s)); r[o] = np.arange(1, len(s) + 1)
    # average ranks for ties
    ss = s[o]; i = 0
    while i < len(ss):
        j = i
        while j + 1 < len(ss) and ss[j + 1] == ss[i]: j += 1
        if j > i: r[o[i:j + 1]] = (i + j + 2) / 2
        i = j + 1
    n1 = y.sum(); n0 = len(y) - n1; return (r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
def train(lam, ep):
    w = np.zeros(NW); h = np.full(NW, 1e-6); b0 = np.log(Y[tr].mean() / (1 - Y[tr].mean())); idx = np.flatnonzero(tr)
    for e in range(ep):
        rng.shuffle(idx)
        for k in range(0, len(idx), 32768):
            i = idx[k:k + 32768]; Xi = X[i]; z = b0 + w[Xi].sum(1); p = 1 / (1 + np.exp(-z)); gr = p - Y[i]
            gw = np.zeros(NW); np.add.at(gw, Xi.ravel(), np.repeat(gr, Xi.shape[1])); u = np.unique(Xi); gw[u] += lam * len(i) * w[u]
            h += gw * gw; w -= 0.1 * gw / np.sqrt(h)
    return w, b0

rows = [l.split() for l in open(f'{D}/rows.txt')]; tb = np.array([int(r[5], 16) for r in rows], dtype=np.uint64); XT = feats(tb)
v94 = np.fromfile(f'{D}/v94.f32', np.float32)
def tauc(s, view, ks):
    I = [i for i, r in enumerate(rows) if r[0] == view and int(r[1]) in ks]; y = np.array([int(rows[i][2]) for i in I]); s = np.asarray(s)[I]
    pos, neg = s[y == 1], s[y == 0]; return ((pos[:, None] > neg[None, :]).sum() + 0.5 * (pos[:, None] == neg[None, :]).sum()) / (len(pos) * len(neg))
# raw scalars on the test rows: equal neighbour pairs (fewer = danger), distinct tile values, tiles of 2 and 4
c = cells(tb); m = np.zeros(len(tb))
for r in range(4):
    for x in range(3):
        a, z = c[:, 4 * r + x], c[:, 4 * r + x + 1]; m += (a == z) & (a > 0); a, z = c[:, 4 * x + r], c[:, 4 * x + r + 4]; m += (a == z) & (a > 0)
dist = np.array([len(set(x[x > 0])) for x in c]); small = ((c == 1) | (c == 2)).sum(1)
K0, K4 = set(range(4)), set(range(4, 11))
for name, sc in (('equal neighbour pairs (fewer)', -m), ('distinct tile values (more)', dist), ('tiles of 2 and 4 (more)', small), ('f94 value (lower)', -v94)):
    print(f'  raw {name:32s} view C k 0-3 {tauc(sc, "C", K0):.3f} | k 4-10 {tauc(sc, "C", K4):.3f} | view A k 4-10 {tauc(sc, "A", K4):.3f}', flush=True)
GR = {'r': range(0, 4), 'c': range(4, 8), 'q': range(8, 17), 'e': [17], 'm': [18], 't': [19]}
X0 = X
for gs in ('rcqemt', 'emt', 'rc', 'q', 'rcqet', 'rcq', 'm', 'mt'):
    cols = sorted(sum((list(GR[g]) for g in gs), [])); X = X0[:, cols]
    w, b0 = train(1e-4, 2); va = auc(b0 + w[X[val]].sum(1), Y[val]); st = b0 + w[XT[:, cols]].sum(1)
    print(f'  groups {gs:7s} validation {va:.4f} | view C k 0-3 {tauc(st, "C", K0):.3f} | k 4-10 {tauc(st, "C", K4):.3f} | view A k 4-10 {tauc(st, "A", K4):.3f} ({time.time()-t0:.0f} s)', flush=True)
