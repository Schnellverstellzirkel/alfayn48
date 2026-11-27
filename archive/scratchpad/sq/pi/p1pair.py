# probe 1 pairs: exit afterstate (X) against a staying afterstate (S), same seed and game index
import collections, math
L = '/mnt/steamlibrary/g2048math/lean_sq'
idx = [l.split() for l in open(f'{L}/p1_idx.txt')]
X = [int(l.split()[0]) for l in open(f'{L}/p1_X.out')]; S = [int(l.split()[0]) for l in open(f'{L}/p1_S.out')]
assert len(X) == len(S) == len(idx)
d = [s - x for s, x in zip(S, X)]; n = len(d); m = sum(d) / n; sd = math.sqrt(sum((x - m) ** 2 for x in d) / (n - 1))
print(f"pairs {n}: stay {sum(S) / n:.4f}, exit {sum(X) / n:.4f}, stay minus exit {100 * m:+.2f} +- {100 * sd / math.sqrt(n):.2f} points; gained {sum(x > 0 for x in d)}, lost {sum(x < 0 for x in d)}")
B = collections.defaultdict(lambda: collections.defaultdict(list))
for (g, w, dd, k), x, s in zip(idx, X, S): B[g][dd].append((x, s))
# per board: exit rate (all its pairs) and the mean stay rate over its staying moves (no selection of the best)
ex = []; st = []; better = 0
for g, mv in B.items():
    xs = [x for v in mv.values() for x, _ in v]; ss = [sum(s for _, s in v) / len(v) for v in mv.values()]
    ex.append(sum(xs) / len(xs)); st.append(sum(ss) / len(ss)); better += st[-1] > ex[-1]
print(f"boards {len(B)}: mean over boards stay {sum(st) / len(st):.4f} against exit {sum(ex) / len(ex):.4f}; the mean stay beats the exit on {better} of {len(B)} boards")
for k in (1, 2, 3):
    G = [g for g, mv in B.items() if len(mv) == k]
    if G: print(f"   {k} staying move(s): {len(G)} boards, stay {sum(st[list(B).index(g)] for g in G) / len(G):.4f}, exit {sum(ex[list(B).index(g)] for g in G) / len(G):.4f}")
