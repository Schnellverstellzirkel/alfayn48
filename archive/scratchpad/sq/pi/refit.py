# refit.py PI K (Lean 2026-11-27): codes of round K's play-outs and the refit of st11k's top exit bands. Code per pool exit: 0 death,
# 1 the first new 2048 made at home (the end board fits bcde, any turn), 2 made away. Band value = wins over the sum of surv1 (home 1,
# away 0.32), as bands_s1.py; the bands 30720-30783 and 30784-31232 of bands$K.txt are replaced, the others kept. Under 300 exits a band
# gets its 95% interval on the success share next to the point; under 30 it keeps its old value.
import sys, numpy as np
PI, K = sys.argv[1], int(sys.argv[2]); AW = 0.32
y = np.fromfile(f"{PI}/pool{K}.bin.y", "<u8"); pl = np.fromfile(f"{PI}/pool{K}.pl", "u1")
won = np.array([l.startswith('1') for l in open(f"{PI}/pool{K}.out")]); assert len(won) == len(y)
d = np.fromfile(f"{PI}/pool{K}.tr", "<u8"); z = np.flatnonzero(d == 0); end = d[z - 1]; assert len(end) == len(y)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
def pat8(p):
    def rot(c): return [c[4 * (3 - (i % 4)) + i // 4] for i in range(16)]
    def flip(c): return [c[4 * (i // 4) + 3 - (i % 4)] for i in range(16)]
    c = cells(p); o = []
    for k in range(8):
        q = c
        for _ in range(k % 4): q = rot(q)
        if k >= 4: q = flip(q)
        o.append((sum(15 << (4 * i) for i in range(16) if q[i]), pack(q)))
    return o
HW = pat8(0xbcde)
code = np.array([0 if not w else (1 if any(int(b) & m == q for m, q in HW) else 2) for w, b in zip(won, end)])
code.astype('u1').tofile(f"{PI}/pool{K}.v")
def merge(c): return any((i % 4 < 3 and c[i + 1] == c[i]) or (i < 12 and c[i + 4] == c[i]) for i in range(16))
def s1(b):
    c = cells(b); e = [i for i in range(16) if c[i] == 0]
    if len(e) != 1: return 1.0
    return sum(p * merge(c[:e[0]] + [t] + c[e[0] + 1:]) for t, p in ((1, 0.9), (2, 0.1)))
sv = np.array([s1(b) for b in y]); ts = np.array([sum(1 << t for t in cells(b) if t) for b in y]); v = np.where(code == 2, AW, code.astype(float))
old = [l.split() for l in open(f"{PI}/bands{K}.txt") if l.strip()]; new = [(int(q[0]), int(q[1]), float(q[2])) for q in old if int(q[0]) < 30720]
print(f"round {K}: {len(y)} pool exits, codes {np.bincount(code, minlength=3).tolist()} (death, home, away)")
# coordinator 01:20: bands from 30720 cut by exit count, about 400 exits each; a band wider than 64 sums stays only if its exits spread across it
top = ts >= 30720; ss = np.sort(ts[top]); n = len(ss); k = max(1, int(round(n / 400)))
cuts = sorted(set(int(ss[int(i * n / k)]) for i in range(1, k))); edges = [30720] + cuts + [31233]
for lo, hi1 in zip(edges[:-1], edges[1:]):
    hi = hi1 - 1; m = (ts >= lo) & (ts <= hi); nb = int(m.sum())
    if nb < 30: print(f"{lo}-{hi}: {nb} exits, too few"); new.append((lo, hi, float('nan'))); continue
    fit = v[m].sum() / sv[m].sum(); p = 1 - np.mean(code[m] == 0); se = np.sqrt(max(p * (1 - p), 1e-9) / nb)
    mp = m & (pl == 1); pp = 1 - np.mean(code[mp] == 0) if mp.any() else float('nan'); span = int(ts[m].max() - ts[m].min()) + 2
    iv = f", success 95% interval {max(0, p - 1.96 * se):.3f} to {min(1, p + 1.96 * se):.3f} (n < 300)" if nb < 300 else f", success {p:.3f} +- {se:.3f}"
    wide = f" | WIDE: {hi - lo + 1} sums wide, exits span {span}" if hi - lo + 1 > 64 and span < (hi - lo + 1) / 2 else ''
    print(f"{lo}-{hi}: n {nb}, sums {ts[m].min()} to {ts[m].max()}, death {np.mean(code[m] == 0):.3f} home {np.mean(code[m] == 1):.3f} away {np.mean(code[m] == 2):.3f}{iv}; played exits {int(mp.sum())} success {pp:.3f}; value {fit:.4f}{wide}")
    new.append((lo, hi, fit))
assert not any(np.isnan(q[2]) for q in new), "a band has too few exits: no bands file written"
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import feat  # coordinator 01:35: within-band spread
feat.analyze(y, (code > 0).astype(int), edges, "success (not a death)"); feat.analyze(y, v, edges, "value (home 1, away 0.32)")
open(f"{PI}/bands{K + 1}.txt", "w").write("".join(f"{lo} {hi} {val:.4f}\n" for lo, hi, val in new)); print(f"wrote {PI}/bands{K + 1}.txt")
