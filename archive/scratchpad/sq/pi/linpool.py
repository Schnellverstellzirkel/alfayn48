# linpool.py PI OUTK K1 K2 ... (Lean 2026-11-27): the lin exit value fitted on the pooled pools of rounds K1, K2, ... (each pool = all
# list-exit occurrences of that round's own games, played out by the live player). Bands from 30720 cut by exit count (about 400
# each). Two folds split by entry board (the same 11,333 boards in every round): out-of-sample R2 against band-only, calibration in
# 4 bins, and the exits the last round took: predicted (out of sample) against actual. Writes PI/lin{OUTK}.txt.
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat
PI, OUT, KS = sys.argv[1], int(sys.argv[2]), [int(k) for k in sys.argv[3:]]; AW = 0.32
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
Y, G, V, PL, R = [], [], [], [], []
for K in KS:
    r = np.fromfile(f"{PI}/rec{K}.rec", dtype=dt); x = r[r["c"] == 1]; idx = np.random.default_rng(1127012 + K).choice(len(x), min(1600, len(x)), replace=False)
    y = np.fromfile(f"{PI}/pool{K}.bin.y", "<u8"); assert (x["y"][idx] == y).all(); code = np.fromfile(f"{PI}/pool{K}.v", "u1")
    Y.append(y); G.append(x["g"][idx].astype(np.int64)); V.append(np.where(code == 2, AW, code.astype(float))); PL.append(x["pl"][idx]); R.append(np.full(len(y), K))
y, game, val, pl, rnd = map(np.concatenate, (Y, G, V, PL, R)); ts, F = feat.feats(y)
Z = np.stack([np.minimum(F["empty"], 4), F["maxhome"], np.minimum(F["breaks"], 3), F["surv1"]], 1)
ss = np.sort(ts[ts >= 30720]); n = len(ss); k = max(1, int(round(n / 400))); cuts = sorted(set(int(ss[int(i * n / k)]) for i in range(1, k)))
edges = [30720] + cuts + [31233]; top = [(lo, hi - 1) for lo, hi in zip(edges[:-1], edges[1:])]; band = np.searchsorted(np.array(edges[1:]), ts, side="right")
ok = ts >= 30720; nb = len(top)
def X(m, lin=True): D = np.zeros((m.sum(), nb)); D[np.arange(m.sum()), band[m]] = 1; return np.concatenate([D, Z[m]], 1) if lin else D
def fit(m, lin=True): return np.linalg.lstsq(X(m, lin), val[m], rcond=None)[0]
def pred(m, b, lin=True): return np.clip(X(m, lin) @ b, 0, 1)
print(f"rounds {KS}: {ok.sum()} exits ({', '.join(f'round {K} {int((rnd == K).sum())}' for K in KS)}), bands " + ", ".join(f"{lo}-{hi} n {int(((ts >= lo) & (ts <= hi)).sum())} (sums {ts[(ts >= lo) & (ts <= hi)].min()}-{ts[(ts >= lo) & (ts <= hi)].max()})" for lo, hi in top))
h = (game * 2654435761 + 12345) % 1000003 % 2; last = KS[-1]; oosp = np.full(len(y), np.nan)
for f in (0, 1):
    tr, te = ok & (h != f), ok & (h == f); a = val[te]; sst = ((a - a.mean()) ** 2).sum()
    pb, pq = pred(te, fit(tr, False), False), pred(te, fit(tr)); oosp[te] = pq
    print(f"fold {f}: train {tr.sum()}, test {te.sum()}: out-of-sample R2 band-only {1 - ((a - pb) ** 2).sum() / sst:+.3f}, lin {1 - ((a - pq) ** 2).sum() / sst:+.3f}")
    q = np.quantile(pq, [0.25, 0.5, 0.75]); bi = np.searchsorted(q, pq, side="right")
    print("  calibration: " + "; ".join(f"pred {pq[bi == j].mean():.3f} actual {a[bi == j].mean():.3f} (n {int((bi == j).sum())})" for j in range(4) if (bi == j).any()))
for K in KS:
    for who, m in (("taken", ok & (rnd == K) & (pl == 1)), ("untaken", ok & (rnd == K) & (pl == 0))):
        if m.any(): print(f"round {K} {who:7s}: n {int(m.sum())}, out-of-sample predicted {oosp[m].mean():.3f}, actual {val[m].mean():.3f}")
b = fit(ok); print("fit on all: " + ", ".join(f"{lo}-{hi} {b[j]:+.4f}" for j, (lo, hi) in enumerate(top)) + f"; empty {b[nb]:+.5f} corner {b[nb + 1]:+.5f} breaks {b[nb + 2]:+.5f} surv1 {b[nb + 3]:+.5f}")
with open(f"{PI}/lin{OUT}.txt", "w") as o:
    for l in open(f"{PI}/bands0.txt"):
        q = l.split()
        if q and int(q[0]) < 30720: o.write(l if l.endswith("\n") else l + "\n")
    for j, (lo, hi) in enumerate(top): o.write(f"{lo} {hi} {b[j]:.5f} {b[nb]:.5f} {b[nb + 1]:.5f} {b[nb + 2]:.5f} {b[nb + 3]:.5f}\n")
print(f"wrote {PI}/lin{OUT}.txt")
