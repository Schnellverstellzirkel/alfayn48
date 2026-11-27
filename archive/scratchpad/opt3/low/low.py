# data agent 2026-11-27 13:30 (coordinator 13:00, part 2): the 32640 entries under sq8y V 0.70. Shapes on the order-rule features
# (THEORY 11.28), the chain, the cells of the 2048 and the 1024, who played the 4 moves into the entry, and the last decision board.
import numpy as np, sys, collections
S = sys.argv[1]; TOP = 0.8944; REACH = 0.876
P = {}
for l in open(f'{S}/chain/sq8y_probe_vals.txt'):
    p = l.split(); P[int(p[0], 16)] = float(p[1])
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def sym(b, s):  # the 8 turns of a 4x4 board, cell (r, c)
    c = cells(b); o = 0
    for r in range(4):
        for k in range(4):
            rr, kk = (r, k)
            if s & 4: rr, kk = kk, rr
            if s & 1: kk = 3 - kk
            if s & 2: rr = 3 - rr
            o |= c[4 * rr + kk] << (4 * (4 * r + k))
    return o
def norm(b):  # turn so the largest tile is in cell 0, the second largest in cell 1 if it can be, else in cell 4 turned to 1 where possible
    best = None
    for s in range(8):
        x = sym(b, s); c = cells(x); m = max(c)
        key = (c[0] == m, c[1] == sorted(c)[-2], -s)
        if best is None or key > best[0]: best = (key, x)
    return best[1]
def nonmono(b):
    c = cells(b); n = 0
    for k in range(8):
        line = [c[4 * k + j] if k < 4 else c[4 * j + (k - 4)] for j in range(4)]; line = [v for v in line if v]
        inc = any(line[i + 1] > line[i] for i in range(len(line) - 1)); dec = any(line[i + 1] < line[i] for i in range(len(line) - 1)); n += inc and dec
    return n
def whole(b): return any((lambda c: c[0] == 14 and c[1] == 13 and c[2] == 12 and c[3] == 11)(cells(sym(b, s))) for s in range(8))
def pos(x, v): c = cells(x); return [i for i in range(16) if c[i] == v]
NM = ['sq8y', 'uni8q', 'st11k', 'uni6x', 'st13c', 'st12i', 'none']
rows = []
for l in open(f'{S}/low/arr32640.txt'):
    p = l.split(); g, won, e, ent = int(p[0]), int(p[1]), int(p[2]), int(p[3], 16); prev = []
    for j in range(4):
        q = p[4 + 5 * j: 9 + 5 * j]; prev.append((int(q[0], 16), int(q[1]), int(q[2]), int(q[3]), int(q[4])))
    rows.append((g, won, ent, prev))
v = np.array([P.get(r[2], np.nan) for r in rows]); won = np.array([r[1] for r in rows])
print(f'{len(rows)} games reach 32640; {np.isnan(v).sum()} entries without a sq8y value; mean V {np.nanmean(v):.4f}, real win {won.mean():.4f}')
ok = ~np.isnan(v); N = ok.sum(); low = ok & (v < 0.70)
print(f'entries under V 0.70: {low.sum()} ({low.sum() / N:.3f}), mean V {v[low].mean():.4f}, real win {won[low].mean():.4f}; deficit to the top band {100 * (TOP - v[low]).sum() / N:.2f} points of the 32640 win, {100 * REACH * (TOP - v[low]).sum() / N:.2f} a game')
print(f'for comparison, entries at V 0.88 and more: real win {won[ok & (v >= 0.88)].mean():.4f}')
# shapes
def desc(b):
    x = norm(b); c = cells(x); e = sum(1 for t in c if t == 0)
    return dict(empty=min(e, 4), corner=int(max(c) in (c[0], c[3], c[12], c[15])), nonmono=min(nonmono(x), 3), whole=int(whole(b)),
                p2048=tuple(pos(x, 11)), p1024=tuple(pos(x, 10)), p8192=tuple(pos(x, 13)), p4096=tuple(pos(x, 12)), n2048=c.count(11), n1024=c.count(10), n512=c.count(9), n256=c.count(8), hexn=f'{x:016x}')
D = [desc(r[2]) for r in rows]
def share(mask): return 100 * (TOP - v[mask]).clip(min=0).sum() / N
def tab(name, key):
    print(f'-- {name}: class, entries under 0.70 (share of them), their mean V, real win, points of the 32640 win; the same class over all entries: count, mean V')
    cnt = collections.Counter(key(D[i]) for i in np.where(low)[0])
    for k, n in cnt.most_common(12):
        m = low & np.array([key(d) == k for d in D]); a = ok & np.array([key(d) == k for d in D])
        print(f'   {str(k):28s} {n:5d} ({n / low.sum():.3f})  V {v[m].mean():.3f}  win {won[m].mean():.3f}  {share(m):.2f} pts | all {a.sum():6d}, V {v[a].mean():.3f}')
tab('top row whole (Lean 11.31)', lambda d: d['whole'])
tab('order features (empty capped 4, corner, non-monotone lines capped 3)', lambda d: (d['empty'], d['corner'], d['nonmono']))
tab('largest in corner and 8192 beside it (turned board: 8192 cell)', lambda d: (d['corner'], d['p8192']))
tab('cells of the 4096, 2048 and 1024 on the turned board (16384 in cell 0)', lambda d: (d['p4096'], d['p2048'], d['p1024']))
tab('chain counts (2048s, 1024s, 512s, 256s)', lambda d: (d['n2048'], d['n1024'], d['n512'], d['n256']))
# who played the 4 moves into the entry
print('-- who played the 4 moves into the entry (first live table that advises; none = frames, envelope or search): under 0.70 against 0.88 and more')
hi = ok & (v >= 0.88)
for j in range(4):
    for lab, m in (('low', low), ('top', hi)):
        c = collections.Counter(NM[rows[i][3][j][2]] if rows[i][3][j][1] != 9 else 'nomove' for i in np.where(m)[0]); n = m.sum()
        print(f'   move {j + 1} back, {lab}: ' + ', '.join(f'{k} {c[k] / n:.3f}' for k in NM + ['nomove'] if c[k]))
# off-advice moves and forced moves at the last move
for lab, m in (('low', low), ('top', hi)):
    idx = np.where(m)[0]; forced = sum(bin(rows[i][3][0][4]).count('1') == 1 for i in idx)
    off = sum(rows[i][3][0][3] != 16 and not (rows[i][3][0][3] >> rows[i][3][0][1]) & 1 for i in idx)
    print(f'   last move, {lab}: forced (one legal move) {forced / len(idx):.3f}, played outside its table\'s advice {off / len(idx):.3f}')
# last decision board: the latest of the 4 boards with two or more legal moves
dec = []
for i in np.where(low)[0]:
    for j in range(4):
        b, pd, sr, ad, lg = rows[i][3][j]
        if pd != 9 and bin(lg).count('1') >= 2: dec.append((i, j, b, pd)); break
print(f'last decisions found for {len(dec)} of {low.sum()} low entries; moves back: {collections.Counter(d[1] + 1 for d in dec)}')
def ts(b): return sum(1 << t for t in cells(b) if t)
print('   their tile sums:', collections.Counter(ts(d[2]) for d in dec).most_common(8))
with open(f'{S}/low/dec.txt', 'w') as f:
    for i, j, b, pd in dec: f.write(f'{b:016x} {rows[i][0]} {j + 1} {pd}\n')
np.save(f'{S}/low/lowidx.npy', np.where(low)[0])
