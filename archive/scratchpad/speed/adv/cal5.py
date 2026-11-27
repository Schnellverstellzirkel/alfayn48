# cal5.py: the live player's real win from uni6x list-exit afterstates by 64-wide band of tile sum, 30720 to 32848, from both pools
# (exitpool: drawn over all occurrences of 30720 to 31743; exitpool2: up to 400 a band, drawn over the occurrences of each band; inside
# a band both are draws over the same occurrences). Writes bands64.txt as "LO HI V N SE" by rename from a temp file.
import os, numpy as np
O = "/mnt/steamlibrary/g2048math/u6log/cal/"
def load(n):
    y = np.fromfile(O + n + ".bin.y", dtype="<u8"); w = np.array([int(l.split()[0]) for l in open(O + n + ".out")], dtype=float); assert len(w) == len(y), (n, len(w), len(y)); return y, w
ys, ws = zip(load("exitpool"), load("exitpool2")); y = np.concatenate(ys); w = np.concatenate(ws)
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); s = np.where(nib > 0, 1 << nib, 0).sum(0)
L = ["# architecture agent 2026-11-26: the live player's real win (plain, one game a draw) from uni6x list-exit afterstates, one new tile",
     "# each, by tile sum of the exit afterstate; draws over the occurrences in the 12,000 traced live games from empty (bases of seeds 1 to 3)",
     f"# pools u6log/cal/exitpool (4,000) and exitpool2 ({len(ws[1])}); all {len(w)} games: {w.mean():.4f}", "# LO HI V N SE"]
for lo in range(30720, 32849, 64):
    m = (s >= lo) & (s <= lo + 63); n = int(m.sum())
    if n == 0: L.append(f"# {lo} {lo + 63}: no exit drawn"); continue
    v = w[m].mean(); L.append(f"{lo} {lo + 63} {v:.4f} {n} {np.sqrt(max(v * (1 - v), 1e-9) / n):.4f}")
open(O + "bands64.txt.tmp", "w").write("\n".join(L) + "\n"); os.rename(O + "bands64.txt.tmp", O + "bands64.txt"); print("\n".join(L))
