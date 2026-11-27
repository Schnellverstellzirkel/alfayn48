# techniques agent D: tile sum on the first board holding a new tile 2^e next to the largest 2^m (the material on the board
# beyond the chain when a carry lands), in terciles, against the win
import sys, numpy as np
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load(sys.path[0] + '/lab.npz')); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
S = L['sum'].astype(np.int64); mx = L['mx']; x = [ex(L, r) for r in range(5)]
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
def first(cond, g):
    a, b = starts[g], ends[g]; j = np.flatnonzero(cond[a:b]); return a + j[0] if len(j) else -1
CASES = [("8192 made", mx == 13, 8192), ("16384 made", mx == 14, 16384),
         ("4096 with 16384", (mx == 14) & (x[1] == 12), 20480), ("8192 with 16384", (mx == 14) & (x[1] == 13), 24576),
         ("4096 with 16384 8192", (mx == 14) & (x[1] == 13) & (x[2] == 12), 28672), ("2048 with 16384 8192 4096", (mx == 14) & (x[1] == 13) & (x[2] == 12) & (x[3] == 11), 30720),
         ("1024 after that", (mx == 14) & (x[1] == 13) & (x[2] == 12) & (x[3] == 11) & (x[4] == 10), 31744)]
for name, cond, base in CASES:
    v = []; gs = []
    for g in range(n):
        j = first(cond, g)
        if j >= 0: v.append(S[j] - base); gs.append(g)
    v = np.array(v); w = win[np.array(gs)]
    q = np.quantile(v, [0, 1/3, 2/3, 1]); out = []
    for i in range(3):
        s = (v >= q[i]) & (v <= q[i + 1]) if i == 2 else (v >= q[i]) & (v < q[i + 1])
        p = w[s].mean(); out.append(f"{q[i]:.0f}-{q[i+1]:.0f}: {s.sum()} win {100*p:.1f} +- {100*np.sqrt(p*(1-p)/s.sum()):.1f}")
    r = np.corrcoef(v, w)[0, 1]
    print(f"{name:>27} ({len(v)} games; extra tile sum on that board) | " + " | ".join(out) + f" | corr {r:+.3f}")
