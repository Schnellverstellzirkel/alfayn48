# aftershocks (tech A 2026-11-24, STRATEGY round 3b idea 1): is the danger of a tight full-board visit clustered in time?
# Tight visit start: a board to move that is full, has a legal move and at most one merge, after a board that was not such.
# For each start in 16384..31743 (16384 on the board): moves since the previous tight-visit start in the same game, and whether
# the game is lost within the next 30 moves. Bands: 16384..28671 and 28672..31743.
import numpy as np, glob, sys, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(b):
    b = b.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
R = collections.defaultdict(lambda: [0, 0]); BK = [0, 5, 15, 40, 100, 300, 10**9]
for f in sorted(glob.glob(sys.argv[1])):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]; B = g[0::2]
        c = ((B[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
        won = c.max() >= 15; n = len(c)
        full = (c == 0).sum(1) == 0; P = pairs(c); legal = np.ones(n, bool); legal[-1] = won
        tight = full & legal & (P <= 1); start = np.flatnonzero(tight & ~np.r_[False, tight[:-1]])
        prev = None
        for t in start:
            if 16384 <= s[t] < 31744 and (c[t] == 14).any():
                band = 'A 16384-28671' if s[t] < 28672 else 'B 28672-31743'
                dt = 10**8 if prev is None else t - prev
                k = next(i for i in range(len(BK) - 1) if BK[i] <= dt < BK[i + 1]); lab = f'{BK[k]}+' if prev is not None else 'first'
                dead = (not won) and (n - 1 - t) <= 30
                for key in ((band, lab), (band, 'all')): R[key][0] += 1; R[key][1] += dead
            prev = t
for k in sorted(R): m, dd = R[k]; print(k, m, 'lost within 30 moves per 1000 starts %.2f' % (1000 * dd / max(m, 1)))
