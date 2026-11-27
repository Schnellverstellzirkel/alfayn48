# u8fit.py (Lean 2026-11-27, coordinator's uni8q exit-value candidate): real values of uni8q's list exits. lean_sq/u8exit2.txt (sqexit2
# on uni8q from 31744, base traces): kind 1 = the played afterstate leaves uni8q's list; outcome = the game's 32768. Features of that
# afterstate: blku::lin_feats (empty capped at 4, corner, non-monotone lines capped at 3, surv1) by feat.py. Bands cut by exit count
# (about 400 exits each). Two folds by game: out-of-sample R2 of band-only and lin; calibration. Writes lean_sq/u8lin.txt in blkud's
# --exitval lin format (lo hi A c_empty c_corner c_breaks c_surv1), fitted on all exits.
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
L = [l.split() for l in open("/mnt/steamlibrary/g2048math/lean_sq/u8exit2.txt") if l.split()[2] == "1"]
y = np.array([int(l[8], 16) for l in L], dtype=np.uint64); w = np.array([int(l[1]) for l in L], float); game = np.array([int(l[0]) for l in L])
ts, F = feat.feats(y); Z = np.stack([np.minimum(F["empty"], 4), F["maxhome"], np.minimum(F["breaks"], 3), F["surv1"]], 1)
print(f"{len(w)} list exits, 32768 {w.mean():.4f}; tile sums {np.quantile(ts, [0.1, 0.5, 0.9]).tolist()}")
for lo, hi in ((31744, 32640), (32640, 32760), (32760, 32849)):
    m = (ts >= lo) & (ts < hi); print(f"  exits at {lo}-{hi - 1}: n {int(m.sum())}, 32768 {w[m].mean() if m.any() else float('nan'):.3f}")
for j, nm in enumerate(["empty", "corner", "breaks"]):
    print(f"  {nm}: " + "; ".join(f"{k:g}: n {int((Z[:, j] == k).sum())} {w[Z[:, j] == k].mean():.3f}" for k in np.unique(Z[:, j])))
ss = np.sort(ts); n = len(ss); k = max(1, int(round(n / 400))); cuts = sorted(set(int(ss[int(i * n / k)]) for i in range(1, k)))
edges = [31744] + cuts + [32849]; band = np.searchsorted(np.array(edges[1:]), ts, side="right"); nb = len(edges) - 1
def X(m, lin=True):
    D = np.zeros((m.sum(), nb)); D[np.arange(m.sum()), band[m]] = 1; return np.concatenate([D, Z[m]], 1) if lin else D
h = (game * 2654435761 + 12345) % 1000003 % 2
for f in (0, 1):
    tr, te = h != f, h == f; a = w[te]; sst = ((a - a.mean()) ** 2).sum(); r2 = []
    for lin in (False, True):
        b = np.linalg.lstsq(X(tr, lin), w[tr], rcond=None)[0]; p = np.clip(X(te, lin) @ b, 0, 1); r2.append(1 - ((a - p) ** 2).sum() / sst)
    q = np.quantile(p, [0.25, 0.5, 0.75]); bi = np.searchsorted(q, p, side="right")
    print(f"fold {f}: train {tr.sum()}, test {te.sum()}, bands {edges}: out-of-sample R2 band-only {r2[0]:+.4f}, lin {r2[1]:+.4f}; calibration " + "; ".join(f"{p[bi == j].mean():.3f}/{a[bi == j].mean():.3f}" for j in range(4) if (bi == j).any()))
b = np.linalg.lstsq(X(np.ones(len(w), bool)), w, rcond=None)[0]
with open("/mnt/steamlibrary/g2048math/lean_sq/u8lin.txt", "w") as o:
    for i in range(nb): o.write(f"{edges[i]} {edges[i + 1]} {b[i]:.5f} {b[nb]:.5f} {b[nb + 1]:.5f} {b[nb + 2]:.5f} {b[nb + 3]:.5f}\n")
print("u8lin.txt:"); print(open("/mnt/steamlibrary/g2048math/lean_sq/u8lin.txt").read())
