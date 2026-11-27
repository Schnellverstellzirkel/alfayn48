# fam.py (Lean 2026-11-27, coordinator's squeeze-entry question): every base-trace game (conf a81d905e0877) that reaches tile sum 32640.
# Its first board there is turned so the 16384 is in cell 0 and the 8192 in cell 1 (when such a turn exists), then classed:
# A snake (top row 16384 8192 4096 2048, second row 256 512 1024 under it, the 1024 under the 2048), B top row whole with another
# second row, K 2x2 block (the four largest in the corner square), C top row broken, D the 16384 and 8192 not as a corner pair.
# Per class: share and the 32768 rate. For class C: the tile sum where the top row last stood whole, and which tile left it.
import numpy as np, glob, collections
M = "/mnt/steamlibrary/g2048math"
P = []
for r in range(4):
    for f in range(2):
        idx = []
        for i in range(16):
            y, x = divmod(i, 4)
            for _ in range(r): y, x = x, 3 - y
            if f: x = 3 - x
            idx.append(4 * y + x)
        P.append(idx)
P = np.array(P)  # P[s][i] = source cell of turned cell i
def nib(b): return np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
def turned(t):  # t (n,16) -> (n,16) turned, ok flag
    out = np.zeros_like(t); ok = np.zeros(len(t), bool)
    for s in range(8):
        u = t[:, P[s]]; m = (~ok) & (u[:, 0] == 14) & (u[:, 1] == 13); out[m] = u[m]; ok |= m
    return out, ok
def cls(t):
    u, ok = turned(t); top = ok & (u[:, 2] == 12) & (u[:, 3] == 11)
    snake = top & (u[:, 7] == 10) & (u[:, 6] == 9) & (u[:, 5] == 8)
    blk = ok & (np.sort(u[:, [0, 1, 4, 5]], 1) == [11, 12, 13, 14]).all(1)
    c = np.where(~ok, "D", np.where(snake, "A", np.where(top, "B", np.where(blk, "K", "C")))); return c, u
rows = []; brk = []; leave = collections.Counter()
for tr in sorted(glob.glob(f"{M}/traces/base/c_a81d905e0877_*.tr")):
    d = np.fromfile(tr, dtype="<u8"); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    won = [l.startswith("1") for l in open(tr[:-3] + ".out")]
    for gi, (a, b) in enumerate(zip(st, z)):
        bd = d[a:b][0::2]; t = nib(bd); s = np.where(t > 0, 1 << t, 0).sum(1); k = np.flatnonzero(s >= 32640)
        if not len(k): continue
        k = k[0]; c, u = cls(t[k:k + 1]); rows.append((c[0], won[gi]))
        if c[0] == "C":
            lo = max(0, k - 600); cc, uu = cls(t[lo:k + 1]); whole = np.flatnonzero((cc == "A") | (cc == "B"))
            if len(whole):
                j = whole[-1]; brk.append(int(s[lo + j + 1]) if lo + j + 1 <= k else int(s[k]))
                v = uu[j + 1] if j + 1 < len(uu) else uu[j]; w = uu[j]
                leave[tuple(int(x) for x in v[:4])] += 1
            else: brk.append(-1)
n = len(rows); print(f"{n} games reach 32640; 32768 overall {np.mean([w for _, w in rows]):.4f}")
for c in "ABKCD":
    w = np.array([w for k, w in rows if k == c], float)
    if len(w): print(f"  class {c}: {len(w)} ({len(w)/n:.3f}), 32768 {w.mean():.4f} +- {np.sqrt(w.mean()*(1-w.mean())/len(w)):.4f}")
b = np.array([x for x in brk if x > 0]); print(f"class C, tile sum where the top row first broke for good: quartiles {np.quantile(b, [0.1, 0.25, 0.5, 0.75, 0.9]).tolist()}, never whole in the last 600 moves {sum(x < 0 for x in brk)}")
for lo, hi in ((0, 31744), (31744, 32256), (32256, 32512), (32512, 32640), (32640, 99999)):
    print(f"  broke at {lo}-{hi}: {int(((b >= lo) & (b < hi)).sum())}")
print("  top row right after the break (16384 8192 . .), most common:", leave.most_common(6))
