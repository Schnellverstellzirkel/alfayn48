# techniques agent D: formation around big merges (2^11 and up, largest tile 16384)
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load('lab.npz')); M = np.load('mg.npz'); win = L['win']; G = L['G'].astype(np.int64)
l4 = label4(L); l6 = label6(L, l4); S = L['sum'].astype(np.int64); S[L['mx'] == 15] += 65536
N = len(G); i = M['i']; e = M['e']; mx = L['mx'][i]
def at(j): j = np.minimum(j, N - 1); return j
def same_game(j, k): return G[at(j)] == G[at(k)]
print("events with largest tile 16384:", ((mx == 14) & (e >= 11)).sum())
for E in (11, 12, 13):
    sel = np.flatnonzero((mx == 14) & (e == E))
    print(f"\nmerge that makes 2^{E} (largest tile 16384): {len(sel)} events")
    for lag in (0, 1, 4, 16, 64):
        j = at(i[sel] + lag); ok = same_game(i[sel], j)
        c = collections.Counter(l4[j[ok]]); n = ok.sum()
        print(f"   top 4 at t+{lag:2d}:", ', '.join(f"{NAMES4[k]} {100*v/n:.1f}%" for k, v in c.most_common(4)), f"(game ended before: {len(sel)-n})")
    # risk: by tile sum band, win when the row is back 16 boards later vs not
    j = at(i[sel] + 16); ok = same_game(i[sel], j)
    for lo, hi in ((16384, 24576), (24576, 29696), (29696, 31744), (31744, 32768)):
        b = (S[i[sel]] >= lo) & (S[i[sel]] < hi)
        if b.sum() < 20: continue
        g = G[i[sel]]; r = ok & (l4[j] == 0); nr = ok & (l4[j] != 0)
        def wr(s): s = s & b; n = s.sum(); p = win[g[s]].mean() if n else np.nan; return f"{n:4d} win {100*p:5.1f} +- {100*np.sqrt(p*(1-p)/max(n,1)):4.1f}"
        print(f"   sum {lo}-{hi}: row 16 boards later {wr(r)} | not row {wr(nr)} | game over within 16 {wr(~ok)}")
