# techniques agent: layouts of our player (trace from an empty board) at each carry and at death, same classes as tech_mxlay.py
import sys, numpy as np, collections
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad')
from tech_mxlay import lay
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def cells(b): b = int(b); return [(1 << ((b >> (4*i)) & 15)) if (b >> (4*i)) & 15 else 0 for i in range(16)]
C = {k: collections.Counter() for k in (12, 13, 14)}; Dd = collections.Counter(); Dw = collections.Counter(); E = {k: [] for k in (12, 13, 14)}
for a, e in zip(st, z):
    g = d[a:e]; bs = g[0:-1:2]; last = g[-1]
    seen = set()
    for b in bs:
        c = cells(b); m = max(c).bit_length() - 1
        if m in C and m not in seen:
            seen.add(m); t, _ = lay(c); C[m][t] += 1; E[m].append(c.count(0))
    c = cells(last); t, s = lay(c); won = max(c) >= 32768 or 14 in seen and sum(c) >= 32768
    if sum(c) >= 16384 and max(c) < 32768 and sum(c) < 32768: Dd[t] += 1
n = len(z); print(n, 'games')
for k in C: print(f"first board with {1<<k}: " + ", ".join(f"{t} {v/sum(C[k].values())*100:.1f}%" for t, v in C[k].most_common()) + f" | empty cells {np.mean(E[k]):.2f}")
print("death boards with sum 16384 to 32767: " + ", ".join(f"{t} {v}" for t, v in Dd.most_common()))
