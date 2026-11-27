"""mkpool.py OUT TRACE... (networks agent 2026-11-23, coordinator after Lean 9.79/9.80): restart boards for class-targeted
on-policy fine-tuning. A game is a class game if one of its boards to move is (a) a row-1 plug from tile sum 31744
(the max in a corner, the next two largest after it along an edge line in order, then a 2 or 4), (b) a full board
(no empty cell) from 31744, or (c) from 28672 with the max off every corner. From each class game, the first board
before the first class event at each tile sum 28672, 29184, ..., 31232 (so restarts begin well before the plug forms).
Prints the class counts."""
import sys, numpy as np
import os; MODE = os.environ.get("MODE", "all")
LINES = [(0,1,2,3),(3,2,1,0),(12,13,14,15),(15,14,13,12),(0,4,8,12),(12,8,4,0),(3,7,11,15),(15,11,7,3)]
CORN = (0, 3, 12, 15); LEV = list(range(28672, 31744, 512))
out = []; cnt = dict(games=0, cls=0, plug=0, full=0, off=0)
for f in sys.argv[2:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
    for s, e in zip(st, z):
        g = w[s:e:2]
        if len(g) == 0: continue
        cnt['games'] += 1
        ex = np.stack([((g >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
        ts = np.where(ex > 0, 1 << ex, 0).sum(1); mx = ex.max(1)
        srt = -np.sort(-ex, 1)
        corner = np.zeros(len(g), bool)
        for c in CORN: corner |= ex[:, c] == mx
        plug = np.zeros(len(g), bool)
        for L in LINES:
            plug |= (ex[:, L[0]] == srt[:, 0]) & (ex[:, L[1]] == srt[:, 1]) & (ex[:, L[2]] == srt[:, 2]) & ((ex[:, L[3]] == 1) | (ex[:, L[3]] == 2))
        plug &= ts >= 31744; full = ((ex > 0).all(1)) & (ts >= 31744); off = (~corner) & (ts >= 28672) & (mx < 15)
        ev = plug if MODE == "plug" else (plug | full | off)
        if not ev.any(): continue
        t0 = np.flatnonzero(ev)[0]; cnt['cls'] += 1; cnt['plug'] += plug.any(); cnt['full'] += full.any(); cnt['off'] += off.any()
        for l in LEV:
            i = np.flatnonzero((ts[:t0] >= l) & (ts[:t0] < 31744))
            if len(i): out.append(g[i[0]])
np.array(out, dtype=np.uint64).tofile(sys.argv[1]); print(cnt, "|", len(out), "restart boards to", sys.argv[1])
