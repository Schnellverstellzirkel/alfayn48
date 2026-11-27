# 31744 arrival boards (first board with 1024..16384 all present, no 32768) as u64 pools, ours and d8, with the win flag
import numpy as np, glob, sys
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    out = []; won = []
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int8); s = np.where(c > 0, 1 << c.astype(np.int64), 0).sum(1)
            alt = s[0] == s[1]; G = g[0::2] if alt else g; B = c[0::2] if alt else c
            ok = np.all([(B == k).any(1) for k in range(10, 15)], axis=0) & (B.max(1) < 15); i0 = np.flatnonzero(ok)
            if len(i0): out.append(G[i0[0]]); won.append(B.max() >= 15)
    np.array(out, '<u8').tofile(f'/mnt/steamlibrary/g2048math/pools/arr31744_{name}.bin'); np.array(won, np.int8).tofile(f'/mnt/steamlibrary/g2048math/pools/arr31744_{name}.won')
    print(name, len(out), 'boards, won', np.mean(won))
