# data agent 2026-11-27 14:35: are class C's late differences the 4 spawns? Stratify by the 4 spawns of 32512 to 32640.
import numpy as np, sys, collections
S = sys.argv[1]; exec(open(f'{S}/cpath/sep.py').read().split("F = [")[0].split("S = sys.argv[1]")[1])
grp = {int(l.split()[0]): l.split()[1] for l in open(f'{S}/cpath/sel.txt')}
G = collections.defaultdict(dict)
for l in open(f'{S}/cpath/path.txt'):
    p = l.split(); G[int(p[0])][int(p[1])] = (int(p[2], 16), int(p[5]), int(p[6]))
rows = []
for g, d in G.items():
    n4a, na = d[32576][1], d[32576][2]; n4b, nb = d[32640][1], d[32640][2]; c = turned(d[32576][0]); c0 = turned(d[32512][0])
    rows.append((grp[g] == 'case', n4a, n4b, c.count(0), nonmono(c), c0.count(0), nonmono(c0)))
R = np.array(rows, float); case = R[:, 0] == 1
print('4 spawns in 32512 to 32640 (two windows), share of cases in the stratum, games:')
tot = R[:, 1] + R[:, 2]
for k in range(0, 12):
    m = tot == k if k < 11 else tot >= 11
    if m.sum() >= 20: print(f'   {k if k < 11 else "11+"}: cases {case[m].mean():.3f} of {m.sum()}')
print(f'overall case share {case.mean():.3f}; mean 4 spawns cases {tot[case].mean():.2f}, controls {tot[~case].mean():.2f}')
def strat_z(col, by):
    num, var = 0.0, 0.0
    for k in np.unique(by):
        m = by == k; a, c = R[m & case, col], R[m & ~case, col]
        if len(a) < 5 or len(c) < 5: continue
        w = len(a) * len(c) / (len(a) + len(c)); num += w * (a.mean() - c.mean()); var += w * w * (a.var() / len(a) + c.var() / len(c))
    return num / np.sqrt(var)
for col, nm in ((3, 'empty cells at 32576'), (4, 'non-monotone lines at 32576'), (5, 'empty cells at 32512'), (6, 'non-monotone lines at 32512')):
    a, c = R[case, col], R[~case, col]; z0 = (a.mean() - c.mean()) / np.sqrt(a.var() / len(a) + c.var() / len(c))
    print(f'{nm}: raw z {z0:+.1f}; within strata of the 4 spawns of 32512 to 32576, z {strat_z(col, R[:, 1]):+.1f}')
