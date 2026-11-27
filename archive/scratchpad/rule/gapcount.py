# gapcount.py TRACE: share of boards to move (tile sum 16384+) whose large tiles (2048 and up) leave an absent level between two present
# ones, the gap above any stage target (the domain where a shift above the gap keeps the target in place), by tile-sum band
import numpy as np, sys
d = np.fromfile(sys.argv[1], '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
idx = np.concatenate([np.arange(a, b - 1, 2) for a, b in zip(st, z)]); B = d[idx]
C = np.stack([((B >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
s = np.where(C > 0, 1 << C.astype(np.int64), 0).sum(1); keep = s >= 16384; C = C[keep]; s = s[keep]
pres = np.stack([(C == v).any(1) for v in range(11, 15)], 1)   # 2048, 4096, 8192, 16384
gap = np.zeros(len(C), bool)
for g in range(1, 3):
    gap |= ~pres[:, g] & pres[:, :g].any(1) & pres[:, g + 1:].any(1)
print(f"{len(C)} boards with tile sum 16384+: a gap between large tiles on {100 * gap.mean():.2f}%")
for lo, hi in ((16384, 24576), (24576, 28672), (28672, 30720), (30720, 31744), (31744, 40000)):
    r = (s >= lo) & (s < hi); print(f"  {lo} to {hi - 1}: {r.sum()} boards, gap {100 * gap[r].mean():.2f}%")
