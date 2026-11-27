# data agent 2026-11-25: our free12 arrivals: in each game of the r4 traces, the first board to move whose four largest tiles are 16384 8192 4096 2048
# and whose other tiles are under 2048 (the record's free12_2048 last stage, valid). args: OUT TRACE...
import numpy as np, sys
out = []; ng = 0
for f in sys.argv[2:]:
    d = np.fromfile(f, dtype='<u8'); c = np.zeros((len(d), 16), np.int8)
    for i in range(16): c[:, i] = ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8)
    ok = (c == 14).sum(1) == 1
    for v in (13, 12, 11): ok &= (c == v).sum(1) == 1
    ok &= (c == 15).sum(1) == 0
    z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    for a, b in zip(st, en):
        if b - a < 2: continue
        ng += 1; idx = np.flatnonzero(ok[a:b:2])
        if len(idx): out.append(d[a + 2 * idx[0]])
    del d, c, ok
r = np.array(out, dtype='<u8'); r.tofile(sys.argv[1])
s = np.zeros(len(r), np.int64)
for i in range(16): e = ((r >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, np.left_shift(1, e), 0)
print(f'{ng} games, {len(r)} arrivals with the walls 16384 8192 4096 2048; tile sum min {s.min()}, median {int(np.median(s))}, max {s.max()}')
