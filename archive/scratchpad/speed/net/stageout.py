"""stageout.py PRE ARM: stagecmp.py (networks agent) read from --out files instead of traces. Per stage of f94's layout, the share
of games that enter it and of those the share that reach the next boundary (a won game counts through every stage), arm against base,
over every seed N/PRE_ARM_SEED.out that has N/PRE_base_SEED.out. Column 0 of --out is the win, the last column the tile sum at the end."""
import sys, glob, os, numpy as np
N = os.path.dirname(os.path.abspath(__file__)); pre, arm = sys.argv[1], sys.argv[2]
B = [0, 16384, 24576, 28672, 30720, 31744, 32256, 32512, 32768]
# a lost game can end with a tile sum of 32768 or more (no 32768 tile): it counts as lost in the last stage
def ends(f): return [32768 if l.split()[0] == '1' else min(int(l.split()[-1]), 32767) for l in open(f)]
g0, g1 = [], []
for fb in sorted(glob.glob(f'{N}/{pre}_{arm}_*.out')):
    fa = f'{N}/{pre}_base_' + fb.rsplit('_', 1)[1]
    if os.path.exists(fa): g0 += ends(fa); g1 += ends(fb)
if not g0: sys.exit(0)
g0, g1 = np.array(g0), np.array(g1); print(f"{pre} {arm}: {len(g0)} pairs; win {100*np.mean(g0>=32768):.2f}% and {100*np.mean(g1>=32768):.2f}%")
for a, b in zip(B[:-1], B[1:]):
    r = []
    for g in (g0, g1): n = (g >= a).sum(); p = (g >= b).sum() / max(n, 1); r.append((n, p, np.sqrt(p * (1 - p) / max(n, 1))))
    if r[0][0] < 20: continue
    print(f"  stage {a:5}-{b:5}: base {r[0][0]:5} in, {100*r[0][1]:6.2f}% through | arm {r[1][0]:5} in, {100*r[1][1]:6.2f}% | arm - base {100*(r[1][1]-r[0][1]):+6.2f} +- {100*np.hypot(r[0][2], r[1][2]):5.2f}")
