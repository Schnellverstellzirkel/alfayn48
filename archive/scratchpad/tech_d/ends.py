import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load('lab.npz')); win = L['win']; G = L['G'].astype(np.int64); n = len(win)
l4 = label4(L); S = L['sum'].astype(np.int64); S[L['mx'] == 15] += 65536; m8 = L['m8']; mx = L['mx']
starts = np.searchsorted(G, np.arange(n)); ends = np.searchsorted(G, np.arange(n), 'right')
good = (l4 == 0) & (m8 == 0xFF)
# lost games: moves from the last board in the formation (row of 4 and two full rows) to the end, by stage of death
print("lost games: boards between the last board in formation (top 4 a row, top 8 two full rows) and the death")
for lo, hi in ((0, 16384), (16384, 29696), (29696, 31744), (31744, 32640), (32640, 40000)):
    d = []
    for g in np.flatnonzero(~win):
        a, b = starts[g], ends[g]
        if not (lo <= S[b - 1] < hi): continue
        j = np.flatnonzero(good[a:b]); d.append(b - 1 - (a + j[-1]) if len(j) else 99999)
    d = np.array(d)
    if len(d): print(f"   death at tile sum {lo}-{hi}: {len(d)} games; last in formation 0-1 boards before death {np.mean(d<=1)*100:.0f}%, 2-8 {np.mean((d>=2)&(d<=8))*100:.0f}%, 9-32 {np.mean((d>=9)&(d<=32))*100:.0f}%, 33-256 {np.mean((d>=33)&(d<=256))*100:.0f}%, more {np.mean(d>256)*100:.0f}%; median {np.median(d):.0f}")
# block boards: top 4 a 2x2 block, largest tile 8192 or 16384
for m in (13, 14):
    s = (l4 == 1) & (mx == m)
    gs = np.unique(G[s]); runs = []
    print(f"\nblock boards with largest 2^{m}: {s.sum()} boards in {len(gs)} games ({100*s.sum()/max((mx==m).sum(),1):.2f}% of boards with that largest tile)")
    for g in gs:
        a, b = starts[g], ends[g]; x = s[a:b]
        # longest run of block boards
        best = cur = 0; bs = 0
        for k, y in enumerate(x):
            cur = cur + 1 if y else 0
            if cur > best: best = cur; bs = S[a + k]
        runs.append((best, bs, win[g], S[b - 1]))
    r = np.array([x[0] for x in runs]); w = np.array([x[2] for x in runs])
    for lo2, hi2 in ((1, 4), (5, 32), (33, 10**6)):
        k = (r >= lo2) & (r <= hi2)
        if k.sum(): print(f"   longest block run {lo2}-{hi2 if hi2 < 10**6 else 'more'} boards: {k.sum()} games, win {100*w[k].mean():.1f}%")
    print("   longest runs (length, tile sum, won, end sum):", sorted(runs, key=lambda x: -x[0])[:12])
