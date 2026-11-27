# p6 pairs (Lean 2026-11-27): each other legal move (S) minus the played move (X) at the 2048 cascade of the uni6x-stage rank 1-2 games,
# by board kind (pre = the move into the jam, first = the first move on the jammed board, dsearch = the search's decisive breaks) and chooser
import collections, math
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {'0': 'sq8y', '1': 'uni8q', '2': 'st11k', '3': 'uni6x', '6': 'search'}
idx = [l.split() for l in open(f'{L}/p6_idx.txt')]
X = [int(l.split()[0]) for l in open(f'{L}/p6_X.out')]; S = [int(l.split()[0]) for l in open(f'{L}/p6_S.out')]
assert len(X) == len(S) == len(idx)
def show(name, sel):
    if not sel: return
    d = [S[i] - X[i] for i in sel]; n = len(d); m = sum(d) / n; sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(1, n - 1))
    bd = collections.defaultdict(lambda: collections.defaultdict(list))
    for i in sel: bd[idx[i][0]][idx[i][6]].append(i)
    best = [max(v.values(), key=lambda u: sum(S[i] for i in u)) for v in bd.values()]
    bb = [i for u in best for i in u]; mb = sum(S[i] - X[i] for i in bb) / len(bb)
    ahead = sum(sum(S[i] - X[i] for i in u) > 0 for u in best)
    print(f"   {name:24s} {len(bd):4d} boards {n:5d} pairs: other {sum(S[i] for i in sel) / n:.3f}, played {sum(X[i] for i in sel) / n:.3f}, {100 * m:+6.2f} +- {100 * sd / math.sqrt(n):.2f} points; best other per board {100 * mb:+.2f} (biased up); some other move ahead on {ahead} boards")
print("== p6: other legal move minus the played move, 16 seeds each, stack5 both arms")
show('all', list(range(len(X))))
G = collections.defaultdict(list)
for i, r in enumerate(idx): G[(r[1], tab.get(r[5], r[5]))].append(i)
for k in sorted(G): show(f'{k[0]}, {k[1]}', G[k])
