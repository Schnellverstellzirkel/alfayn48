#!/usr/bin/env python3
# bands_split.py BANDS POOL FLAGS OUT_IN OUT_OUT [home:AWAY] (Lean 2026-11-26): survivor bands for dropstat exitpipe, split by the exit's
# destination. POOL.bin.y exit afterstates, POOL.v codes (0 death, 1 home, 2 away, weighed 1 and AWAY), FLAGS u8 per exit (1 = the
# afterstate lies in the next table's family, poolsplit.py). Per band "LO HI ..." of BANDS, each side's value is its wins over its sum of
# surv1, as bands_s1.py; a side with fewer than 30 exits in the band takes the pooled band value. Both files keep the band edges.
import sys, numpy as np
B = [tuple(int(float(x)) for x in l.split()[:2]) for l in open(sys.argv[1]) if l.strip()]
P = sys.argv[2]; y = np.fromfile(P + '.bin.y', '<u8'); v = np.fromfile(P + '.v', 'u1').astype(float); f = np.fromfile(sys.argv[3], 'u1').astype(bool)
assert len(y) == len(v) == len(f)
aw = float(sys.argv[6].split(':')[1]) if len(sys.argv) > 6 else 0.5; v = np.where(v == 2, aw, v); print(f"away weight {aw}; {f.sum()} of {len(y)} exits in the next table's family")
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def merge(c): return any((i % 4 < 3 and c[i + 1] == c[i]) or (i < 12 and c[i + 4] == c[i]) for i in range(16))
def s1(b):
    c = cells(b); e = [i for i in range(16) if c[i] == 0]
    if len(e) != 1: return 1.0
    return sum(p * merge(c[:e[0]] + [t] + c[e[0] + 1:]) for t, p in ((1, 0.9), (2, 0.1)))
s = np.array([s1(b) for b in y]); ts = np.array([sum(1 << t for t in cells(b) if t) for b in y])
oi, oo = [], []
for lo, hi in B:
    a = (ts >= lo) & (ts <= hi); pooled = v[a].sum() / s[a].sum() if a.sum() else 0.0; r = []
    for m, out, lab in ((a & f, oi, 'in'), (a & ~f, oo, 'out')):
        val = v[m].sum() / s[m].sum() if m.sum() >= 30 else pooled; out.append((lo, hi, val))
        r.append(f"{lab} n {m.sum():5d} W {v[m].mean() if m.sum() else float('nan'):.4f} value {val:.4f}{' (pooled)' if m.sum() < 30 else ''}")
    print(f"{lo} {hi} pooled n {a.sum()} value {pooled:.4f} | " + ' | '.join(r))
chk = sum((val * s[(ts >= lo) & (ts <= hi) & f]).sum() for lo, hi, val in oi) + sum((val * s[(ts >= lo) & (ts <= hi) & ~f]).sum() for lo, hi, val in oo)
print(f"check wins {v.sum():.1f} = {chk:.1f} (equal unless a side took the pooled value)")
for fn, o in ((sys.argv[4], oi), (sys.argv[5], oo)): open(fn, 'w').write("".join(f"{lo} {hi} {val:.4f}\n" for lo, hi, val in o))
