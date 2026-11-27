# rule plus exceptions on a solved scaled stage (minitail MINI_DUMP): decision-relevant states, reach, rule exceptions
# usage: compress.py DUMP G "row exps" "stub cells"     e.g. compress.py row1_g4.bin 4 8,7,6,5 7,6,5,4
import numpy as np, sys
f, G = sys.argv[1], int(sys.argv[2]); ROW = [int(x) for x in sys.argv[3].split(',')]; STUB = [int(x) for x in sys.argv[4].split(',')]
dt = np.dtype([('p', 'u1'), ('h', '<u2'), ('x', '<u4'), ('v', '<f4'), ('q', '<f4', (4,)), ('r', '<f4')])
D = np.fromfile(f, dt); n = len(D)
print(f'{f}: {n} states, reach mass {D["r"].sum():.4f}')
# boards: cells 0..3 the row, stub on STUB[p], free cells ascending, base-G digits of x
B = np.zeros((n, 16), np.int8)
for k, e in enumerate(ROW): B[:, k] = e
for p, c in enumerate(STUB):
    m = D['p'] == p; B[m, c] = G
    fr = [i for i in range(16) if i >= 4 and i != c]; x = D['x'][m].astype(np.int64).copy(); sub = B[m]
    for i in fr: sub[:, i] = x % G; x //= G
    B[m] = sub
# moves on lines (0 left, 1 right, 2 up, 3 down), as in mini
LINES = {0: [[4*r+c for c in range(4)] for r in range(4)], 1: [[4*r+c for c in range(3, -1, -1)] for r in range(4)],
         2: [[4*r+c for r in range(4)] for c in range(4)], 3: [[4*r+c for r in range(3, -1, -1)] for c in range(4)]}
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
        key = (B[:, l[0]].astype(np.int64) | B[:, l[1]].astype(np.int64) << 4 | B[:, l[2]].astype(np.int64) << 8 | B[:, l[3]].astype(np.int64) << 12)
        A[:, l] = SL[key]
    return A
q = D['q']; legal = q >= 0; best = np.where(legal, q, -1).max(1); r = D['r']; reach = r > 0
EPS = 1e-6
near = legal & (q >= best[:, None] - EPS); nnear = near.sum(1); nleg = legal.sum(1)
relevant = (nleg >= 2) & (nnear < nleg)          # the choice changes the exact value
print(f'states with a legal move: {(nleg>0).sum()}; reachable under exact play: {reach.sum()}')
print(f'decision-relevant (some legal move worse by more than {EPS}): {relevant.sum()} of all, {(relevant & reach).sum()} reachable, reach mass {r[relevant].sum():.4f}')
# what a rule can see: the afterstate, and whether it keeps the row and the stub on a row-1 cell
A = [move(B, d) for d in range(4)]
def keeps(Ad):
    row = np.all(Ad[:, :4] == np.array(ROW, np.int8), 1)
    stub = np.zeros(len(Ad), bool)
    for c in STUB: stub |= Ad[:, c] == G
    return row & stub
K = np.stack([keeps(A[d]) for d in range(4)], 1) & legal
emp = np.stack([(A[d] == 0).sum(1) for d in range(4)], 1)
def pairs(X):
    s = np.zeros(len(X), np.int16)
    for r_ in range(4):
        for c_ in range(3): a, b = X[:, 4*r_+c_], X[:, 4*r_+c_+1]; s += ((a == b) & (a > 0)).astype(np.int16)
    for r_ in range(3):
        for c_ in range(4): a, b = X[:, 4*r_+c_], X[:, 4*r_+c_+4]; s += ((a == b) & (a > 0)).astype(np.int16)
    return s
prs = np.stack([pairs(A[d]) for d in range(4)], 1)
ORDER = [2, 1, 0, 3]   # Up, Right, Left, Down
def rule_pick(score):
    pick = np.full(n, -1); bestsc = np.full(n, -1e9)
    for d in ORDER:
        sc = np.where(K[:, d], score[:, d], -1e9); better = sc > bestsc; pick[better] = d; bestsc[better] = sc[better]
    return pick
rules = {'order U,R,L,D': rule_pick(np.zeros((n, 4))), 'most empties': rule_pick(emp.astype(float)),
         'empties then pairs': rule_pick(emp * 16.0 + prs)}
for name, pick in rules.items():
    has = pick >= 0; qr = np.where(has, q[np.arange(n), np.maximum(pick, 0)], -1)
    exc = (nleg > 0) & (~has | (qr < best - EPS))
    print(f'rule {name:20s}: exceptions {exc.sum():9d} of all ({100*exc.mean():.2f}%), reachable {(exc & reach).sum():8d} '
          f'({100*(exc & reach).sum()/max(reach.sum(),1):.2f}% of reachable), reach mass on exceptions {r[exc].sum():.4f}, '
          f'compression of the reachable table {reach.sum()/max((exc & reach).sum(),1):.1f}x')
