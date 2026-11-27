#!/usr/bin/env python3
# bands_s1.py BANDS POOL_Y POOL_V OUT [home]: survivor bands for blkud --exitval sums1. For each band "LO HI V" of BANDS (bands.py output),
# the value is the band's wins (u8 V of each pool exit) over the sum of surv1 (exact one-spawn survival) of its exit afterstates,
# so that band value times surv1, summed over the pool, gives back the pool's wins.
import sys, numpy as np
B = [tuple(float(x) for x in l.split()) for l in open(sys.argv[1])]
y = np.fromfile(sys.argv[2], '<u8'); v = np.fromfile(sys.argv[3], 'u1').astype(float); assert len(y) == len(v)
# a 5th argument "home": V is a code (0 death, 1 target made at home, 2 made away), weighed 1 and 0.5 as the table's --away 0.5
if len(sys.argv) > 5 and sys.argv[5].startswith('home'):  # home or home:AWAY (the weight of an away code, 0.5 by default)
    aw = float(sys.argv[5].split(':')[1]) if ':' in sys.argv[5] else 0.5; print(f"home codes: {np.bincount(v.astype(int), minlength=3).tolist()}, away weight {aw}"); v = np.where(v == 2, aw, v)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def merge(c): return any((i % 4 < 3 and c[i + 1] == c[i]) or (i < 12 and c[i + 4] == c[i]) for i in range(16))
def s1(b):
    c = cells(b); e = [i for i in range(16) if c[i] == 0]
    if len(e) != 1: return 1.0
    return sum(p * merge(c[:e[0]] + [t] + c[e[0] + 1:]) for t, p in ((1, 0.9), (2, 0.1)))
s = np.array([s1(b) for b in y]); ts = np.array([sum(1 << t for t in cells(b) if t) for b in y])
out = []
for lo, hi, val in B:
    i = (ts >= lo) & (ts <= hi)
    out.append((lo, hi, v[i].sum() / s[i].sum() if i.sum() else val))
    print(f"{int(lo)} {int(hi)} n {i.sum()} V {v[i].mean() if i.sum() else float('nan'):.4f} S1 {s[i].mean() if i.sum() else float('nan'):.4f} survivor value {out[-1][2]:.4f}")
z = s < 0.001; print(f"pool {len(y)}: V {v.mean():.4f}; dying exits (surv1 0) {z.sum()} V {v[z].mean() if z.sum() else float('nan'):.3f}; check wins {v.sum():.1f} = {sum((val * s[(ts >= lo) & (ts <= hi)]).sum() for lo, hi, val in out):.1f}")
open(sys.argv[4], 'w').write("".join(f"{int(lo)} {int(hi)} {val:.4f}\n" for lo, hi, val in out))
