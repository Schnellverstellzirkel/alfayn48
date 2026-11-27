# layout lists for minifree --only: frames as sets of block cells
import itertools, sys
K = int(sys.argv[1]); fam = sys.argv[2]
def s(m): return '/'.join(''.join('X' if (m >> (4*r+c)) & 1 else '.' for c in range(4)) for r in range(4))
def cells(lst): return sum(1 << c for c in lst)
def kept(core):
    out = set(); rest = [c for c in range(16) if c not in core]
    for ex in itertools.combinations(rest, K - len(core)): out.add(cells(list(core) + list(ex)))
    return out
if fam == 'rowfrozen': L = {cells([0,1,2,3] + [7,6,5,4][:K-4])}
elif fam == 'rowfloat': L = kept([0,1,2,3])
elif fam == 'blockfrozen': L = {cells([0,1,4,5,2,6,8,9][:K])}
elif fam == 'blockfloat': L = kept([0,1,4,5,2,6]) | kept([0,1,4,5,8,9])
elif fam == 'block2x2': L = kept([0,1,4,5])
elif fam == 'corner': L = kept([0])
print(','.join(s(m) for m in sorted(L)))
