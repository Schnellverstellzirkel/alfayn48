"""mkpool.py OUT TRACE...: start boards for forced games (networks agent 2026-11-23): from each d8 game, the first board to move
at tile sum 1024, 2048, 4096, 8192 and 12288 or more (below 16384), as raw little-endian u64 (the --pool format)."""
import sys, numpy as np
L = [1024, 2048, 4096, 8192, 12288]; out = []
for f in sys.argv[2:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
    for s, e in zip(st, z):
        g = w[s:e:2]
        if len(g) == 0: continue
        ex = np.stack([((g >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
        ts = np.where(ex > 0, 1 << ex, 0).sum(1)
        for l in L:
            i = np.flatnonzero((ts >= l) & (ts < 16384))
            if len(i): out.append(g[i[0]])
np.array(out, dtype=np.uint64).tofile(sys.argv[1]); print(len(out), "boards to", sys.argv[1])
