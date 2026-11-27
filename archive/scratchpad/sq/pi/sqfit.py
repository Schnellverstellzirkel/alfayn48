# sqfit.py (Lean 2026-11-27, coordinator's sq8y line, step 2): real exit values of sq8y. From dropstat trace2 of sq8y on every live-conf
# trace (lean_sq/recSQ.rec: every legal move of every advised board at 32640 to 32848, class 0 inside, 1 list exit, 2 cap exit,
# 3 the 32768 or the two-1024 cascade; played flag; the game's 32768 win). The exits play takes (class 1 or 2, played): outcome = the
# game's 32768. Features of the exit afterstate: blku::lin_feats (empty capped at 4, corner, non-monotone lines capped at 3, surv1) and
# two squeeze features: pair (two equal tiles of 128 to 1024) and chain (how many of 256, 512, 1024 stand on the board). Bands cut by
# exit count. Two folds split by game: out-of-sample R2 of band-only and lin, calibration in 4 bins.
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile("/mnt/steamlibrary/g2048math/lean_sq/recSQ.rec", dtype=dt); adv_games = len(np.unique(r["g"]))
print(f"{len(r)} records in {adv_games} games; classes {np.bincount(r['c'], minlength=4).tolist()}; played {int(r['pl'].sum())}, of them classes {np.bincount(r['c'][r['pl'] == 1], minlength=4).tolist()}")
ex = r[((r["c"] == 1) | (r["c"] == 2)) & (r["pl"] == 1)]; gx, first = np.unique(ex["g"], return_index=True); ex1 = ex[first]
print(f"taken exits: {len(ex)} in {len(gx)} games (first exit per game {len(ex1)}); 32768 after the first exit {ex1['w'].mean():.4f}")
t3 = r[(r["c"] == 3) & (r["pl"] == 1)]; print(f"taken terminals (32768 or cascade): {len(t3)} in {len(np.unique(t3['g']))} games, 32768 {t3['w'].mean():.4f}")
y = ex1["y"]; w = ex1["w"].astype(float); game = ex1["g"].astype(np.int64); ts, F = feat.feats(y)
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], 1).astype(int)
pair = np.array([any((row == v).sum() == 2 for v in range(7, 11)) for row in nib]).astype(float); chain = sum((nib == v).any(1) for v in (8, 9, 10)).astype(float)
Z = np.stack([np.minimum(F["empty"], 4), F["maxhome"], np.minimum(F["breaks"], 3), F["surv1"], pair, chain], 1); names = ["empty", "corner", "breaks", "surv1", "pair", "chain"]
for nm, v in zip(names, Z.T):
    print(f"  {nm}: " + "; ".join(f"{k:g}: n {int((v == k).sum())} 32768 {w[v == k].mean():.3f}" for k in np.unique(v)[:6]) if nm != "surv1" else f"  surv1 < 1: n {int((v < 1).sum())} 32768 {w[v < 1].mean():.3f}; = 1: {w[v == 1].mean():.3f}")
for lo, hi in ((32640, 32719), (32720, 32759), (32760, 32775), (32776, 32799), (32800, 32848)):
    m = (ts >= lo) & (ts <= hi); print(f"  exits at {lo}-{hi}: n {int(m.sum())}, 32768 {w[m].mean() if m.any() else float('nan'):.4f}")
ss = np.sort(ts); n = len(ss); k = max(1, int(round(n / 400))); cuts = sorted(set(int(ss[int(i * n / k)]) for i in range(1, k)))
edges = [32640] + cuts + [32849]; band = np.searchsorted(np.array(edges[1:]), ts, side="right"); nb = len(edges) - 1
def X(m, lin=True): D = np.zeros((m.sum(), nb)); D[np.arange(m.sum()), band[m]] = 1; return np.concatenate([D, Z[m]], 1) if lin else D
h = (game * 2654435761 + 12345) % 1000003 % 2
for f in (0, 1):
    tr, te = h != f, h == f; a = w[te]; sst = ((a - a.mean()) ** 2).sum(); out = []
    for lin in (False, True):
        b = np.linalg.lstsq(X(tr, lin), w[tr], rcond=None)[0]; p = np.clip(X(te, lin) @ b, 0, 1); out.append((1 - ((a - p) ** 2).sum() / sst, p))
    print(f"fold {f}: train {tr.sum()}, test {te.sum()}, {nb} bands: out-of-sample R2 band-only {out[0][0]:+.4f}, lin {out[1][0]:+.4f}")
    p = out[1][1]; q = np.quantile(p, [0.25, 0.5, 0.75]); bi = np.searchsorted(q, p, side="right")
    print("  calibration: " + "; ".join(f"pred {p[bi == j].mean():.3f} actual {a[bi == j].mean():.3f} (n {int((bi == j).sum())})" for j in range(4) if (bi == j).any()))
b = np.linalg.lstsq(X(np.ones(len(w), bool)), w, rcond=None)[0]; print("lin on all: " + ", ".join(f"{nm} {b[nb + j]:+.4f}" for j, nm in enumerate(names)) + f"; band intercepts {b[:nb].min():.3f} to {b[:nb].max():.3f}")
