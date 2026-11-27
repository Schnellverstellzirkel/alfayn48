# pair0.py (Lean 2026-11-27): the seed-paired round 0 result. Hybrid (PI/play0.out) against the stack4n control (PI/live0.out), the same
# 11,333 entry boards, seed 1127, --stopmore 11, luck_v41c CPU path; success = the first field 1 (the next 2048 made). Then the exits of
# both policies at 30720 to 31232 from their traces (PI/rec0.rec, PI/recC.rec).
import numpy as np
PI = '/mnt/steamlibrary/g2048math/lean_pi'
def won(p): return np.array([l.startswith('1') for l in open(p)], np.int8)
h, c = won(f'{PI}/play0.out'), won(f'{PI}/live0.out'); assert len(h) == len(c) == 11333; d = h - c; n = len(d)
print(f"hybrid {h.mean():.4f}, stack4n control {c.mean():.4f}; paired hybrid minus control {100 * d.mean():+.2f} +- {100 * d.std(ddof=1) / np.sqrt(n):.2f} points")
print(f"boards that differ: {int((d == 1).sum())} won by the hybrid only, {int((d == -1).sum())} by the control only; both {int(((h == 1) & (c == 1)).sum())}, neither {int(((h == 0) & (c == 0)).sum())}")
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
for name in ("recC", "rec0"):
    r = np.fromfile(f"{PI}/{name}.rec", dtype=dt); x = r[r["c"] == 1]; s = x["s"].astype(int); p = x[x["pl"] == 1]; sp = p["s"].astype(int)
    print(f"{'control' if name == 'recC' else 'hybrid '}: {len(x)} exit occurrences, {len(p)} taken in {len(np.unique(p['g']))} games; by 64-band (occurrences/taken): " +
          ", ".join(f"{lo} {int(((s >= lo) & (s < lo + 64)).sum())}/{int(((sp >= lo) & (sp < lo + 64)).sum())}" for lo in range(30720, 31233, 64) if ((s >= lo) & (s < lo + 64)).any()) +
          f"; share of taken at 30784+ {np.mean(sp >= 30784) if len(p) else float('nan'):.3f}")
    if name == "rec0":
        g = np.unique(p["g"]); print(f"  hybrid games with a taken exit: {len(g)}; their hybrid win {h[g].mean():.3f}, control win on the same boards {c[g].mean():.3f}, paired {100 * (h[g] - c[g]).mean():+.1f} +- {100 * (h[g] - c[g]).std(ddof=1) / np.sqrt(len(g)):.1f} points")
