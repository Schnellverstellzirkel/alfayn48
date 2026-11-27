#!/usr/bin/env python3
"""Deaths by rung from the per-game lines of src/bin/luck.rs (last column: the tile sum of the last board).
Usage: rungs.py FILE [FILE ...]
For each level S (30720, 31744, 32256, 32512, 32640, 32704, 32736, 32766) it prints the share of the games that reach
S, and the share of those that also reach the next level (the last line: that make the 32768). A game reaches S when
it won or when its last board has a tile sum of S or more."""
import sys, numpy as np
LV = [30720, 31744, 32256, 32512, 32640, 32704, 32736, 32766]
for f in sys.argv[1:]:
    D = np.loadtxt(f, ndmin=2)
    if D.shape[1] % 2 == 0: print(f, "has no last-board column"); continue
    won = D[:, 0] > 0; fs = D[:, -1]; n = len(D)
    print(f"{f}: {n} games, {100 * won.mean():.2f}% make the 32768")
    reach = [(won | (fs >= s)) for s in LV] + [won]
    for i, s in enumerate(LV):
        a, b = reach[i].sum(), reach[i + 1].sum()
        nxt = LV[i + 1] if i + 1 < len(LV) else "the 32768 tile"
        if a == 0: continue
        p = b / a
        print(f"  from {s}: reached by {100 * a / n:6.2f}% | {100 * p:6.2f}% +- {100 * np.sqrt(p * (1 - p) / a):.2f} go on to {nxt}")
