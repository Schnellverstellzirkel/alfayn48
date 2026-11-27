# oos.py PI K (Lean 2026-11-27, coordinator 04:15): out-of-sample check of the lin exit value on round K's pool, split by game.
# Model on value (home 1, away 0.32, death 0): band intercepts plus the four features of blku::lin_feats (feat.py, empty capped at 4
# and breaks at 3), clamped to 0..1,
# against band-only (the band mean). Two folds (games split by a seeded hash), each fitted on one half and scored on the other:
# out-of-sample R2 (1 - SSE / SST around the test half's mean) and calibration in 4 bins of the prediction. Then the fit on all exits,
# written as PI/lin{K+1}.txt for blkud --exitval lin (bands under 30720 copied from bands{K}.txt as sums1 lines).
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
PI, K = sys.argv[1], int(sys.argv[2]); AW = 0.32
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(f"{PI}/rec{K}.rec", dtype=dt); x = r[r["c"] == 1]; rng = np.random.default_rng(1127012 + K)
idx = rng.choice(len(x), min(1600, len(x)), replace=False); y = np.fromfile(f"{PI}/pool{K}.bin.y", "<u8"); assert (x["y"][idx] == y).all(), "pool order"
game = x["g"][idx].astype(np.int64); code = np.fromfile(f"{PI}/pool{K}.v", "u1"); val = np.where(code == 2, AW, code.astype(float))
ts, F = feat.feats(y); CAP = {"empty": 4, "breaks": 3}   # the caps of blku::lin_feats: empty at 4 (the pool's maximum), breaks at 3 (value
# by breaks on round 0's pool: 1.00, 0.74, 0.27, then 0.06 and below), so the linear terms do not extrapolate past the data
Z = np.stack([np.minimum(F[k], CAP.get(k, 1e9)) for k in ("empty", "maxhome", "breaks", "surv1")], 1)
B = [l.split() for l in open(f"{PI}/bands{K + 1}.txt") if l.strip()]; top = [(int(q[0]), int(q[1])) for q in B if int(q[0]) >= 30720]
band = np.full(len(y), -1); 
for j, (lo, hi) in enumerate(top): band[(ts >= lo) & (ts <= hi)] = j
ok = band >= 0; nb = len(top)
def design(m): D = np.zeros((m.sum(), nb)); D[np.arange(m.sum()), band[m]] = 1; return D
def fit(m, lin):
    D = design(m); X = np.concatenate([D, Z[m]], 1) if lin else D; beta, *_ = np.linalg.lstsq(X, val[m], rcond=None); return beta
def pred(m, beta, lin):
    D = design(m); X = np.concatenate([D, Z[m]], 1) if lin else D; return np.clip(X @ beta, 0, 1)
h = (game * 2654435761 + 12345) % 1000003 % 2
print(f"round {K}: {ok.sum()} exits in {nb} bands {top}, {len(np.unique(game))} games, halves {int((h == 0).sum())} / {int((h == 1).sum())} exits")
for f in (0, 1):
    tr, te = ok & (h != f), ok & (h == f); res = {}
    for lin in (False, True):
        p = pred(te, fit(tr, lin), lin); a = val[te]; sst = ((a - a.mean()) ** 2).sum(); res[lin] = (1 - ((a - p) ** 2).sum() / sst, p)
    print(f"fold {f}: train {tr.sum()}, test {te.sum()}: out-of-sample R2 band-only {res[False][0]:+.3f}, lin {res[True][0]:+.3f}")
    p = res[True][1]; a = val[te]; q = np.quantile(p, [0.25, 0.5, 0.75]); bi = np.searchsorted(q, p, side="right")
    print("  lin calibration (bins of the prediction): " + "; ".join(f"pred {p[bi == k].mean():.3f} actual {a[bi == k].mean():.3f} (n {int((bi == k).sum())})" for k in range(4)))
beta = fit(ok, True); print("fit on all: band intercepts " + ", ".join(f"{lo}-{hi} {beta[j]:+.4f}" for j, (lo, hi) in enumerate(top)) + f"; empty {beta[nb]:+.5f} corner {beta[nb + 1]:+.5f} breaks {beta[nb + 2]:+.5f} surv1 {beta[nb + 3]:+.5f}")
with open(f"{PI}/lin{K + 1}.txt", "w") as o:
    for q in B:
        lo, hi = int(q[0]), int(q[1])
        if lo < 30720: o.write(f"{lo} {hi} {q[2]}\n")
    for j, (lo, hi) in enumerate(top): o.write(f"{lo} {hi} {beta[j]:.5f} {beta[nb]:.5f} {beta[nb + 1]:.5f} {beta[nb + 2]:.5f} {beta[nb + 3]:.5f}\n")
print(f"wrote {PI}/lin{K + 1}.txt"); print(open(f"{PI}/lin{K + 1}.txt").read().strip().splitlines()[-3:])
