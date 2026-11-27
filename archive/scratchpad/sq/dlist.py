# greedy decision list on a solved row-1 stage (minitail MINI_DUMP): which afterstate features pick an exact move
# usage: dlist.py DUMP G "row exps" "stub cells" GOALCELL
import numpy as np, sys
f, G = sys.argv[1], int(sys.argv[2]); ROW = [int(x) for x in sys.argv[3].split(',')]; STUB = [int(x) for x in sys.argv[4].split(',')]; GC = int(sys.argv[5])
dt = np.dtype([('p', 'u1'), ('h', '<u2'), ('x', '<u4'), ('v', '<f4'), ('q', '<f4', (4,)), ('r', '<f4')])
D = np.fromfile(f, dt); D = D[D['r'] > 0]; n = len(D)
q = D['q'].astype(np.float64); r = D['r'].astype(np.float64); legal = q >= 0; best = np.where(legal, q, -1).max(1)
OPT = legal & (q >= best[:, None] - 1e-6)
rel = (legal.sum(1) >= 2) & (OPT.sum(1) < legal.sum(1))
print(f'{f}: {n} states reached by exact play, reach mass {r.sum():.3f}; decision-relevant {rel.sum()} (mass {r[rel].sum():.3f})')
B = np.zeros((n, 16), np.int8)
for k, e in enumerate(ROW): B[:, k] = e
for p, c in enumerate(STUB):
    m = D['p'] == p; sub = B[m]; sub[:, c] = G; x = D['x'][m].astype(np.int64).copy()
    for i in [i for i in range(16) if i >= 4 and i != c]: sub[:, i] = x % G; x //= G
    B[m] = sub
LINES = {0: [[4*r_+c for c in range(4)] for r_ in range(4)], 1: [[4*r_+c for c in range(3, -1, -1)] for r_ in range(4)],
         2: [[4*r_+c for r_ in range(4)] for c in range(4)], 3: [[4*r_+c for r_ in range(3, -1, -1)] for c in range(4)]}
SL = np.zeros((16**4, 4), np.int8)
for v in range(16**4):
    t = [(v >> (4*i)) & 15 for i in range(4)]; t = [y for y in t if y]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: o.append(t[i]+1); i += 2
        else: o.append(t[i]); i += 1
    SL[v, :len(o)] = o
def move(B, d):
    A = np.empty_like(B)
    for l in LINES[d]:
        key = sum(B[:, l[j]].astype(np.int64) << (4*j) for j in range(4)); A[:, l] = SL[key]
    return A
ADJ = [(a, b) for a in range(16) for b in range(16) if a < b and ((b == a + 1 and a % 4 < 3) or b == a + 4)]
def feats(X):
    F = {}
    stubpos = np.full(len(X), -1)
    for c in STUB: stubpos[X[:, c] == G] = c       # a G on row 1 (two of them means the pair is made)
    rowok = np.all(X[:, :4] == np.array(ROW, np.int8), 1)
    nG = (X[:, 4:] >= G).sum(1)
    win = np.zeros(len(X), bool)
    for a, b in ADJ:
        win |= (X[:, a] == G) & (X[:, b] == G) & ((a == GC) | (b == GC)) & rowok
    F['win'] = win.astype(int)
    F['stay'] = (rowok & (nG == 1) & (stubpos >= 0)).astype(int) + 2 * win
    F['empties'] = (X == 0).sum(1)
    pr = np.zeros(len(X), int)
    for a, b in ADJ: pr += ((X[:, a] == X[:, b]) & (X[:, a] > 0)).astype(int)
    F['pairs'] = pr
    F['stub_near_goal'] = -np.abs(stubpos - GC)
    # largest free tile next to the stub
    nb = np.zeros(len(X), int)
    for c in STUB:
        m = stubpos == c
        for a in [c - 1, c + 1, c + 4]:
            if 0 <= a < 16 and (a == c + 4 or a // 4 == c // 4): nb[m] = np.maximum(nb[m], X[m, a] * (X[m, a] < G))
    F['next_to_stub'] = nb
    # snake chain from cell 6 leftwards along row 1 then row 2 right to left, descending from the cell next to the goal
    snake = [6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]
    ch = np.zeros(len(X), int); alive = np.ones(len(X), bool); prev = np.full(len(X), G)
    for c in snake:
        v = X[:, c].astype(int); ok = alive & (v > 0) & (v <= prev); ch += ok; prev = np.where(ok, v, prev); alive &= ok
    F['chain'] = ch
    F['row1_sum'] = sum(np.where(X[:, c] < G, 1 << X[:, c].astype(int), 0) * (X[:, c] > 0) for c in range(4, 8))
    F['bottom_empty'] = (X[:, 12:16] == 0).sum(1)
    mono = np.zeros(len(X), int)
    for r_ in range(1, 4):
        row = X[:, 4*r_:4*r_+4].astype(int); mono += np.all(np.diff(row, axis=1) >= 0, 1) + np.all(np.diff(row, axis=1) <= 0, 1)
    F['mono_rows'] = mono
    return F
A = [move(B, d) for d in range(4)]
FS = [feats(A[d]) for d in range(4)]
names = list(FS[0].keys())
FV = {k: np.stack([FS[d][k] for d in range(4)], 1).astype(float) for k in names}
ORDER = [2, 1, 0, 3]
def pick(keys):
    # lexicographic over keys (name, sign), then the order U,R,L,D; only legal moves
    cand = legal.copy()
    for k, sg in keys:
        sc = np.where(cand, sg * FV[k], -1e18); mx = sc.max(1); cand &= sc >= mx[:, None]
    pk = np.full(n, -1)
    for d in ORDER[::-1]: pk[cand[:, d]] = d
    return pk
def score(keys):
    pk = pick(keys); ok = OPT[np.arange(n), np.maximum(pk, 0)] & (pk >= 0)
    return (~ok).sum(), r[~ok].sum()
keys = []; cur = score(keys); print(f'order U,R,L,D alone: {cur[0]} exceptions, mass {cur[1]:.4f}')
cands = [(k, s) for k in names for s in (1, -1)]
while True:
    tr = [(score(keys + [c]), c) for c in cands if c[0] not in [k for k, _ in keys]]
    (ex, m), c = min(tr, key=lambda t: t[0][1])
    if m >= cur[1] - 1e-9: break
    keys.append(c); cur = (ex, m); print(f'  + {c[0]} ({"+" if c[1] > 0 else "-"}): {ex} exceptions ({100*ex/n:.2f}% of reached), mass {m:.4f}')
print('list:', keys)
