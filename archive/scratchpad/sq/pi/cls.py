# all corner leaves of the 16384 from 28928 (Lean 2026-11-27), split by purpose, and the leave behind each rank 1-2 exit
import collections, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'no table'}
W = int(sys.argv[1]) if len(sys.argv) > 1 else 4; T = int(sys.argv[2]) if len(sys.argv) > 2 else 9; mwi = {2: 7, 4: 8, 8: 9}[W]
rows = [l.split() for l in open(f'{L}/cleaves.txt')]
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
xs = {}
for r in ho:
    if r[2] in (0, 1) and r[4] == 1 and r[6] > 0 and r[7] == 0: xs[r[0]] = (r[6], r[2])
dec = {}
for i, r in enumerate(rows):
    g, s, bs = int(r[0]), int(r[2]), int(r[11])
    if g in xs and s < xs[g][0] and (bs == 0 or bs > xs[g][0]): dec[g] = i   # the last such leave wins (rows are in move order)
D = set(dec.values())
def stage(s):
    for lo, nm in ((32640, 'sq8y 32640+'), (31744, 'uni8q 31744'), (30720, 'uni6x 30720'), (28928, 'st11k 28928')):
        if s >= lo: return nm
def kind(r): return 'forced' if r[5] == '0' else ('build' if int(r[mwi]) >= T else 'no build')
print(f"{len(rows)} leaves of the 16384 from its corner at tile sum 28928 and up, in {len({r[0] for r in rows})} games; build = a merge making 2^{T} or more in the next {W} moves")
print(f"   rank 1-2 games {len(xs)}; a leave behind the exit found in {len(dec)} (the 16384 does not return to a corner before the exit)")
c = collections.defaultdict(lambda: [0, 0, 0, 0])
for i, r in enumerate(rows):
    k = (stage(int(r[2])), kind(r)); c[k][0] += 1; c[k][1] += int(r[1]); c[k][2] += r[10] != '0'; c[k][3] += i in D
print(f"   {'stage':12s} {'kind':9s}  leaves  game win  back in a corner  behind a rank 1-2 exit")
for st in ('st11k 28928', 'uni6x 30720', 'uni8q 31744', 'sq8y 32640+'):
    for kd in ('build', 'no build', 'forced'):
        if (st, kd) in c: n, w, b, q = c[(st, kd)]; print(f"   {st:12s} {kd:9s} {n:7d} {w / n:9.3f} {b / n:12.3f} {q:10d}")
print("   who chose, leaves below 32640 (no build / build / forced):")
for st in ('st11k 28928', 'uni6x 30720', 'uni8q 31744'):
    for kd in ('no build', 'build', 'forced'):
        cc = collections.Counter(tab[int(r[3])] for r in rows if stage(int(r[2])) == st and kind(r) == kd)
        if cc: print(f"      {st:12s} {kd:9s} " + ", ".join(f"{k} {v}" for k, v in cc.most_common()))
print("   the leaves behind the rank 1-2 exits: " + ", ".join(f"{a} {b} by {t}: {v}" for (a, b, t), v in collections.Counter((stage(int(rows[i][2])), kind(rows[i]), tab[int(rows[i][3])]) for i in D).most_common()))
gap = sorted((xs[int(rows[i][0])][0] - int(rows[i][2])) for i in D)
if gap: print(f"   tile sum from that leave to the exit: median {gap[len(gap) // 2]}, quartiles {gap[len(gap) // 4]} and {gap[3 * len(gap) // 4]}")
