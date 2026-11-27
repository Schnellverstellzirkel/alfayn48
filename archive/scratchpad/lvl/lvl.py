# networks agent 2026-11-26: the level of exit values. In the 12,000 base games (live conf, seeds 1 to 3), for each squeeze table: the games
# that enter the table's window and then make the stage tile 2^E (the first board with more tiles of 2^E or more than at the window entry,
# bandcal2's rule). Path: "in list" when the move that made it was played from a board the table advises (a played class-3 record in
# archcal's .rec), "exit" otherwise (the game had left the list). W = the game's own 32768 win. R = W(exit) / W(in list) at the same
# 256-band of the tile sum where the stage tile was made. Correction 18:10: class 3 is the table's terminal (the target or the doubled rule),
# reached before the stage tile itself; in list = the game played into a class-3 afterstate, exit = it made the stage tile without.
import sys, numpy as np, collections
C = '/mnt/steamlibrary/g2048math/u6log/cal'; TR = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{}'
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
TABS = [('st11k', 28928, 30847, 11), ('st12i', 26880, 28799, 12), ('st13c', 23552, 24703, 13)]
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
def turns(p):
    out = []
    for t in range(8):
        q = 0
        for i in range(16):
            e = (p >> (4 * i)) & 15; r, c = divmod(i, 4)
            if t & 4: r, c = c, r
            if t & 1: c = 3 - c
            if t & 2: r = 3 - r
            q |= e << (4 * (4 * r + c))
        out.append((sum(15 << (4 * i) for i in range(16) if (q >> (4 * i)) & 15), q))
    return out
HOME = {'st11k': turns(0xbcde), 'st12i': turns(0xcde), 'st13c': turns(0xde)}
REC = {}
for name, lo, hi, E in TABS:
    r = np.fromfile(f'{C}/x19x_{name}.rec', dtype=dt); r = r[r['pl'] == 1]
    st = set(r['g'][r['c'] == 3].tolist()); anyp = None   # games that played into the table's terminal (class 3: the target or the doubled rule)
    ex = collections.defaultdict(list)
    for g, s in zip(r['g'][r['c'] == 1].tolist(), r['s'][r['c'] == 1].tolist()): ex[g].append(s)
    REC[name] = (st, anyp, ex); print(name, len(r), 'played records,', len(st), 'played class-3', flush=True)
rows = []
for seed in (1, 2, 3):
    d = np.fromfile(TR.format(seed) + '.tr', '<u8'); z = np.flatnonzero(d == 0); s0 = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(TR.format(seed) + '.out')]
    for gi in range(len(z)):
        B = d[s0[gi]:z[gi]:2]; X = d[s0[gi] + 1:z[gi]:2]; c = ((B[:, None] >> SH) & np.uint64(15)).astype(np.int8)
        T = np.where(c > 0, np.left_shift(1, c.astype(np.int64)), 0).sum(1); g = (seed - 1) * 4000 + gi
        for name, lo, hi, E in TABS:
            en = np.flatnonzero(T >= lo)
            if len(en) == 0 or T[en[0]] > hi: continue
            i0 = en[0]; cnt = (c >= E).sum(1); up = np.flatnonzero(cnt[i0:] > cnt[i0])
            if len(up) == 0: continue
            j = i0 + up[0]; x = int(X[j - 1]); st, anyp, ex = REC[name]
            path = 1 if g in st else 0   # 1: the game reached the table's terminal through the list, 0: it made the stage without it (after an exit)
            b = int(B[j]); home = int(any(b & m == q for m, q in HOME[name])); le = max([s for s in ex.get(g, []) if s < T[j]], default=0)
            rows.append((name, g, path, int(T[j]), home, int(won[gi]), le))
    del d; print('seed', seed, 'done', len(rows), flush=True)
open(sys.argv[1], 'w').write(''.join(' '.join(map(str, r)) + '\n' for r in rows))
