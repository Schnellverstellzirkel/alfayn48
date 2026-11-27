# corner-leave census (Lean 2026-11-27): the first move of each game that takes the 16384 from a corner to a non-corner cell
import collections, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'no table'}
W = int(sys.argv[1]) if len(sys.argv) > 1 else 4; T = int(sys.argv[2]) if len(sys.argv) > 2 else 9
rows = [l.split() for l in open(f'{L}/cleave.txt')]
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
r12 = {r[0] for r in ho if r[2] in (0, 1) and r[4] == 1 and r[6] > 0 and r[7] == 0}
def stage(s):
    for lo, nm in ((32640, 'sq8y 32640+'), (31744, 'uni8q 31744'), (30720, 'uni6x 30720'), (28928, 'st11k 28928'), (26880, 'st12i 26880'), (23552, 'st13c 23552'), (0, 'before 23552')):
        if s >= lo: return nm
mwi = {2: 12, 4: 13, 8: 14}[W]
G = len(rows); nl = [r for r in rows if r[3] != '0']; no = [r for r in rows if r[3] == '0']
print(f"{G} games with a 16384; no corner leave in {len(no)} (win {sum(int(r[1]) for r in no) / max(1, len(no)):.3f}); a first leave in {len(nl)} (win {sum(int(r[1]) for r in nl) / len(nl):.3f}); build = a merge making 2^{T} or more in the next {W} moves")
def kind(r):
    if r[6] == '0': return 'forced'
    return 'build' if int(r[mwi]) >= T else 'no build'
c = collections.defaultdict(lambda: [0, 0, 0, 0])
for r in nl:
    k = (stage(int(r[3])), kind(r)); c[k][0] += 1; c[k][1] += int(r[1]); c[k][2] += int(r[0]) in r12; c[k][3] += r[7] == '1'
order = ['before 23552', 'st13c 23552', 'st12i 26880', 'st11k 28928', 'uni6x 30720', 'uni8q 31744', 'sq8y 32640+']
print(f"   {'stage of the first leave':16s} {'kind':9s} games   win   later rank 1-2   back in a corner")
for st in order:
    for kd in ('build', 'no build', 'forced'):
        if (st, kd) in c: n, w, q, b = c[(st, kd)]; print(f"   {st:16s} {kd:9s} {n:6d} {w / n:6.3f} {q:6d} ({q / n:.3f}) {b / n:8.3f}")
print("   who chose the no-build leaves, by stage:")
for st in order:
    cc = collections.Counter(tab[int(r[4])] for r in nl if stage(int(r[3])) == st and kind(r) == 'no build')
    if cc: print(f"      {st:16s} " + ", ".join(f"{k} {v}" for k, v in cc.most_common()))
print(f"   rank 1-2 games: {len(r12)}; their first leave: " + ", ".join(f"{k} {v}" for k, v in collections.Counter((stage(int(r[3])), kind(r)) if r[3] != '0' else ('none', '') for r in rows if int(r[0]) in r12).most_common()))
