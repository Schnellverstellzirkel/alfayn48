# our boards at the first tile sum >= 32512 after 31744 (no 32768 yet, sum <= 32790), with the game's outcome
import numpy as np, glob
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); out = []; won = []
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
        alt = s[0] == s[1]; G = g[0::2] if alt else g; B = c[0::2] if alt else c; sb = s[0::2] if alt else s
        k = np.flatnonzero((sb >= 32512) & (sb <= 32790) & (B.max(1) < 15))
        if len(k): out.append(G[k[0]]); won.append(B.max() >= 15)
np.array(out, '<u8').tofile('/mnt/steamlibrary/g2048math/pools/our32512.bin'); np.array(won, np.int8).tofile('/mnt/steamlibrary/g2048math/pools/our32512.won')
print(len(out), 'boards, games won', np.mean(won))
