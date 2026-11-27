# techniques agent D: breaks of the formation that are repaired, and the second-row direction, per game in late windows
import sys, numpy as np
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load('lab.npz')); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
l4 = label4(L); l6 = label6(L, l4); S = L['sum'].astype(np.int64); S[L['mx'] == 15] += 65536; m8 = L['m8']; mx = L['mx']
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
good = (l4 == 0) & (m8 == 0xFF)
def wr(mask, w):
    k = mask.sum(); p = w[mask].mean() if k else np.nan; return f"{k:4d} games win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/max(k,1)):4.1f}"
for lo, hi in ((24576, 28672), (28672, 30720), (30720, 31744), (31744, 32256), (32256, 32640)):
    nb = []; ln = []; gg = []; tailshare = []
    for g in range(n):
        a, b = starts[g], ends[g]; s = S[a:b]; sel = np.flatnonzero((s >= lo) & (s < hi))
        if len(sel) < 16 or S[b - 1] < hi: continue     # games that leave the window alive only: a break here was repaired or not fatal yet
        x = good[a:b][sel]
        br = np.flatnonzero(x[:-1] & ~x[1:]); nb.append(len(br))
        # length of the breaks (boards out of formation)
        ln.append((~x).sum()); gg.append(g)
        r = l6[a:b][sel]; tailshare.append(np.mean(r == 2) if lo >= 30720 else np.nan)
    nb = np.array(nb); ln = np.array(ln); w = win[np.array(gg)]; ts = np.array(tailshare)
    print(f"\ntile sum {lo}-{hi}, {len(gg)} games that leave it alive, win {100*w.mean():.1f}%")
    print(f"   breaks of the formation (row of 4 and two full rows) per game: mean {nb.mean():.2f}")
    for a2, b2 in ((0, 0), (1, 1), (2, 3), (4, 10**6)): print(f"      {a2}-{b2 if b2 < 10**6 else 'more'} breaks: {wr((nb >= a2) & (nb <= b2), w)}")
    q = np.quantile(ln, [0.5, 0.9])
    print(f"   boards out of formation: median {q[0]:.0f}, 90% {q[1]:.0f}; above the 90% point: {wr(ln > q[1], w)}; at most the median: {wr(ln <= q[0], w)}")
    if lo >= 30720:
        for a2, b2 in ((0, 0.0001), (0.0001, 0.5), (0.5, 1.01)): print(f"   share of boards with the second row toward the tail (snake) {a2:.1f}-{b2:.1f}: {wr((ts >= a2) & (ts < b2), w)}")
