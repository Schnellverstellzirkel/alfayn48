# sep3 (Lean 2026-11-27): the 2048 cascade at 30720 in rank 1-2 games against controls (winfeat3.txt, 30464..32640 by 32, merges of 64+)
import collections, math, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
by = collections.defaultdict(dict)
for r in ho: by[r[0]][r[2]] = r
c0 = {g for g, d in by.items() if 0 in d and d[0][4] == 1 and d[0][6] > 0 and d[0][7] == 0}
c1 = {g for g, d in by.items() if 1 in d and d[1][4] == 1 and d[1][6] > 0 and d[1][7] == 0} - c0
ctrl = {g for g, d in by.items() if 0 in d and d[0][4] == 1 and d[0][6] == 0 and (1 not in d or (d[1][4] == 1 and d[1][6] == 0))}
exs = collections.Counter()
for g in c0: exs[by[g][0][6] // 256 * 256] += 1
print(f"uni6x-stage cases {len(c0)}, uni8q-stage cases {len(c1)}, controls {len(ctrl)}")
print("uni6x-stage exit sums by 256: " + ", ".join(f"{k}: {v}" for k, v in sorted(exs.items())))
B = collections.defaultdict(dict); Mg = collections.defaultdict(list)
for l in open(f'{L}/winfeat3.txt'):
    p = l.split(); g = int(p[1])
    if g not in c0 and g not in c1 and g not in ctrl: continue
    if p[0] == 'b': B[g][int(p[3])] = list(map(int, p[4:]))
    else: Mg[g].append((int(p[3]), int(p[4]), int(p[5]), int(p[6])))
grp = {'c0': c0, 'c1': c1, 'ctrl': ctrl}
# first step where the 16384 is off its corner, by group
for nm, G in grp.items():
    fs = collections.Counter()
    for g in G:
        st = [s for s in sorted(B[g]) if B[g][s][1] == 0]; fs[st[0] // 256 * 256 if st else None] += 1
    print(f"{nm}: first 32-step with the 16384 off its corner (by 256): " + ", ".join(f"{k}: {v}" for k, v in sorted(fs.items(), key=lambda x: (x[0] is None, x[0] or 0))))
# the 2048 cascade: from the first board at 30720 (move k0) to the 2^11 merge; empties at each cascade merge (sum in [30720, 31232))
def casc(g):
    if 30720 not in B[g]: return None
    k0 = B[g][30720][-1]; ms = [m for m in Mg[g] if 30720 <= m[0] < 31232]
    m11 = [m for m in ms if m[1] == 11]
    if not m11: return (k0, None, {})
    k11 = m11[0][3]; em = {}
    for m in ms:
        if m[3] <= k11 and m[1] not in em: em[m[1]] = m[2]
    return (k0, k11 - k0, em)
for nm, G in grp.items():
    cs = [casc(g) for g in G]; cs = [c for c in cs if c]
    done = [c for c in cs if c[1] is not None]; d = np.array([c[1] for c in done])
    s = f"{nm}: cascade reached the 2048 in {len(done)}/{len(cs)}; moves from the first board at 30720 to the 2048 merge: median {np.median(d):.0f}, mean {d.mean():.1f}, p90 {np.percentile(d, 90):.0f}; empty cells before the merge making "
    s += ", ".join(f"{1 << e}: {np.mean([c[2][e] for c in done if e in c[2]]):.2f}" for e in range(6, 12))
    print(s)
# features at 30720 among cornered games with an intact chain, by group, and then the 32-steps
names = ['empty', 'c16', 'chain', 'chainx', 'p8', 'p4', 'row', 'breaks', 'bigoff', 'small', 'smallsum']
def auc(a, b):
    a = np.asarray(a, float); b = np.asarray(b, float); allv = np.concatenate([a, b])
    _, inv, cnt = np.unique(allv, return_inverse=True, return_counts=True); cs = np.cumsum(cnt) - cnt; r = (cs + (cnt - 1) / 2.0)[inv]
    n1, n2 = len(a), len(b); A = (r[:n1].sum() - n1 * (n1 - 1) / 2) / (n1 * n2); return A, (A - 0.5) / math.sqrt((n1 + n2 + 1) / (12 * n1 * n2))
for lab, G in (('uni6x-stage cases', c0), ('uni8q-stage cases', c1)):
    print(f"{lab} against controls, at each 32-step: features with |z| >= 3 (case/control mean, AUC, z)")
    for s in range(30464, 32641, 32):
        a = np.array([B[g][s][:11] for g in G if s in B[g]]); b = np.array([B[g][s][:11] for g in ctrl if s in B[g]])
        if len(a) < 20: continue
        out = []
        for j, nm in enumerate(names):
            A, z = auc(a[:, j], b[:, j])
            if abs(z) >= 3: out.append(f"{nm} {a[:, j].mean():.2f}/{b[:, j].mean():.2f} ({A:.2f},{z:+.1f})")
        if out or s % 256 == 0: print(f"  {s} n {len(a)}/{len(b)}: " + "  ".join(out))
