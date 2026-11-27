# techniques agent A: the step-out gate count by build step. Rung 3's move (with the table rule) against the move played.
import sys, collections
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
def ex(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def row(r):
    t = [v for v in r if v]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(c, d):
    n = [0] * 16
    for r in range(4):
        idx = [r * 4 + k for k in range(4)] if d < 2 else [k * 4 + r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, row([c[i] for i in idx])): n[i] = v
    return n
NAMES = ['8192', '4096', '2048', '1024', '512', '256', '128', 'cascade']
N = collections.Counter(); D = collections.Counter(); bad = 0
for a, b in zip(open(S + '/tech_soc4.txt'), open(S + '/tech_soc4.out')):
    fa = a.split(); fb = b.split()
    if 'rung3' not in fb or 'None' in fb[4]: bad += 1; continue
    lab = int(fa[1]); dies = int(fa[2]); c = ex(int(fa[3], 16)); x = ex(int(fa[4], 16)); p = c.index(14)
    r = int(fb[4][6:-1]); y = mv(c, r)
    rso = y[p] != 14; pso = x[p] != 14
    k = ('A' if rso and not pso else 'B' if rso and pso else 'C' if not rso and not pso else 'E')
    N[lab, k] += 1; D[lab, k] += dies
print(f"lines skipped {bad}; counts are for every 4th candidate board, times 4 for all boards")
print("build | refused: rung 3 steps out, played keeps (dies in 50 %) | agreed step-out (dies %) | both keep (dies %) | played steps out, rung 3 keeps (dies %)")
for lab in range(8):
    f = lambda k: f"{4*N[lab,k]:7d} ({100*D[lab,k]/max(N[lab,k],1):5.2f})"
    print(f"{NAMES[lab]:>8} | {f('A')} | {f('B')} | {f('C')} | {f('E')}")
t = lambda k: (sum(N[l, k] for l in range(8)), sum(D[l, k] for l in range(8)))
for k in 'ABCE': n, d = t(k); print(f"all {k}: {4*n} boards, dies in 50 moves {100*d/max(n,1):.2f}% (+- {100*(d/max(n,1)*(1-d/max(n,1))/max(n,1))**.5:.2f}, boards not independent)")
