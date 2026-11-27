# techniques agent: deaths with a 16384 and no 32768. The chain runs from the largest tile down while each rank is present once.
# It stops at rank v: absent = the next tile is still being built; two or more = the material of the merge is on the board.
import sys, numpy as np, collections
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
C = collections.Counter(); n16 = 0; R = collections.Counter()
for e in z:
    c = ex(d[e-1]); m = max(c)
    if m < 14: continue
    n16 += 1
    if m >= 15: continue
    s = sum(1 << v for v in c if v)
    band = 'a below 29696' if s < 29696 else 'b 29696-31743' if s < 31744 else 'c 31744-32767' if s < 32768 else 'd 32768+'
    v = m
    while v > 1 and c.count(v) == 1: v -= 1
    if c.count(v) >= 2:
        ps = [i for i in range(16) if c[i] == v]; adj = any(j in nb(i) for i in ps for j in ps)
        kind = f'merge material on the board (rank {1<<v}, {"adjacent" if adj else "apart"})'; kind = 'merge material on the board, ' + ('adjacent' if adj else 'apart')
    else:
        kind = 'next tile still to build'; R[(band, 1 << v)] += 1
    C[(band, kind)] += 1
print(n16, 'games with a 16384; deaths as a share of them')
for (b, k), x in sorted(C.items()): print(f"  {b[2:]}: {k}: {x} ({x/n16*100:.2f}%)")
print('  tile being built when the game died:', ', '.join(f"{b[2:]} {t}: {x}" for (b, t), x in sorted(R.items())))
