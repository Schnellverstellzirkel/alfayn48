"""mk.py T OUTDIR TRACE... (networks agent 2026-11-23, STRATEGY round 2 idea 8, coordinator's second build): for each game, the segment from
its first board to move with tile sum 30720 or more, written twice: plain (seg_*.bin) and with every tile from 2^T to 16384 recoded as 14,
one anonymous big tile (anonT_*.bin; a 32768 stays 15 so a won game is still seen as won). Same games, same boards, two representations."""
import sys, numpy as np, os
T = int(sys.argv[1]); od = sys.argv[2]
for f in sys.argv[3:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1] + 1])
    plain = []; anon = []
    for s, e in zip(st, z):
        g = w[s:e]
        if len(g) == 0: continue
        ex = np.stack([((g >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
        ts = np.where(ex > 0, 1 << ex, 0).sum(1)
        idx = np.flatnonzero((ts >= 30720) & (np.arange(len(g)) % 2 == 0))
        if len(idx) == 0: continue
        seg = g[idx[0]:]; exs = ex[idx[0]:].copy()
        plain.append(seg); plain.append(np.zeros(1, np.uint64))
        exs[(exs >= T) & (exs <= 14)] = 14
        a = np.zeros(len(seg), np.uint64)
        for i in range(16): a |= exs[:, i].astype(np.uint64) << np.uint64(4 * i)
        a[-1] = seg[-1]   # the last board keeps its real cells, so a dead board stays dead and the outcome is the game's own
        anon.append(a); anon.append(np.zeros(1, np.uint64))
    b = os.path.basename(f)
    np.concatenate(plain).tofile(f"{od}/seg_{b}"); np.concatenate(anon).tofile(f"{od}/anon{T}_{b}")
    print(b, len(plain) // 2, "games")
