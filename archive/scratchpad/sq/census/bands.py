#!/usr/bin/env python3
# bands.py IN OUT LO HI: architecture's band lines "LO HI V N SE" (extra columns ignored, '#' comments) to blkud sums lines "LO HI V".
# A band with se above 0.03, or with under 30 exits, is merged with its neighbour of fewer games (n-weighted mean, binomial se) until every band is under 0.03.
# The first band is stretched down to LO and the last up to HI, and each band up to the next one's start, so every tile sum is covered.
import sys, math
b = []
for l in open(sys.argv[1]):
    q = l.split('#')[0].split()
    if len(q) >= 5: b.append([int(q[0]), int(q[1]), float(q[2]), float(q[3])])
b = [x for x in sorted(b) if x[3] > 0]
se = lambda x: math.sqrt(max(x[2] * (1 - x[2]), 1e-4) / x[3]) if x[3] >= 30 else 1.0  # a band under 30 exits always merges
while len(b) > 1:
    i = max(range(len(b)), key=lambda k: se(b[k]))
    if se(b[i]) <= 0.03: break
    j = i - 1 if i == len(b) - 1 or (i > 0 and b[i - 1][3] < b[i + 1][3]) else i + 1
    p, q = sorted([i, j]); x, y = b[p], b[q]; n = x[3] + y[3]
    b[p:q + 1] = [[x[0], y[1], (x[2] * x[3] + y[2] * y[3]) / n, n]]
lo, hi = int(sys.argv[3]), int(sys.argv[4]); b[0][0] = lo; b[-1][1] = hi
for k in range(len(b) - 1): b[k][1] = b[k + 1][0] - 1
with open(sys.argv[2], 'w') as o:
    for x in b: o.write(f"{x[0]} {x[1]} {x[2]:.4f}\n"); print(f"{x[0]} {x[1]} {x[2]:.4f}  n {x[3]:.0f}  se {se(x):.4f}")
