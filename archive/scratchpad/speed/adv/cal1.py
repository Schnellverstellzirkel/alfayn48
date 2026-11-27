# cal1.py REC [POOL_OUT N SEED]: x19x calibration on uni6x's window from archcal trace records (24 bytes: u64 y, u32 game, f32 V,
# u8 class 0 inside 1 list exit 2 cap exit 3 target, u8 played, u8 won, u8 d, u32 tile sum of the board). P = V / (1,032,768 + S_w(y)),
# S_w(y) = 425,984 - sum over tiles of v (log2 v - 1). With POOL_OUT: N exit afterstates drawn uniformly over their occurrences,
# one new tile each (2 with 0.9, 4 with 0.1, uniform empty cell), written as a pool, with POOL_OUT.p (f32 P of the exit afterstate).
import sys, numpy as np
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(sys.argv[1], dtype=dt); print(f"cal1: {len(r)} records, {len(np.unique(r['g']))} games")
nib = np.stack([(r["y"] >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64)
sc = np.where(nib > 0, (1 << nib) * (nib - 1), 0).sum(0); sw = 425984 - sc; P = r["v"].astype(np.float64) / (1032768 + sw)
has14 = (nib == 14).any(0); print(f"cal1: afterstates with a 16384: {has14.mean():.4f}; S_w median {np.median(sw):.0f} (10% {np.percentile(sw, 10):.0f}, 90% {np.percentile(sw, 90):.0f}); P range {P.min():.3f} to {P.max():.3f}")
def table(sel, name):
    p, w, g = P[sel], r["w"][sel].astype(float), r["g"][sel]
    print(f"cal1: {name}: {sel.sum()} afterstates in {len(np.unique(g))} games: mean P {p.mean():.4f}, real win {w.mean():.4f}, P - win {p.mean() - w.mean():+.4f}")
    edges = [0, .5, .6, .7, .75, .8, .85, .9, .95, 1.01, 9]
    for lo, hi in zip(edges[:-1], edges[1:]):
        m = (p >= lo) & (p < hi)
        if m.sum() < 50: continue
        gs = g[m]; u, inv = np.unique(gs, return_inverse=True)
        d = np.bincount(inv, weights=(p[m] - w[m])); k = np.bincount(inv); se = np.sqrt(((d - k * (p[m] - w[m]).mean()) ** 2).sum()) / m.sum()   # games as clusters
        print(f"   P {lo:.2f} to {hi:.2f}: {m.sum():8d} afterstates, {len(u):5d} games, mean P {p[m].mean():.4f}, real win {w[m].mean():.4f}, P - win {p[m].mean() - w[m].mean():+.4f} +- {se:.4f}")
pl = r["pl"] == 1
table(pl, "played afterstates")
first = pl & np.r_[True, r["g"][1:] != r["g"][:-1]]; table(first, "the first played afterstate of each game in the window (one a game)")
for c, nm in ((0, "inside"), (1, "list exit"), (2, "cap exit"), (3, "target")): print(f"cal1: class {nm}: {(r['c'] == c).sum()} afterstates, played {((r['c'] == c) & pl).sum()}, mean P {P[r['c'] == c].mean() if (r['c'] == c).any() else float('nan'):.4f}")
# exit against the played move on the same board (a board = a run of records with the same game and tile sum)
key = r["g"].astype(np.int64) * 65536 + r["s"].astype(np.int64); new = np.r_[True, key[1:] != key[:-1]]; bid = np.cumsum(new) - 1
pp = np.full(bid.max() + 1, np.nan); pp[bid[pl]] = P[pl]; ex = r["c"] == 1
dx = P[ex] - pp[bid[ex]]; ok = ~np.isnan(dx)
print(f"cal1: list-exit afterstates: P exit - P played on the same board: mean {dx[ok].mean():+.4f}, median {np.median(dx[ok]):+.4f}, exit higher on {(dx[ok] > 0).mean():.4f}; exit P quantiles {np.percentile(P[ex], [10, 50, 90]).round(4)}")
if len(sys.argv) > 2:
    rng = np.random.default_rng(int(sys.argv[4])); idx = rng.choice(np.flatnonzero(ex), int(sys.argv[3]), replace=False); boards = []
    for i in idx:
        y = int(r["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
    np.array(boards, dtype="<u8").tofile(sys.argv[2]); P[idx].astype("<f4").tofile(sys.argv[2] + ".p"); r["y"][idx].tofile(sys.argv[2] + ".y")
    print(f"cal1: pool {sys.argv[2]}: {len(boards)} exit afterstates plus one new tile, mean P {P[idx].mean():.4f}")
