#!/usr/bin/env python3
"""runs/tbvert.py SPEC OUT [TOP]: a frame spec with the vertical excursions of its most used placements.
For each of the TOP (default 1) most used placements of SPEC, every placement is added in which each chain tile stays
in its column and the chain tiles of a column keep their order from top to bottom (what a move up or down can do to
the chain and undo). The identities of the chain tiles are safe in this class: a column never exchanges tiles with
another. The new placements are written after the kept ones with count 0, in canonical form (smallest u64 of the 8
symmetries), without duplicates."""
import sys, itertools
spec, out = sys.argv[1], sys.argv[2]; TOP = int(sys.argv[3]) if len(sys.argv) > 3 else 1
L = open(spec).read().split('\n'); G = int(L[0]); chain = L[1]
kept = [(int(x.split()[0]), int(x.split()[1], 16)) for x in L[2:] if x.strip()]
perms = []
for t in range(8):
    p = [0] * 16
    for r in range(4):
        for c in range(4):
            a, b = r, c
            if t & 1: a, b = b, a
            if t & 2: b = 3 - b
            if t & 4: a = 3 - a
            p[4 * r + c] = 4 * a + b
    perms.append(p)
def canon(x):
    big = [((x >> (4 * i)) & 15, i) for i in range(16) if (x >> (4 * i)) & 15]
    best = x
    for p in perms[1:]:
        y = 0
        for e, i in big: y |= e << (4 * p[i])
        best = min(best, y)
    return best
seen = set(c for _, c in kept); new = []
for _, home in kept[:TOP]:
    cols = [[(home >> (4 * (4 * r + c))) & 15 for r in range(4)] for c in range(4)]
    opts = []
    for c in range(4):
        tiles = [e for e in cols[c] if e]                      # top to bottom
        opts.append([rows for rows in itertools.combinations(range(4), len(tiles))])
    for choice in itertools.product(*opts):
        x = 0
        for c in range(4):
            tiles = [e for e in cols[c] if e]
            for e, r in zip(tiles, choice[c]): x |= e << (4 * (4 * r + c))
        cx = canon(x)
        if cx not in seen: seen.add(cx); new.append(cx)
with open(out, 'w') as f:
    f.write('%d\n%s\n' % (G, chain))
    for n, c in kept: f.write('%d %016x\n' % (n, c))
    for c in new: f.write('0 %016x\n' % c)
free = 16 - len(chain.split())
print('%s: %d kept placements and %d vertical ones, %.3g states' % (out, len(kept), len(new), (len(kept) + len(new)) * G ** free))
