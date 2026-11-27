# techniques agent: the losses with a tile sum of 32768 or more (all material on the board)
import sys, numpy as np, collections
exec(open(sys.argv[0].replace('tech_post.py','tech_view.py')).read().split("gi = int")[0])
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def chain(c):
    m = max(c); cs = [i for i in range(16) if c[i] == m]
    if len(cs) != 1: return []
    out = [cs[0]]; v = m - 1
    while v > 0:
        cs = [i for i in range(16) if c[i] == v and any(j in out[-1:] for j in nb(i))]
        if not cs: break
        out.append(cs[0]); v -= 1
    return out
post = [g for g in games if not alive(g[-1]) and tsum(g[-1]) >= 32768]
print(len(post), "losses with tile sum >= 32768")
C = collections.Counter(); T = collections.Counter(); first = []
for g in post:
    c = cells(g[-1]); ch = chain(c)   # path chain: each next rank next to the previous one
    tail = c[ch[-1]]; C[len(ch)] += 1
    corner = c.index(14) in (0, 3, 12, 15); T[(corner, 1 << tail)] += 1
    # when did the board first hold all the material (tile sum >= 32768)?
    bs = g[0:-1:2]; t0 = next(t for t, b in enumerate(bs) if tsum(b) >= 32768); first.append(len(bs) - t0)
print("path chain length at death (16384 down, each next to the last):", sorted(C.items()))
print("(16384 in a corner, tail tile of the path chain):", sorted(T.items()))
print("moves from the first board with sum >= 32768 to the death:", sorted(first))
