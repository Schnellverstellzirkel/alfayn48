"""mergewait.py TRACE...: on --tracex traces (b0 x0 b1 x1 ... 0), the boards b where a move makes the 32768
(two 16384 in a line with only empty cells between), whether the move played made it, and the outcome of the game."""
import sys, numpy as np
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def avail(b):
    c = cells(b)
    for r in range(4):
        for line in ([c[4*r+j] for j in range(4)], [c[4*j+r] for j in range(4)]):
            nz = [v for v in line if v]
            if any(nz[k] == 14 and nz[k+1] == 14 for k in range(len(nz)-1)): return True
    return False
tot = dict(av=0, now=0, games_av=0, won_av=0, lost_av=0, first_now=0, waits=[])
for f in sys.argv[1:]:
    w = np.fromfile(f, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate([[0], z[:-1]+1])
    for a, e in zip(st, z):
        g = [int(v) for v in w[a:e]]; won = max(cells(g[-1])) >= 15 or any(max(cells(x)) >= 15 for x in g[1::2])
        first = None; n = 0
        for t in range(0, len(g)-1, 2):
            b, x = g[t], g[t+1]
            if avail(b):
                made = max(cells(x)) >= 15; tot['av'] += 1; tot['now'] += made
                if first is None: first = t//2; tot['first_now'] += made
                n += 1
                if made: break
        if first is not None:
            tot['games_av'] += 1; tot['won_av'] += won; tot['lost_av'] += (not won); tot['waits'].append(n-1 if won else -1)
wt = np.array(tot['waits']); print(f"games with the merge available: {tot['games_av']} (won {tot['won_av']}, lost {tot['lost_av']})")
print(f"boards with the merge available: {tot['av']}, merge played on {tot['now']} ({100*tot['now']/max(tot['av'],1):.1f}%)")
print(f"first time available: merge played at once in {tot['first_now']} of {tot['games_av']} ({100*tot['first_now']/max(tot['games_av'],1):.1f}%)")
for k in (0,1,2,3,5,10): print(f"  won games with {k}+ moves of waiting: {(wt>=k).sum()}")
