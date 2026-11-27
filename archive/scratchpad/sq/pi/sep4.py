# sep4 (Lean 2026-11-27): per game, the first 32-step with a structural defect: a tile of 256+ off the chain (bigoff), the 16384 off its
# corner, or the 8192 not on the 16384's edge next to it. Cases against controls.
import collections, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
by = collections.defaultdict(dict)
for r in ho: by[r[0]][r[2]] = r
c0 = {g for g, d in by.items() if 0 in d and d[0][4] == 1 and d[0][6] > 0 and d[0][7] == 0}
c1 = {g for g, d in by.items() if 1 in d and d[1][4] == 1 and d[1][6] > 0 and d[1][7] == 0} - c0
ctrl = {g for g, d in by.items() if 0 in d and d[0][4] == 1 and d[0][6] == 0 and (1 not in d or (d[1][4] == 1 and d[1][6] == 0))}
B = collections.defaultdict(dict)
for fn in ('winfeat2.txt', 'winfeat3.txt'):
    for l in open(f'{L}/{fn}'):
        if l[0] != 'b': continue
        p = l.split(); g = int(p[1])
        if g in c0 or g in c1 or g in ctrl: B[g][int(p[3])] = list(map(int, p[4:15]))
def defect(f): return f[8] > 0 or f[1] == 0 or f[4] != 0
for nm, G, hi in (('uni6x-stage cases', c0, 30976), ('uni8q-stage cases', c1, 32000), ('controls', ctrl, 30976)):
    print(f"{nm}: share with a defect at each 32-step (bigoff > 0 / 16384 off corner / 8192 off the 16384's edge / any)")
    for s in range(30208, hi + 1, 32):
        if s < 30464 and fn != 'x': pass
        F = [B[g][s] for g in G if s in B[g]]
        if not F or (s % 64 and s < 30560): continue
        a = np.array(F); print(f"   {s} n {len(a)}: {np.mean(a[:, 8] > 0):.3f} / {np.mean(a[:, 1] == 0):.3f} / {np.mean(a[:, 4] != 0):.3f} / {np.mean([defect(f) for f in F]):.3f}")
# where does the bigoff tile sit and what is it, in cases at 30688: values of bigoff
a = np.array([B[g][30688] for g in c0 if 30688 in B[g]]); print("uni6x-stage cases at 30688, bigoff counts:", collections.Counter(a[:, 8]))
a = np.array([B[g][30720] for g in c0 if 30720 in B[g]]); print("uni6x-stage cases at 30720, bigoff counts:", collections.Counter(a[:, 8]), " chain:", sorted(collections.Counter(a[:, 2]).items()))
a = np.array([B[g][30720] for g in ctrl if 30720 in B[g]]); print("controls at 30720, chain:", sorted((k, round(v / len(a), 3)) for k, v in collections.Counter(a[:, 2]).items()))
