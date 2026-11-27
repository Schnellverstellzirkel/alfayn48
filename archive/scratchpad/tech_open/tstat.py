import numpy as np, sys
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad')
import mx_cmp2 as X
POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64); SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
BLK = [(0, (0, 1, 4, 5)), (3, (3, 2, 7, 6)), (12, (12, 13, 8, 9)), (15, (15, 14, 11, 10))]
for name in ('blkopen5', 'blkforce'):
    ends = []; nb = 0; nk = 0; games = 0; won = 0
    for c in (0, 1):
        d = np.fromfile(f'/mnt/steamlibrary/g2048math/traces/{name}_c{c}.bin', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a, e in zip(st, z):
            g = d[a:e]; x = g[1::2]; C = ((x[:, None] >> SH) & np.uint64(15)).astype(np.int8); m = C.max(1); top = np.sort(C, 1)[:, -4:]
            K = np.zeros(len(C), bool)
            for k, v in BLK: K |= (C[:, k] == m) & (np.sort(C[:, list(v)], 1) == top).all(1)
            nb += len(C); nk += K.sum(); games += 1; last = np.array([(int(g[-1]) >> (4 * i)) & 15 for i in range(16)]); won += last.max() >= 15; ends.append(POW[last].sum())
    ends = np.array(ends); q = np.percentile(ends, [10, 50, 90])
    print(f"{name}: {games} games, won {won} | tile sum at the end p10 {q[0]:.0f} median {q[1]:.0f} p90 {q[2]:.0f} | afterstates {nb:,}, with the block {nk:,} ({100*nk/nb:.1f}%)")
