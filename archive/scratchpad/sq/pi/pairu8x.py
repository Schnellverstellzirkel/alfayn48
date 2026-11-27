# pairu8x.py (Lean 2026-11-27): the uni8q exit-value pair. u8x0 = stack5, u8x1 = stack5 with u8x in place of uni8q, the same 31744 entries,
# seed 1127. Paired 32768 difference with SE, gained and lost; calibration: the list exits the arm takes (sqexit2 with u8x on its traces)
# by band, real 32768 against the band value the solve used (u8lin.txt).
import numpy as np
L = "/mnt/steamlibrary/g2048math/lean_sq"
w0 = np.array([l.startswith("1") for l in open(f"{L}/u8x0.out")], float); w1 = np.array([l.startswith("1") for l in open(f"{L}/u8x1.out")], float)
d = w1 - w0; n = len(d); print(f"u8x1 against u8x0 on {n} entries at 31744: 32768 {w1.mean():.4f} against {w0.mean():.4f}, paired {100*d.mean():+.3f} +- {100*d.std(ddof=1)/np.sqrt(n):.3f} points; gained {int((d > 0).sum())}, lost {int((d < 0).sum())}")
B = [l.split() for l in open(f"{L}/u8lin.txt")]; X = [l.split() for l in open(f"{L}/u8x1_exit.txt")]
k = np.array([int(l[2]) for l in X]); s = np.array([sum((1 << ((int(l[8], 16) >> (4 * i)) & 15)) if (int(l[8], 16) >> (4 * i)) & 15 else 0 for i in range(16)) for l in X])  # the exit afterstate; w = np.array([int(l[1]) for l in X], float)
print(f"arm: {len(X)} games in u8x's domain; kinds " + ", ".join(f"{q}: {int((k == q).sum())}" for q in (1, 2, 3, 4, 5)))
for b in B:
    lo, hi, v = int(b[0]), int(b[1]), float(b[2]); m = (k == 1) & (s >= lo) & (s < hi)
    print(f"  taken list exits at {lo}-{hi - 1}: n {int(m.sum())}, real {w[m].mean() if m.any() else float('nan'):.3f} against value {v:.3f}")
