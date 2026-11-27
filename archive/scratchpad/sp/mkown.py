"""mkown.py SUM OUT TRACE... (networks agent 2026-11-23): our own arrival pool, the first board to move of each game at tile sum SUM or more."""
import sys, numpy as np
S = int(sys.argv[1]); out = []
for f in sys.argv[3:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
    for s, e in zip(st, z):
        g = w[s:e:2]
        if len(g) == 0: continue
        ex = np.stack([((g >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
        ts = np.where(ex > 0, 1 << ex, 0).sum(1); i = np.flatnonzero(ts >= S)
        if len(i) and ex[i[0]].max() < 15: out.append(g[i[0]])
np.array(out, np.uint64).tofile(sys.argv[2]); print(S, len(out), "boards")
