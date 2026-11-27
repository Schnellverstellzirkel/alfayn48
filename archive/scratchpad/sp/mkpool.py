"""mkpool.py OUTSPLIT OUTBACK TRACE... (networks agent 2026-11-23, round 2 ideas 6 and 14): start boards for 4-ply on-policy data.
OUTSPLIT: from every game, its first board to move at tile sum 28672 or more (importance splitting: each is replayed with fresh spawns).
OUTBACK: from every lost game, the boards 10, 30 and 100 moves before its last board (backplay from our own deaths), when they have a 16384."""
import sys, numpy as np
sp, bk = [], []
for f in sys.argv[3:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
    for s, e in zip(st, z):
        g = w[s:e:2]
        if len(g) == 0: continue
        ex = np.stack([((g >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
        ts = np.where(ex > 0, 1 << ex, 0).sum(1); mx = ex.max(1)
        i = np.flatnonzero(ts >= 28672)
        if len(i) and mx[i[0]] < 15: sp.append(g[i[0]])
        if mx[-1] < 15:
            for k in (10, 30, 100):
                j = len(g) - 1 - k
                if j >= 0 and mx[j] == 14: bk.append(g[j])
np.array(sp, np.uint64).tofile(sys.argv[1]); np.array(bk, np.uint64).tofile(sys.argv[2]); print(len(sp), "split boards,", len(bk), "backplay boards")
