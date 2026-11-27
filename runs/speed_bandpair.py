#!/usr/bin/env python3
"""runs/speed_bandpair.py M LIST_REF LIST..: arms of one stretch from the same boards (runs/speed_band.sh), M games per board.
For every arm: the share of games that arrive, its error from the spread of the boards, the difference to the first arm paired
by board with its error, and the deaths by quarter of the stretch (by the count of moves; 2.2 tile sum per move)."""
import sys, numpy as np
M = int(sys.argv[1]); ref = None
for f in sys.argv[2:]:
    a = np.loadtxt(f, ndmin=2); z = a[:, 0]; n = len(z) // M; v = z[:n * M].reshape(n, M).mean(1)
    if ref is None: ref = v
    m = min(len(v), len(ref)); d = v[:m] - ref[:m]
    dead = a[z == 0]; top = a[:, 2].max() if len(a) else 1; q = np.bincount(np.minimum((4 * dead[:, 2] / max(top, 1)).astype(int), 3), minlength=4) if len(dead) else np.zeros(4, int)
    print(f"{f.split('/')[-1]:28s} {100 * v.mean():6.2f} +- {100 * v.std(ddof=1) / np.sqrt(n):4.2f} | against the first {100 * d.mean():+6.2f} +- {100 * d.std(ddof=1) / np.sqrt(m):4.2f} ({n} boards, {M} games each) | {len(dead)} deaths, by quarter of the longest game {q.tolist()}")
