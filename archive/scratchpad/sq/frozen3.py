import numpy as np, glob, collections, sys
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); nf = int(sys.argv[1])
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    R = {True: [0, 0, 0, 0], False: [0, 0, 0, 0]}  # games, moves, row shifts, 1024 shifts
    byk = collections.defaultdict(lambda: [0, 0])
    for f in sorted(glob.glob(pat))[:nf]:
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c
            ok = np.all([(B == k).any(1) for k in range(10, 15)], axis=0) & (B.max(1) < 15); i0 = np.flatnonzero(ok)
            if len(i0) == 0: continue
            won = bool(B.max() >= 15); end = np.flatnonzero(B.max(1) >= 15); j1 = end[0] if len(end) else len(B)
            S = B[i0[0]:j1]
            uni = np.all([(S == k).sum(1) == 1 for k in range(11, 15)], axis=0); P = np.stack([np.argmax(S == k, 1) for k in range(11, 15)], 1)
            row = int((uni[1:] & uni[:-1] & np.any(P[1:] != P[:-1], 1)).sum())
            u10 = (S == 10).sum(1) == 1; P10 = np.argmax(S == 10, 1); t = int((u10[1:] & u10[:-1] & (P10[1:] != P10[:-1])).sum())
            r = R[won]; r[0] += 1; r[1] += len(S) - 1; r[2] += row; r[3] += t
            q = byk[min(row, 3)]; q[0] += 1; q[1] += won
    for w in (True, False):
        r = R[w]; print(f'{name} {"won " if w else "lost"} games {r[0]:5d}: moves {r[1]/r[0]:6.0f} per game, row shifts per 1,000 moves {1000*r[2]/r[1]:5.2f}, 1024 shifts per 1,000 moves {1000*r[3]/r[1]:5.2f}')
    print(f'  win by row shifts in the game:', ', '.join(f'{k}: {byk[k][1]/byk[k][0]*100:.1f}% of {byk[k][0]}' for k in range(4) if byk[k][0]))
