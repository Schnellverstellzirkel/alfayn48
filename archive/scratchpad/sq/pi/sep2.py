# upstream separation (Lean 2026-11-27): rank 1-2 games (exit off a corner in uni6x's or uni8q's stage) against controls (reached
# 30720 in uni6x's list, no exit in either stage), features of the first board at each tile sum 24576 .. 30720 (winfeat2.txt)
import collections, math, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
by = collections.defaultdict(dict)
for r in ho: by[r[0]][r[2]] = r
case = {g for g, d in by.items() if any(h in d and d[h][4] == 1 and d[h][6] > 0 and d[h][7] == 0 for h in (0, 1))}
ctrl = {g for g, d in by.items() if 0 in d and d[0][4] == 1 and d[0][6] == 0 and (1 not in d or (d[1][4] == 1 and d[1][6] == 0))}
names = ['empty', 'c16', 'chain', 'chainx', 'p8', 'p4', 'row', 'breaks', 'bigoff', 'small', 'smallsum']
B = collections.defaultdict(lambda: ([], []))
M = collections.defaultdict(lambda: ([], []))
wins = {}
for l in open(f'{L}/winfeat2.txt'):
    p = l.split(); g = int(p[1]); wins[g] = int(p[2])
    k = 0 if g in case else (1 if g in ctrl else None)
    if k is None: continue
    if p[0] == 'b': B[int(p[3])][k].append(list(map(int, p[4:])))
    else: M[(int(p[4]), int(p[3]) // 1024 * 1024)][k].append(int(p[5]))
print(f"cases {len(case)} (win {np.mean([wins.get(g, 0) for g in case]):.3f}), controls {len(ctrl)} (win {np.mean([wins.get(g, 0) for g in ctrl]):.3f})")
def auc(a, b):
    a = np.asarray(a, float); b = np.asarray(b, float); allv = np.concatenate([a, b]); r = allv.argsort().argsort().astype(float)
    # mid-ranks for ties
    _, inv, cnt = np.unique(allv, return_inverse=True, return_counts=True); cs = np.cumsum(cnt) - cnt; mid = cs + (cnt - 1) / 2.0; r = mid[inv]
    ra = r[:len(a)].sum(); u = ra - len(a) * (len(a) - 1) / 2; A = u / (len(a) * len(b)); se = math.sqrt(A * (1 - A) / min(len(a), len(b)) + 1e-12)
    n1, n2 = len(a), len(b); se = math.sqrt((n1 + n2 + 1) / (12 * n1 * n2)); return A, (A - 0.5) / se
print("per step: case mean / control mean (AUC, z) for each feature; marked * where |z| >= 4")
first = {}
for s in sorted(B):
    a, b = (np.array(x) for x in B[s]); out = []
    for j, nm in enumerate(names):
        A, z = auc(a[:, j], b[:, j]); m = '*' if abs(z) >= 4 else ' '
        if abs(z) >= 4 and nm not in first: first[nm] = s
        out.append(f"{nm} {a[:, j].mean():.2f}/{b[:, j].mean():.2f} ({A:.2f},{z:+.1f}){m}")
    print(f"  {s} n {len(a)}/{len(b)}: " + "  ".join(out))
print("first step with |z| >= 4 per feature: " + ", ".join(f"{k} {v}" for k, v in sorted(first.items(), key=lambda x: x[1])))
for s in (30464, 30592, 30720):
    a, b = (np.array(x) for x in B[s])
    for j, nm in ((4, 'p8'), (5, 'p4')):
        ca = collections.Counter(a[:, j]); cb = collections.Counter(b[:, j])
        print(f"  {s} {nm}: " + ", ".join(f"{v}: {ca[v] / len(a):.3f} / {cb[v] / len(b):.3f}" for v in sorted(set(ca) | set(cb))))
print("empty cells on the board before each merge making 2^e (case / control means, counts), by 1024-band:")
for (e, band) in sorted(M):
    a, b = M[(e, band)]
    if len(a) >= 10: A, z = auc(a, b); print(f"  2^{e} at {band}: {np.mean(a):.2f} ({len(a)}) / {np.mean(b):.2f} ({len(b)}), AUC {A:.2f} z {z:+.1f}")
