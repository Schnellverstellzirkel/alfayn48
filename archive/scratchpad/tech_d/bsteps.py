# techniques agent D, 2026-11-20 (second run): the 2048 and 1024 build steps after the 4096 (tile sums about 28672 to 31743).
# Step A = build of the 2048: 16384, 8192, 4096 present once each and the 2048 count != 1.
# Step B = build of the 1024: 16384 .. 2048 present once each and the 1024 count != 1.
# Every board to move of each step gets plain board features in the canonical frame (16384 at cell 0, row along the top).
# Out: steps.npz (one row per board of a step) and a text summary on stdout.
import sys, numpy as np
src, out = sys.argv[1], sys.argv[2]
d = np.fromfile(src, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.concatenate(([0], z[:-1] + 1))
if len(sys.argv) > 3: z = z[:int(sys.argv[3])]; st = st[:int(sys.argv[3])]
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
def dec(a): return ((a[:, None] >> SH[None, :]) & np.uint64(15)).astype(np.int8)
def perm(o):
    P = []
    for i in range(16):
        r, k = divmod(i, 4)
        if o & 4: r, k = k, r
        if o & 2: r = 3 - r
        if o & 1: k = 3 - k
        P.append(r * 4 + k)
    return np.array(P)
PS = [perm(o) for o in range(8)]
NB = [[x for x in ((i - 4) if i >= 4 else -1, (i + 4) if i < 12 else -1, (i - 1) if i % 4 else -1, (i + 1) if i % 4 < 3 else -1) if x >= 0] for i in range(16)]
def slide(v):
    t = [e for e in v if e]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
LN = [[r * 4 + k for k in range(4)] for r in range(4)]
IDX = [LN, [l[::-1] for l in LN], [[k * 4 + r for k in range(4)] for r in range(4)], [[k * 4 + r for k in range(4)][::-1] for r in range(4)]]
def mv(c, dd):
    y = [0] * 16
    for idx in IDX[dd]:
        o = slide([c[i] for i in idx])
        for k, i in enumerate(idx): y[i] = o[k]
    return y
def canon(c):
    # symmetry with the lexicographically largest (cell 0, 1, 2, ..., 15): largest tile in cell 0, chain along the top row
    best = None
    for P in PS:
        cc = [c[P[i]] for i in range(16)]
        if best is None or cc > best[0]: best = (cc, P)
    return best
def feeder(cc, start, loose):
    # longest path of strictly decreasing loose tiles through adjacent cells, starting at `start` (0 if the cell is empty)
    if cc[start] == 0: return 0, 0
    bestn, bests = 1, cc[start]
    stack = [(start, 1, 1 << cc[start], {start})]
    while stack:
        i, n, s, seen = stack.pop()
        if n > bestn or (n == bestn and s > bests): bestn, bests = n, s
        for j in NB[i]:
            if j in seen or not loose[j] or cc[j] == 0 or cc[j] >= cc[i]: continue
            stack.append((j, n + 1, s + (1 << cc[j]), seen | {j}))
    return bestn, bests
COLS = ['g', 'step', 't', 'tin', 'n', 'died', 'won', 'sum', 'emp', 'inform', 'L1', 'L1cell', 'L2', 'bcell', 'flen', 'fsum', 'r23n', 'r23max',
        'r23sum', 'r23ge64', 'r2full', 'r1full', 'strand', 'strand01', 'strandsum', 'nloose', 'excess', 'legal', 'keep', 'brk', 'spawncell', 'r1max', 'r1n']
rows = []; nlost = 0
for gi, (a, e) in enumerate(zip(st, z)):
    g = d[a:e]; bs = g[0:-1:2]; xs = g[1:-1:2]; last = g[-1]
    cl = dec(np.array([last]))[0]; won = int(cl.max() >= 15)
    C = dec(bs); m = C.max(1)
    cnt = {r: (C == r).sum(1) for r in (10, 11, 12, 13, 14)}
    base = (m == 14) & (cnt[14] == 1) & (cnt[13] == 1) & (cnt[12] == 1)
    A = base & (cnt[11] != 1); B = base & (cnt[11] == 1) & (cnt[10] != 1)
    # the last board (terminal) belongs to the step if the game died in it
    Cl = cl; bl = (Cl.max() == 14) and all((Cl == r).sum() == 1 for r in (12, 13, 14))
    dieA = (not won) and bl and (Cl == 11).sum() != 1; dieB = (not won) and bl and (Cl == 11).sum() == 1 and (Cl == 10).sum() != 1
    for sname, M, die, bc, tgt in (('A', A, dieA, 3, 11), ('B', B, dieB, 4, 10)):
        j = np.flatnonzero(M)
        if not len(j): continue
        # the first run of the step (gaps up to 3 boards merged); a later run is the cascade, not this step
        cut = np.flatnonzero(np.diff(j) > 4); j0 = j[0]; j1 = j[cut[0]] if len(cut) else j[-1]
        die = die and j1 == len(bs) - 1
        n = j1 - j0 + 1 + (1 if die else 0)
        idx = list(range(j0, j1 + 1)) + ([None] if die else [])
        for k, t in enumerate(idx):
            b = last if t is None else bs[t]
            c = [(int(b) >> (4 * i)) & 15 for i in range(16)]
            cc, P = canon(c)
            chain = [14, 13, 12] + ([11] if sname == 'B' else [])
            inform = int(cc[:len(chain)] == chain)
            chcells = set(range(len(chain))) if inform else {i for i in range(16) if cc[i] in chain}
            loose = [i not in chcells for i in range(16)]
            lv = sorted([cc[i] for i in range(16) if loose[i] and cc[i]], reverse=True) + [0, 0]
            L1 = lv[0]; L1cell = max((i for i in range(16) if loose[i] and cc[i] == L1), key=lambda i: -i) if L1 else -1
            # build cell content: 0 empty, 1 the largest loose tile, 2 a smaller tile
            bcv = cc[bc]; bcell = 0 if bcv == 0 else (1 if bcv == L1 else 2)
            flen, fsum = feeder(cc, bc, loose)
            r23 = cc[8:16]; r23n = sum(1 for v in r23 if v); r23max = max(r23); r23sum = sum(1 << v for v in r23 if v); r23ge64 = sum(1 for v in r23 if v >= 6)
            r1 = cc[4:8]
            strand = [i for i in range(16) if loose[i] and cc[i] and all(cc[j] > cc[i] for j in NB[i])]
            s = sum(1 << v for v in c if v); ls = sum(1 << cc[i] for i in range(16) if loose[i] and cc[i])
            nloose = sum(1 for i in range(16) if loose[i] and cc[i])
            legal = keep = 0; brk = -1
            alts = [mv(c, dd) for dd in range(4)]
            chc_raw = [i for i in range(16) if c[i] in chain]
            for w in alts:
                if w == c: continue
                legal += 1
                if not any(w[i] != c[i] and not (w[i] > c[i]) for i in chc_raw): keep += 1
            if t is not None:
                y = [(int(xs[t]) >> (4 * i)) & 15 for i in range(16)]
                brk = int(any(y[i] != c[i] and not (y[i] > c[i]) for i in chc_raw))
            # spawn cell of the tile that arrived on this board (canonical frame), -1 for the first
            sp = -1
            if t is not None and t > 0:
                yp = [(int(xs[t - 1]) >> (4 * i)) & 15 for i in range(16)]
                q = [i for i in range(16) if yp[i] == 0 and c[i] != 0]
                if q: sp = int(np.flatnonzero(P == q[0])[0])
            rows.append((gi, 0 if sname == 'A' else 1, -1 if t is None else t, k, n, int(die), won, s, cc.count(0), inform, L1, L1cell, lv[1], bcell, flen, fsum,
                         r23n, r23max, r23sum, r23ge64, int(all(r1)), int(all(cc[0:4])), len(strand), sum(1 for i in strand if i < 8),
                         sum(1 << cc[i] for i in strand), nloose, nloose - bin(ls).count('1'), legal, keep, brk, sp, max(r1), sum(1 for v in r1 if v)))
    if gi % 100 == 0: print(gi, len(rows), flush=True)
R = np.array(rows, dtype=np.int64)
np.savez(out, **{k: R[:, i] for i, k in enumerate(COLS)})
print('saved', out, R.shape)
