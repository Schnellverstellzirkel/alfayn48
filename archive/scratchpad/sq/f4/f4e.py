# f4e.py (Lean 2026-11-27): how a certain-death afterstate (K1) comes about. Back from each K1 visit, the exact value of the real boards
# and the value shift of each spawn (V(next board) - A(afterstate)), by lag; which spawn carries the fall, and what it was.
import numpy as np, collections, pickle
L = '/mnt/steamlibrary/g2048math/lean_sq'; rows = pickle.load(open(f'{L}/f4_path.pkl', 'rb'))
X = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'
AF = {}
for l in open(f'{X}/aft_top.txt'): p = l.split(); AF[(int(p[1]), int(p[2]))] = (int(p[3]), int(p[4]), int(p[5]), int(p[6]), int(p[7]))   # real cell, real value, end cell, end exp, feed mask
G = collections.defaultdict(dict)
for r in rows: G[r[0]][r[1]] = r
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def tsum(x): return sum(1 << q for q in nibs(x) if q)
lagV = collections.defaultdict(list); lagL = collections.defaultdict(list); worst = collections.Counter(); wtype = collections.Counter(); ctrlV = collections.defaultdict(list)
nk = 0; first_k1 = {}
for g, d in G.items():
    ks = sorted(d)
    for k in ks:
        if d[k][4] == 1 and g not in first_k1: first_k1[g] = k
for g, k in first_k1.items():
    d = G[g]; nk += 1; lucks = []
    for j in range(0, 13):
        r = d.get(k - j)
        if r is None: break
        lagV[j].append(r[5])                     # V(board before the move at lag j)
        if j >= 1 and not np.isnan(r[7]) and not np.isnan(d[k - j + 1][5]):
            lk = d[k - j + 1][5] - r[7]; lagL[j].append(lk); lucks.append((lk, j, AF[(g, k - j)]))
    if lucks:
        lk, j, a = min(lucks); worst[j] += 1
        feed = (a[4] >> a[0]) & 1 if a[0] >= 0 else 0
        wtype[(('a 4' if a[1] == 2 else 'a 2'), ('feed cell, end ' + str(1 << a[3])) if feed else 'elsewhere')] += 1
print(f"{nk} games with a K1 afterstate (first visit of each). Exact value of the board, by moves before the K1 move:")
print("  " + ", ".join(f"{j}: {np.nanmean(lagV[j]):.3f} (n {np.sum(~np.isnan(lagV[j]))})" for j in range(0, 13) if lagV[j]))
print("  mean spawn shift by lag (spawn after the move at that lag): " + ", ".join(f"{j}: {100 * np.mean(lagL[j]):+.2f}" for j in range(1, 13) if lagL[j]))
tot = sum(worst.values()); print("  lag of the worst spawn before K1: " + ", ".join(f"{j}: {worst[j] / tot:.3f}" for j in sorted(worst)))
print("  the worst spawn was: " + ", ".join(f"{a} on {b}: {n / tot:.3f}" for (a, b), n in wtype.most_common(8)))
# all spawns in the domain, for comparison: share of 4s and of feed cells
c4 = collections.Counter(); n = 0
for (g, k), a in AF.items():
    if a[0] < 0: continue
    n += 1; feed = (a[4] >> a[0]) & 1; c4[(('a 4' if a[1] == 2 else 'a 2'), 'feed' if feed else 'elsewhere')] += 1
print("  all spawns in the domain: " + ", ".join(f"{a} on {b}: {v / n:.3f}" for (a, b), v in c4.most_common()))
