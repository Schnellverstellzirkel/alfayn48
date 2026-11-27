# per band: boards to move by empty cells (0, 1, 2), deaths by the empty cells of the last board that had a move, visit lengths
import numpy as np, glob, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    cnt = collections.Counter(); dth = collections.Counter(); vl = collections.defaultdict(list); games = collections.Counter()
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s; mx = B.max(1)
            if mx.max() < 14: continue
            won = mx.max() >= 15; e = (B == 0).sum(1)
            band = np.where((sb >= 30720) & (sb < 31744), 1, np.where((sb >= 20480) & (sb < 30720), 0, -1)) * (mx == 14) + (mx != 14) * -1
            for bd in (0, 1):
                if (band == bd).any(): games[bd] += 1
            last = len(B) - 1 if won else len(B) - 2
            for t in range(last + 1):
                if band[t] >= 0: cnt[(band[t], min(e[t], 3))] += 1
            if not won and band[-1] >= 0: dth[(band[-1], min(e[-2], 3))] += 1
            full = e == 0; t = 0
            while t <= last:
                if full[t] and band[t] >= 0:
                    t2 = t
                    while t2 + 1 <= last and full[t2 + 1]: t2 += 1
                    vl[band[t]].append(t2 - t + 1); t = t2 + 1
                else: t += 1
    for bd, nm in ((0, '20480-30719'), (1, '30720-31743')):
        G = games[bd]
        print(f"{name:4s} {nm}: games {G}, visit length mean {np.mean(vl[bd]):.2f}, share of visits of 1 board {np.mean(np.array(vl[bd]) == 1):.3f}")
        for k in range(4):
            n = cnt[(bd, k)]; dd = dth[(bd, k)]
            print(f"      boards with {k if k < 3 else '3+'} empty: {n/G:8.1f} per game | deaths whose last board had this many empty: {dd:4d} ({1000*dd/max(n,1):.3f} per 1000 such boards)")
