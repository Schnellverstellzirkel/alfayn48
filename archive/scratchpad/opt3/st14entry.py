# data agent 2026-11-25: real stage arrivals for the st14 closure: in each game of the r4 traces (board, afterstate pairs, games split by a 0 word),
# the first board to move with tile sum 12288 or more and largest tile 8192. Writes u64 boards.
import numpy as np, sys
out = []; ng = 0; skip = 0
for f in sys.argv[2:]:
    d = np.fromfile(f, dtype='<u8'); s = np.zeros(len(d), np.int64); mx = np.zeros(len(d), np.int64)
    for i in range(16): e = ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, 1 << e, 0); mx = np.maximum(mx, e)
    z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    for a, b in zip(st, en):
        if b - a < 2: continue
        ng += 1; idx = np.flatnonzero((s[a:b:2] >= 12288))
        if len(idx) == 0: continue
        i = a + 2 * idx[0]
        if mx[i] != 13: skip += 1; continue
        out.append(d[i])
r = np.array(out, dtype='<u8'); r.tofile(sys.argv[1])
ts = np.array([sum((1 << int((x >> np.uint64(4 * c)) & np.uint64(15))) if (x >> np.uint64(4 * c)) & np.uint64(15) else 0 for c in range(16)) for x in r[:2000]])
print(f'{ng} games, {len(r)} arrivals at tile sum 12288 or more with an 8192 on top ({skip} games reach 12288 without an 8192), tile sums of the first 2000: {ts.min()} to {ts.max()}, mean {ts.mean():.1f}')
