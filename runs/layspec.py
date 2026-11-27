#!/usr/bin/env python3
"""runs/layspec.py NAME G ROW0/ROW1/ROW2/ROW3 [ready ...]: a one-placement spec runs/tbspec/lay_g<G>_<NAME>.txt for the
layout given as four rows of exponents (0 or . = free), and the pool pools/lay_<NAME>.bin of its boards with one
spawned tile (a 2 or a 4 in each free cell): the mean table value over that pool is the value from an empty region
with one random spawn when the 2s are weighted 0.9 (the solver's probe prints the plain mean and the quantiles).
Extra arguments are written as ready lines of placement 0 (cell:exp ...), one line per argument."""
import sys, numpy as np
name, G, rows = sys.argv[1], int(sys.argv[2]), sys.argv[3].split('/')
cells = []
for r in rows:
    for x in r.split(): cells.append(0 if x in ('.', '0') else int(x))
assert len(cells) == 16
b = sum(e << (4 * i) for i, e in enumerate(cells)); chain = sorted([e for e in cells if e], reverse=True)
spec = 'runs/tbspec/lay_g%d_%s.txt' % (G, name)
with open(spec, 'w') as f:
    f.write('%d\n%s\n1 %016x\n' % (G, ' '.join(map(str, chain)), b))
    for a in sys.argv[4:]: f.write('ready 0 %s\n' % a)
pool = [b | (t << (4 * i)) for i in range(16) if cells[i] == 0 for t in (1, 1, 1, 1, 1, 1, 1, 1, 1, 2)]   # nine 2s and one 4 per cell
np.array(pool, dtype=np.uint64).tofile('/mnt/steamlibrary/g2048math/pools/lay_%s.bin' % name)
print(spec, len(pool), 'probe boards')
