#!/usr/bin/env python3
"""curve.py FILE...: deaths by band from a luck --out file. With 71 columns the last column is the tile sum of the
last board. With 70 columns the death band is the last band of 1024 with a nonzero luck."""
import sys, math
EDGES = [0, 2048, 4096, 8192, 16384, 24576, 28672, 30720, 31744, 32256, 32512, 32768, 1 << 30]
for f in sys.argv[1:]:
    rows = [l.split() for l in open(f)]
    n = len(rows); nc = len(rows[0])
    won = sum(int(r[0]) for r in rows); r16 = sum(int(r[1]) for r in rows)
    print(f"{f}: {n} games, {nc} columns, won {100*won/n:.2f}%, reached 16384 {100*r16/n:.2f}%")
    dead = []
    for r in rows:
        if int(r[0]): continue
        if nc == 71: s = int(r[70])
        else:
            la = [float(x) for x in r[4:37]]
            k = max([i for i in range(33) if la[i] != 0.0], default=0); s = k * 1024 + 512
        dead.append((s, int(r[1]), int(r[2])))
    no16 = [d for d in dead if d[1] == 0]
    print(f"  died without a 16384: {len(no16)} = {100*len(no16)/n:.2f}%")
    alive = n
    for lo, hi in zip(EDGES[:-1], EDGES[1:]):
        k = sum(1 for d in dead if lo <= d[0] < hi); k0 = sum(1 for d in dead if lo <= d[0] < hi and d[1] == 0)
        p = k / n; se = math.sqrt(p * (1 - p) / n)
        print(f"  last tile sum {lo:6d} to {min(hi,99999):6d}: {k:5d} deaths = {100*p:5.2f}% +- {100*se:.2f} of all games ({k0} without a 16384) | {100*k/alive:5.2f}% of the games alive at the band start | alive after {100*(alive-k)/n:6.2f}%")
        alive -= k
