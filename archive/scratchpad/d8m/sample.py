# our boards in tile sum 20480 to 31743 (16384 on the board): class F1 = full board with one merge available,
# class FI = a board whose played move leaves exactly 1 empty cell (the move into the fill). One sample per game and
# class at most every 40 moves, then a random subset.
import numpy as np, glob, sys
rng = np.random.default_rng(5)
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
rows = {'F1': [], 'FI': []}
for fi, f in enumerate(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a0, e0) in enumerate(zip(st, z)):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); n = len(g) // 2
        B = c[0:2 * n:2]; A = c[1:2 * n:2]; s = np.where(B > 0, 1 << B, 0).sum(1)
        band = (s >= 20480) & (s < 31744) & (B.max(1) == 14)
        eB = (B == 0).sum(1); eA = (A == 0).sum(1); P = pairs(B)
        for cl, m in (('F1', band & (eB == 0) & (P == 1)), ('FI', band & (eA == 1) & (eB >= 1))):
            last = -99
            for t in np.flatnonzero(m):
                if t - last < 40: continue
                last = t; rows[cl].append((fi, gi, int(t), int(s[t]), int(g[2 * t]), int(g[2 * t + 1])))
for cl in rows:
    r = rows[cl]; idx = rng.choice(len(r), size=min(2500, len(r)), replace=False); r = [r[i] for i in sorted(idx)]
    np.save(f'{sys.argv[1]}/{cl}.npy', np.array(r, dtype=np.uint64))
    open(f'{sys.argv[1]}/{cl}.hex', 'w').write(''.join('%016x\n' % x[4] for x in r))
    print(cl, len(rows[cl]), 'candidates,', len(r), 'kept')
