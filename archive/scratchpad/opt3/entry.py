# data agent 2026-11-25: real arrivals for the uni6x stage: in each game of the r4 traces (board, afterstate pairs, games split by a 0 word),
# the first board to move with tile sum TH or more (argv 1). Writes u64 boards; prints how many have a 16384.
import numpy as np, sys
TH = int(sys.argv[1]); out = []; ng = 0; no14 = 0
for f in sys.argv[3:]:
    d = np.fromfile(f, dtype='<u8'); s = np.zeros(len(d), np.int64); mx = np.zeros(len(d), np.int8)
    for i in range(16):
        e = ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, np.left_shift(1, e), 0); mx = np.maximum(mx, e.astype(np.int8)); del e
    z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    for a, b in zip(st, en):
        if b - a < 2: continue
        ng += 1; idx = np.flatnonzero(s[a:b:2] >= TH)
        if len(idx) == 0: continue
        i = a + 2 * idx[0]; no14 += int(mx[i] != 14); out.append(d[i])
    del d, s, mx
r = np.array(out, dtype='<u8'); r.tofile(sys.argv[2])
print(f'{ng} games, {len(r)} arrivals at tile sum {TH} or more ({no14} without a 16384)')
