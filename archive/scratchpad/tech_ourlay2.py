# techniques agent: the cells of the 4 and 8 largest tiles (largest in cell 0, second tile toward row 0) at tile-sum checkpoints
import sys, numpy as np, collections
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad')
from tech_mxlay import lay, parse
def cells(b): b = int(b); return [(1 << ((b >> (4*i)) & 15)) if (b >> (4*i)) & 15 else 0 for i in range(16)]
def shape(c, k):
    t, s = lay(c)
    if t == 'max not in corner': return 'max off corner'
    o = sorted(range(16), key=lambda i: (-s[i], i))[:k]
    return ''.join('#' if i in o else '.' for i in range(8))[:4] + '/' + ''.join('#' if i in o else '.' for i in range(4, 8)) + ('/' + ''.join('#' if i in o else '.' for i in range(8, 12)) if max(o) >= 8 else '')
CK = [20480, 24576, 28672, 31744]
if sys.argv[1] == 'ours':
    d = np.fromfile(sys.argv[2], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
    S4 = {k: collections.Counter() for k in CK}; S8 = {k: collections.Counter() for k in CK}; D = collections.Counter(); D8 = collections.Counter()
    for a, e in zip(st, z):
        g = d[a:e]; bs = g[0:-1:2]; j = 0
        for b in bs:
            c = cells(b)
            if j < len(CK) and sum(c) >= CK[j] and max(c) == 16384:
                S4[CK[j]][shape(c, 4)] += 1; S8[CK[j]][shape(c, 8)] += 1; j += 1
                while j < len(CK) and sum(c) >= CK[j]: j += 1
        c = cells(g[-1])
        if 16384 <= sum(c) < 32768 and max(c) == 16384: D[shape(c, 4)] += 1; D8[shape(c, 8)] += 1
    for k in CK: n = sum(S4[k].values()); print(f"ours at sum {k} (n {n}): 4 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in S4[k].most_common(4)) + " | 8 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in S8[k].most_common(3)))
    n = sum(D.values()); print(f"ours, deaths with 16384 (n {n}): 4 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in D.most_common(4)) + " | 8 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in D8.most_common(3)))
else:
    for fn in sys.argv[2:]:
        g = parse(fn); D = collections.Counter(); D8 = collections.Counter(); W = collections.Counter()
        for c, sc, sm in g:
            if max(c) == 16384 and 16384 <= sum(c) < 32768: D[shape(c, 4)] += 1; D8[shape(c, 8)] += 1
        n = sum(D.values()); print(f"{fn.split('/')[-1]} deaths with 16384 (n {n}): 4 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in D.most_common(4)) + " | 8 largest " + ", ".join(f"{t} {v/n*100:.0f}%" for t, v in D8.most_common(3)))
