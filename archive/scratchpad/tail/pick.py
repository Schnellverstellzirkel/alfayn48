# window entry of the 2048 build: first board to move with the 16384, 8192 and 4096 on it, no 2048, and the small sum (tiles below 2048) at 1984 or more
import numpy as np, glob, sys
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); rng = np.random.default_rng(4)
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tail/'
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    V = []
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64)
            s = np.where(c > 0, 1 << c, 0).sum(1)
            Bw = g[0::2] if s[0] == s[1] else g; B = c[0::2] if s[0] == s[1] else c
            if B.max() < 14: continue
            won = int(B.max() >= 15)
            has = lambda x: (B == x).any(1)
            small = np.where((B > 0) & (B < 11), 1 << B, 0).sum(1)
            ok = has(14) & has(13) & has(12) & ~has(11) & (small >= 1984)
            ix = np.flatnonzero(ok)
            if len(ix) == 0: continue
            t = ix[0]
            # did this game make the 2048 afterwards (a board with 16384 8192 4096 2048 or more, or any later 2048)?
            made = int((B[t:] >= 11).sum(1).max() > 3 or won)
            V.append((int(Bw[t]), won, made, len(B) - t))
    V = np.array(V, dtype=np.uint64); np.save(D + name + '_meta.npy', V)
    V[:, 0].astype('<u8').tofile(D + name + '_pool.bin')
    print(name, len(V), 'window entries; made the 2048 after it', V[:, 2].astype(float).mean(), 'won', V[:, 1].astype(float).mean())
