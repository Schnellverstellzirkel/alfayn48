# p4 pairs: the corner-keeping move (S) minus the played no-build leave (X), by stage and chooser; per leave the best and mean keeping move
import collections, math
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {'0': 'sq8y', '1': 'uni8q', '2': 'st11k', '3': 'uni6x', '6': 'no table'}
idx = [l.split() for l in open(f'{L}/p4_idx.txt')]
X = [int(l.split()[0]) for l in open(f'{L}/p4_X.out')]; S = [int(l.split()[0]) for l in open(f'{L}/p4_S.out')]
assert len(X) == len(S) == len(idx)
def stage(s):
    for lo, nm in ((31744, 'uni8q stage'), (30720, 'uni6x stage'), (28928, 'st11k stage')):
        if s >= lo: return nm
def show(name, sel):
    d = [S[i] - X[i] for i in sel]; n = len(d); m = sum(d) / n; sd = math.sqrt(sum((x - m) ** 2 for x in d) / max(1, n - 1))
    lv = collections.defaultdict(list)
    for i in sel: lv[idx[i][0]].append(i)
    ahead = sum(sum(S[i] for i in v) > sum(X[i] for i in v) for v in lv.values())
    print(f"   {name:28s} {len(lv):4d} leaves {n:6d} pairs: keep {sum(S[i] for i in sel) / n:.3f}, played {sum(X[i] for i in sel) / n:.3f}, {100 * m:+6.2f} +- {100 * sd / math.sqrt(n):.2f} points; keeping ahead on {ahead} leaves")
print("== p4: corner-keeping move minus the played no-build leave")
show('all', range(len(X)))
G = collections.defaultdict(list)
for i, r in enumerate(idx): G[(stage(int(r[3])), tab[r[4]])].append(i)
for k in sorted(G): show(f'{k[0]}, {k[1]}', G[k])
# best keeping move per leave (selection bias upward: an upper bound) for the leaves with two or more keeping moves
