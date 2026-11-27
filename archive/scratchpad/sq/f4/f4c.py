# f4c.py (Lean 2026-11-27): the burial test. After a 4 on a feed cell of the chain-end 2 at cell e: is the 2 buried (no empty cell and
# no 2 beside it), can the new 4 merge (a 4 beside it), is another merge on the board. Kill = drop of 0.5 or more.
import numpy as np, collections, pickle
L = '/mnt/steamlibrary/g2048math/lean_sq'; R = pickle.load(open(f'{L}/f4_rows.pkl', 'rb'))
X = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'
END = {}
for l in open(f'{X}/aft_top.txt'): p = l.split(); END[int(p[0], 16)] = int(p[5])
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
NB = [nb(i) for i in range(16)]
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def merges(c): return sum(1 for i in range(16) for j in NB[i] if j > i and c[i] and c[i] == c[j])
T = collections.defaultdict(lambda: [0.0, 0.0, 0.0, 0, 0.0])
for (x, g, k, j, feed, ee, n, v2, v4, rc, rv) in R:
    if not (feed and ee == 1): continue
    c = nibs(x); e = END[x]; assert c[e] == 1 and j in NB[e]
    buried = not any(c[i] == 0 and i != j for i in NB[e]) and not any(c[i] == 1 for i in NB[e])
    m4 = any(c[i] == 2 for i in NB[j]); other = merges(c) > 0
    key = ('2 buried' if buried else '2 keeps a way', 'the 4 can merge' if m4 else 'the 4 cannot merge', 'other merge' if other else 'no other merge', 'full' if n == 1 else 'not full')
    d = v2 - v4; a = T[key]; a[0] += 1 / n; a[1] += d / n; a[2] += (d >= 0.5) / n; a[3] += 1; a[4] += v2 / n
W = sum(a[0] for a in T.values()); print("feed cell at chain end 2, after the 4: share of these spawns, mean drop, kill share, carried points of the +6.70, V2")
for key in sorted(T, key=lambda q: -T[q][1]): a = T[key]; print(f"  {' | '.join(key):62s}: share {a[0] / W:.4f}, drop {100 * a[1] / a[0]:+6.2f}, kills {a[2] / a[0]:.4f}, carries {100 * a[1] / W:+.3f}, V2 {a[4] / a[0]:.3f} (n {a[3]})")
