# reach.py: how many distinct boards our play visits in uni8q's stretch, and the chance that a board of a new game was never seen
import numpy as np, sys; sys.path.insert(0, sys.path[0]); import rl
D = rl.load(sys.argv[1]); tb = D['tb']; g = D['g']; G = g.max() + 1
for frac in (0.125, 0.25, 0.5, 1.0):
    k = int(G * frac); r = g < k; u = np.unique(tb[r]); print(f"{k} games: {r.sum()} boards, {len(u)} distinct")
tr = g % 2 == 0; seen = np.unique(tb[tr]); te = tb[~tr]; new = ~np.isin(te, seen)
print(f"odd-game boards never seen in the even games: {100 * new.mean():.1f}%")
_, c = np.unique(tb, return_counts=True); print(f"Good-Turing: boards seen once {100 * (c == 1).sum() / len(tb):.1f}% of all boards (the chance the next board is new)")
