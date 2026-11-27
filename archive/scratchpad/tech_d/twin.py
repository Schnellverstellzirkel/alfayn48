# techniques agent D: the carry into the row's tail. From the first board where a loose tile equals the tail of the row
# (16384 8192 4096 tail in row 0 of the canonical frame), to the end of that state: where the twin sits, how long it takes, death rate.
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load(sys.path[0] + '/lab.npz')); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
l4 = label4(L); S = L['sum'].astype(np.int64); S[L['mx'] == 15] += 65536; emp = L['emp']
p = [pos(L, r) for r in range(6)]; x = [ex(L, r) for r in range(6)]
row = (l4 == 0) & (p[0] == 0) & (p[1] == 1) & (p[2] == 2) & (p[3] == 3) & (x[0] == 14) & (x[1] == 13) & (x[2] == 12)
cond = row & (x[4] == x[3]) & (x[3] >= 9)
last = np.zeros(len(G), bool); last[np.searchsorted(G, np.arange(n), 'right') - 1] = True
# runs of cond inside one game (a one-board gap is allowed: the twin moves between labels)
st = np.flatnonzero(cond & ~np.concatenate(([False], cond[:-1])))
rows = []
for a in st:
    b = a
    while b + 1 < len(G) and G[b + 1] == G[a] and (cond[b + 1] or (b + 2 < len(G) and G[b + 2] == G[a] and cond[b + 2])): b += 1
    g = G[a]; end_game = G[min(b + 1, len(G) - 1)] != g or b + 1 >= len(G)
    died = end_game and not win[g] and last[b]
    # also count a death within 8 boards after the run
    k = b + 1
    while k < len(G) and G[k] == g and k - b <= 8: k += 1
    died8 = (not win[g]) and last[k - 1] and G[k - 1] == g and (k - 1 - b) <= 8
    rows.append((g, int(x[3][a]), int(p[4][a]), b - a + 1, died or died8, win[g], int(emp[a]), int(S[a])))
R = np.array(rows, dtype=object)
for t in (10, 11):
    sel = [r for r in rows if r[1] == t]
    print(f"\ntail {1<<t}: {len(sel)} states 'a loose {1<<t} exists' (several per game are possible after the twin goes and comes back)")
    c = collections.defaultdict(list)
    for r in sel: c[r[2]].append(r)
    for cell in sorted(c, key=lambda k: -len(c[k]))[:6]:
        v = c[cell]; d = np.mean([r[4] for r in v]); w = np.mean([r[5] for r in v]); ln = np.median([r[3] for r in v])
        print(f"   twin at cell {cell:2d}: {len(v):5d} ({100*len(v)/len(sel):5.1f}%), median boards to the end of the state {ln:4.0f}, die in it {100*d:4.1f}% +- {100*np.sqrt(d*(1-d)/len(v)):3.1f}, game won {100*w:5.1f}%")
    for e in range(0, 5):
        v = [r for r in sel if min(r[6], 4) == e]
        if v: d = np.mean([r[4] for r in v]); print(f"   empty cells {e}{'+' if e == 4 else ''} at its start: {len(v):5d}, die in it {100*d:4.1f}% +- {100*np.sqrt(d*(1-d)/len(v)):3.1f}")
