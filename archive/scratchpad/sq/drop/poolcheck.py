# poolcheck.py NAME BANDS POOL... (Lean 2026-11-27): the pool-selection check of a sums1 band file. For each band "LO HI V" the pool's
# exits in it: count, the tile sums they actually span, deaths (V 0), home (V 1), away (V 2) shares, and the band value the solve used.
# POOL is a prefix with .bin.y (afterstates) and .v (u8) or .out (first field per line). A band under 300 exits gets a 95% interval only.
import sys, numpy as np
name, bf, pools = sys.argv[1], sys.argv[2], sys.argv[3:]
ys, vs = [], []
for p in pools:
    y = np.fromfile(p + '.bin.y', '<u8')
    try: v = np.fromfile(p + '.v', 'u1').astype(int)
    except FileNotFoundError: v = np.array([int(l.split()[0]) for l in open(p + '.out')])
    assert len(y) == len(v), p; ys.append(y); vs.append(v)
y = np.concatenate(ys); v = np.concatenate(vs)
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); ts = np.where(nib > 0, 1 << nib, 0).sum(0)
print(f"{name}: {len(y)} pool exits, codes {np.bincount(v, minlength=3).tolist()}")
for l in open(bf):
    q = l.split()
    if len(q) < 3 or l.startswith('#'): continue
    lo, hi, val = int(q[0]), int(q[1]), float(q[2]); m = (ts >= lo) & (ts <= hi); n = int(m.sum())
    if n == 0: print(f"{lo}-{hi} (width {hi - lo + 1}): no pool exit, value {val:.4f}"); continue
    d, h, a = (np.mean(v[m] == 0), np.mean(v[m] == 1), np.mean(v[m] == 2))
    s = ts[m]; ci = '' if n >= 300 else f" | n < 300: success {1 - d:.3f}, 95% interval {max(0, 1 - d - 1.96 * np.sqrt(d * (1 - d) / n)):.3f} to {min(1, 1 - d + 1.96 * np.sqrt(d * (1 - d) / n)):.3f}"
    print(f"{lo}-{hi} (width {hi - lo + 1}): n {n:4d}, sums {s.min()} to {s.max()} (median {int(np.median(s))}), death {d:.3f} home {h:.3f} away {a:.3f}, band value {val:.4f}{ci}")
