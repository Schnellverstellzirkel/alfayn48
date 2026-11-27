# Lean agent 2026-11-23: losses = fill visits x hazard per visit, by band of tile sum, from traces.
# A visit starts at a board to move that is full (no empty cell) and still has a legal move, after a board to move that was not
# full. Tight visit: the same with at most one merge on the board. A death is the end of a lost game (no 32768).
# Band of a visit or death = tile sum of its board, bins of 2048 from 16384. Exposure = games whose 16384 is on the board when the
# band starts (they reach the band's lower tile sum with a 16384).
import numpy as np, glob, sys, collections
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
BANDS = [16384, 18432, 20480, 22528, 24576, 26624, 28672, 30720, 31744]; NB = len(BANDS)
expo = collections.Counter(); vis = collections.Counter(); vist = collections.Counter(); dead = collections.Counter()
dvis = collections.Counter(); dvist = collections.Counter(); moves = collections.Counter(); ngames = 0; nwin = 0
for f in sorted(sum([glob.glob(p) for p in sys.argv[1:]], [])):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
        B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
        mx = B.max(1)
        if mx.max() < 14: continue
        ngames += 1; won = mx.max() >= 15; nwin += won
        i14 = np.argmax(mx >= 14)
        for lo in BANDS:
            if (sb[i14:] >= lo).any() or sb[i14] >= lo: 
                if sb[i14:].max() >= lo: expo[lo] += 1
        e = (B == 0).sum(1); P = pairs(B); full = (e == 0)
        legal = np.ones(len(B), bool); legal[-1] = won or P[-1] > 0   # the last board of a lost game has no move
        band = np.where(sb < 32768, np.searchsorted(np.array(BANDS), sb, side='right') - 1, -1)
        for t in range(i14, len(B)):
            if 0 <= band[t] < NB: moves[BANDS[band[t]]] += 1
        inF = full & legal; inT = inF & (P <= 1)
        st_v = np.flatnonzero(inF & ~np.r_[False, inF[:-1]]); st_t = np.flatnonzero(inT & ~np.r_[False, inT[:-1]])
        for t in st_v:
            if t >= i14 and 0 <= band[t] < NB: vis[BANDS[band[t]]] += 1
        for t in st_t:
            if t >= i14 and 0 <= band[t] < NB: vist[BANDS[band[t]]] += 1
        if not won and 0 <= band[-1] < NB:
            k = BANDS[band[-1]]; dead[k] += 1
            # was the game inside a visit just before death (previous board to move full and legal)?
            if len(B) >= 2 and inF[-2]: dvis[k] += 1
            if len(B) >= 2 and inT[-2]: dvist[k] += 1
print(f"games with a 16384: {ngames}, won {100*nwin/max(ngames,1):.2f}%")
print("band   games  moves/game | full visits/game  deaths/visit (per 1000) | tight visits/game deaths/tight visit (per 1000) | loss % of games entering | deaths from inside a full visit, tight visit")
tl = 0
for lo in BANDS:
    E = expo[lo]
    if E == 0: continue
    L = dead[lo]; tl += L
    print(f"{lo:5d} {E:6d} {moves[lo]/E:8.1f} | {vis[lo]/E:8.2f} {1000*L/max(vis[lo],1):8.2f} | {vist[lo]/E:8.2f} {1000*L/max(vist[lo],1):8.2f} | {100*L/E:6.2f} | {dvis[lo]:5d} {dvist[lo]:5d} of {L}")
