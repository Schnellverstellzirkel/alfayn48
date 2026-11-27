# losing games of the rung-4 traces that die with a tile sum in [20480, 31744); checkpoints k moves before death
import numpy as np, glob, sys
rng = np.random.default_rng(11); sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
K = [1, 2, 4, 8, 16, 32, 64, 128, 256]; loss = []
for fi, f in enumerate(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a0, e0) in enumerate(zip(st, z)):
        g = d[a0:e0]; c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64)
        if c.max() >= 15 or c.max() < 14: continue
        B = g[0::2]; s = np.where(c[0::2] > 0, 1 << c[0::2], 0).sum(1)
        if 20480 <= s[-1] < 31744 and len(B) > 300: loss.append((fi, gi, B, s))
print(len(loss), 'losing games in the band')
pick = rng.choice(len(loss), 300, replace=False); rows = []
for p in sorted(pick):
    fi, gi, B, s = loss[p]; n = len(B)
    for k in K: rows.append((fi, gi, k, n - 1 - k, int(s[n - 1 - k]), int(s[-1]), int(B[n - 1 - k])))
R = 4; rows = np.array(rows, dtype=np.uint64); np.save(sys.argv[1] + '/cp.npy', rows)
np.repeat(rows[:, 6], R).astype('<u8').tofile(sys.argv[1] + '/cp_pool.bin'); print(len(rows), 'checkpoint boards')
