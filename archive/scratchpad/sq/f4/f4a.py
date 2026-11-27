# f4a.py (Lean 2026-11-27, coordinator 16:10): the feed-cell 4 at chain end 2 in sqX's domain. Data's real afterstates at 32740..32767
# (S/opt3/xv/aft_top.txt: afterstate game k real_cell real_val end_cell end_exp feedmask) with sqX's exact values of the spawn children
# (lean_sq/sqX_xv_probe.txt). Per (afterstate, feed cell) with chain end 2: V2, V4, drop. Step 1: the distribution of the drop.
import numpy as np, collections, pickle
X = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'; L = '/mnt/steamlibrary/g2048math/lean_sq'
V = {}
for l in open(f'{L}/sqX_xv_probe.txt'):
    p = l.split(); v = float(p[1])
    if v == v: V[int(p[0], 16)] = (v, float(p[2]), float(p[3]), float(p[4]), float(p[5]), int(p[6]))
R = []
for l in open(f'{X}/aft_top.txt'):
    p = l.split(); x = int(p[0], 16); g, k, e, ee, fm = int(p[1]), int(p[2]), int(p[5]), int(p[6]), int(p[7])
    em = [j for j in range(16) if (x >> (4 * j)) & 15 == 0]
    for j in em:
        a, b = V.get(x | (1 << (4 * j))), V.get(x | (2 << (4 * j)))
        if a is None or b is None: continue
        R.append((x, g, k, j, (fm >> j) & 1, ee, len(em), a[0], b[0], int(p[3]), int(p[4])))
pickle.dump(R, open(f'{L}/f4_rows.pkl', 'wb'))
R = np.array([(r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8]) for r in R], float); w = 1 / R[:, 5]
m = (R[:, 3] == 1) & (R[:, 4] == 1); d = R[m, 6] - R[m, 7]; ww = w[m]
print(f"{len(R)} (afterstate, cell) pairs; feed with end 2: {m.sum()}, spawn share {ww.sum() / w.sum():.3f}, mean drop {100 * (ww * d).sum() / ww.sum():+.3f} points, V2 {(ww * R[m, 6]).sum() / ww.sum():.4f}")
edges = [-1, -0.2, -0.05, -0.005, 0.005, 0.05, 0.2, 0.5, 0.8, 1.01]
for lo, hi in zip(edges[:-1], edges[1:]):
    k = (d >= lo) & (d < hi); print(f"  drop {lo:+.3f} to {hi:+.3f}: share {ww[k].sum() / ww.sum():.4f}, carries {100 * (ww[k] * d[k]).sum() / ww.sum():+.3f} of the mean; V2 {np.average(R[m, 6][k], weights=ww[k]) if k.any() else 0:.3f} V4 {np.average(R[m, 7][k], weights=ww[k]) if k.any() else 0:.3f}; empty cells mean {np.average(R[m, 5][k], weights=ww[k]) if k.any() else 0:.2f}")
print("by empty cells of the afterstate (feed, end 2):")
for n in range(1, 9):
    k = R[m, 5] == n
    if k.any(): print(f"  {n} empty: share {ww[k].sum() / ww.sum():.4f}, drop {100 * np.average(d[k], weights=ww[k]):+.2f}, V2 {np.average(R[m, 6][k], weights=ww[k]):.3f}")
