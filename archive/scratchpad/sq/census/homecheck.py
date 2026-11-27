#!/usr/bin/env python3
# homecheck.py POOL_V POOL_END HEX: the home codes of a pool (0 death, 1 home, 2 away) against blku's rule on the stop boards:
# fits(b, pattern8(HEX)), the 8 turns of the pattern, each with the mask of its non-empty cells.
import sys, numpy as np
sys.argv, A = ['x'], sys.argv
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census/gate.py').read().split("N = 'LRUD'")[0])
v = np.fromfile(A[1], 'u1'); e = np.fromfile(A[2], '<u8'); p = int(A[3], 16)
pats = []
for k in range(8):
    q = fsym(p, k); m = sum(15 << (4 * i) for i in range(16) if (q >> (4 * i)) & 15); pats.append((m, q))
mine = np.array([0 if b == 0 else (1 if any(int(b) & m == q for m, q in pats) else 2) for b in e])
print(f"{len(v)} exits; codes {np.bincount(v, minlength=3).tolist()}; blku rule {np.bincount(mine, minlength=3).tolist()}; disagree {(mine != v).sum()}")
