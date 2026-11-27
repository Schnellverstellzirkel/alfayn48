# pairs of the follow-ups: X (exit or played move) against S (list-keeping or safer move), same seed and game index
import collections, math, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {'0': 'sq8y', '1': 'uni8q', '2': 'st11k', '3': 'uni6x', '6': 'no table'}
for P, lab, grp in (('p2', 'list-keeping move minus st11k\'s exit', 4), ('p3', 'safer keeping move minus the played move', 4)):
    try: X = [int(l.split()[0]) for l in open(f'{L}/{P}_X.out')]; S = [int(l.split()[0]) for l in open(f'{L}/{P}_S.out')]
    except FileNotFoundError: continue
    idx = [l.split() for l in open(f'{L}/{P}_idx.txt')]; assert len(X) == len(S) == len(idx)
    def show(name, sel):
        d = [S[i] - X[i] for i in sel]; n = len(d); m = sum(d) / n; sd = math.sqrt(sum((x - m) ** 2 for x in d) / (n - 1))
        print(f"   {name}: {n} pairs, S {sum(S[i] for i in sel) / n:.4f}, X {sum(X[i] for i in sel) / n:.4f}, {100 * m:+.2f} +- {100 * sd / math.sqrt(n):.2f} points (gained {sum(x > 0 for x in d)}, lost {sum(x < 0 for x in d)})")
    print(f"== {P}: {lab}")
    show('all', range(len(X)))
    G = collections.defaultdict(list)
    for i, r in enumerate(idx): G[r[grp]].append(i)
    for k, v in sorted(G.items()): show(('exit with the largest tile ' + ('in' if k == '1' else 'off') + ' a corner') if P == 'p2' else f'chosen by {tab.get(k, k)}', v)
    B = collections.defaultdict(list)
    for i, r in enumerate(idx): B[r[0]].append(i)
    wins = sum(sum(S[i] for i in v) > sum(X[i] for i in v) for v in B.values()); ties = sum(sum(S[i] for i in v) == sum(X[i] for i in v) for v in B.values())
    print(f"   per board: S ahead on {wins}, level on {ties}, behind on {len(B) - wins - ties} of {len(B)}")
