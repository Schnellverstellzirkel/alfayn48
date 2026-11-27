#!/usr/bin/env python3
"""Live rate of the restarted games of a trainer log: 32768 made / (32768 made + died before it), by time window.
Usage: liverate.py runs/NAME.log [window seconds]"""
import sys
w = float(sys.argv[2]) if len(sys.argv) > 2 else 600.0
rows = []
for l in open(sys.argv[1]):
    p = l.strip().split(',')
    if len(p) >= 15 and p[0].replace('.', '').isdigit():
        rows.append((float(p[0]), int(p[1]), int(p[12]), int(p[13]), int(p[14])))
if rows:
    k0 = 0; t0 = 0.0; m0 = 0
    while k0 < len(rows):
        k1 = k0
        while k1 < len(rows) and rows[k1][0] < t0 + w: k1 += 1
        seg = rows[k0:k1]
        if seg:
            made = sum(r[2] for r in seg); died = sum(r[3] for r in seg); cor = sum(r[4] for r in seg)
            mv = seg[-1][1] - m0; m0 = seg[-1][1]
            n = made + died
            print(f"{t0:7.0f}-{t0 + w:7.0f} s | {mv / 1e6:9.1f} M moves | made {made:6d} died {died:6d} | rate {100.0 * made / max(n, 1):6.2f}% +- {100.0 * (made * died / max(n, 1) ** 3) ** 0.5:4.2f} | corrections {cor}")
        k0 = k1; t0 += w
