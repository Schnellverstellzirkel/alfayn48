# calib.py PI K (Lean 2026-11-27, coordinator 04:40): the solve's exit model against the real outcome on round K's pool. Model = the
# --exitval file round K was solved with (PI/lin{K}.txt, else the sums1 bands{K}.txt), evaluated on each pool exit as blkud does.
# Per band and for taken (played) and untaken exits: mean predicted value against mean actual value, with counts; the taken exits
# above 30804 (the range with no round 0 data) are counted apart. Then the paired result of play{K} against the control live0.
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
PI, K = sys.argv[1], int(sys.argv[2]); AW = 0.32
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(f"{PI}/rec{K}.rec", dtype=dt); x = r[r["c"] == 1]; rng = np.random.default_rng(1127012 + K)
idx = rng.choice(len(x), min(1600, len(x)), replace=False); y = np.fromfile(f"{PI}/pool{K}.bin.y", "<u8"); assert (x["y"][idx] == y).all()
pl = x["pl"][idx]; code = np.fromfile(f"{PI}/pool{K}.v", "u1"); val = np.where(code == 2, AW, code.astype(float))
ts, F = feat.feats(y); f4 = np.stack([np.minimum(F["empty"], 4), F["maxhome"], np.minimum(F["breaks"], 3), F["surv1"]], 1)
mf = f"{PI}/lin{K}.txt" if os.path.exists(f"{PI}/lin{K}.txt") else f"{PI}/bands{K}.txt"; pred = np.full(len(y), np.nan)
for l in open(mf):
    q = l.split(); lo, hi, a = int(q[0]), int(q[1]), float(q[2]); m = (ts >= lo) & (ts <= hi)
    pred[m] = np.clip(a + f4[m] @ np.array(list(map(float, q[3:7]))), 0, 1) if len(q) >= 7 else a * F["surv1"][m]
print(f"round {K}: model {mf}, {len(y)} pool exits, {int(pl.sum())} taken")
for name, m0 in (("30720-30779", (ts >= 30720) & (ts <= 30779)), ("30780-30804", (ts >= 30780) & (ts <= 30804)), ("30805-31232", (ts >= 30805) & (ts <= 31232))):
    for who, m in (("taken", m0 & (pl == 1)), ("untaken", m0 & (pl == 0))):
        n = int(m.sum())
        if n: print(f"  {name} {who:7s}: n {n:4d}, predicted {pred[m].mean():.3f}, actual {val[m].mean():.3f}, success {np.mean(code[m] > 0):.3f}" + (f" (n < 300, success 95% interval {max(0, np.mean(code[m] > 0) - 1.96 * np.sqrt(np.mean(code[m] > 0) * (1 - np.mean(code[m] > 0)) / n)):.3f} to {min(1, np.mean(code[m] > 0) + 1.96 * np.sqrt(np.mean(code[m] > 0) * (1 - np.mean(code[m] > 0)) / n)):.3f})" if n < 300 else ""))
m = pl == 1
if m.any(): print(f"  all taken: n {int(m.sum())}, predicted {pred[m].mean():.3f}, actual {val[m].mean():.3f}; untaken: predicted {pred[~m].mean():.3f}, actual {val[~m].mean():.3f}")
def won(p): return np.array([l.startswith('1') for l in open(p)], np.int8)
h, c = won(f"{PI}/play{K}.out"), won(f"{PI}/live0.out"); d = h - c; n = len(d)
print(f"paired play{K} minus control live0: {100 * d.mean():+.2f} +- {100 * d.std(ddof=1) / np.sqrt(n):.2f} points (hybrid {h.mean():.4f}, control {c.mean():.4f}); won by the hybrid only {int((d == 1).sum())}, by the control only {int((d == -1).sum())}")
g = np.unique(x["g"][x["pl"] == 1])
if len(g): print(f"  games with a taken exit at 30720+: {len(g)}; hybrid {h[g].mean():.3f}, control {c[g].mean():.3f} on the same boards (bar 0.848 in round 0), paired {100 * (h[g] - c[g]).mean():+.1f} +- {100 * (h[g] - c[g]).std(ddof=1) / np.sqrt(max(len(g), 2)):.1f} points")
lo = f"{PI}/rec{K}lo.rec"
if os.path.exists(lo):
    r2 = np.fromfile(lo, dtype=dt); x2 = r2[(r2["c"] == 1)]; t2 = x2[x2["pl"] == 1]
    print(f"  exits at 30592-30719: {len(x2)} occurrences, {len(t2)} taken in {len(np.unique(t2['g']))} games")
