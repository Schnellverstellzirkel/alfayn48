# jam (Lean 2026-11-27): when does the case board fall behind on empty cells at equal tile sum, who moved there, and the spawns
import collections, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
grp = {int(a): b for a, b in (l.split() for l in open(f'{L}/decs_groups.txt'))}
dec = {int(l.split()[0]): int(l.split()[2]) for l in open(f'{L}/onset_dec.txt')}
rows = collections.defaultdict(list)
for fn in ('decs0.txt', 'decs.txt'):
    for l in open(f'{L}/{fn}'):
        p = l.split(); g = int(p[0])
        if grp[g] == 'c1': continue
        b, y = int(p[6], 16), int(p[7], 16)
        rows[g].append((int(p[2]), int(p[3]), int(p[4]), sum(1 for i in range(16) if not (b >> (4 * i)) & 15), b, y))
for g in rows: rows[g].sort()
# controls' empty-cell distribution per tile sum (pooled +-4)
E = collections.defaultdict(list)
for g, r in rows.items():
    if grp[g] == 'ctrl':
        for x in r: E[x[1]].append(x[3])
q10 = {s: np.percentile(sum((E.get(t, []) for t in range(s - 4, s + 5, 2)), []), 10) for s in range(28672, 30852, 2) if sum(len(E.get(t, [])) for t in range(s - 4, s + 5, 2)) > 200}
mean = {s: np.mean(sum((E.get(t, []) for t in range(s - 4, s + 5, 2)), [])) for s in q10}
# spawns: 4-spawn share in windows, cases vs controls
def spawns(r):
    out = []
    for a, b in zip(r, r[1:]):
        if b[0] != a[0] + 1: continue
        d = [((b[4] >> (4 * i)) & 15) for i in range(16) if not (a[5] >> (4 * i)) & 15 and (b[4] >> (4 * i)) & 15]
        if len(d) == 1: out.append((a[1], d[0]))
    return out
for lo, hi in ((28672, 29696), (29696, 30464), (30464, 30592), (30592, 30720), (30720, 30848)):
    o = []
    for nm in ('c0', 'ctrl'):
        sp = [v for g, r in rows.items() if grp[g] == nm for s, v in spawns([x for x in r if lo - 8 <= x[1] < hi + 8]) if lo <= s < hi]
        o.append(f"{nm} {np.mean(np.array(sp) == 2):.4f} of {len(sp)}")
    print(f"4-spawn share {lo}..{hi}: " + ", ".join(o))
# jam onset: the first board after which the empty count stays under the controls' 10th percentile up to the decisive onset
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'search'}
js = []; gap = collections.defaultdict(list)
for g, r in rows.items():
    if grp[g] != 'c0' or g not in dec: continue
    r = [x for x in r if x[0] <= dec[g]]
    if not r or not (30592 <= r[-1][1] < 30848): continue
    low = [x[1] in q10 and x[3] <= q10[x[1]] for x in r]
    j = len(r) - 1
    while j > 0 and low[j - 1]: j -= 1
    js.append((r[-1][1] - r[j][1], r[j][2], r[-1][0] - r[j][0], r[j][1]))
    for x in r[-200:]:
        if x[1] in mean: gap[(r[-1][0] - x[0]) // 10].append(x[3] - mean[x[1]])
js = np.array(js)
print(f"{len(js)} cases with the decisive onset in 30592..30847: the board stays at or under the controls' 10th percentile of empty cells for")
print(f"   median {np.median(js[:, 2]):.0f} moves before the onset (mean {js[:, 2].mean():.1f}, p90 {np.percentile(js[:, 2], 90):.0f}); tile sum at the start of that run: " + ", ".join(f"{k}: {v}" for k, v in sorted(collections.Counter(js[:, 3] // 64 * 64).items())))
print("   source of the move at the start of the run: " + ", ".join(f"{tab[k]} {v}" for k, v in sorted(collections.Counter(js[:, 1]).items())))
print("   empty cells minus the controls' mean at the same sum, by moves before the onset (groups of 10):")
print("   " + ", ".join(f"{10 * k}-{10 * k + 9}: {np.mean(v):+.2f}" for k, v in sorted(gap.items())[:20]))
