# data agent 2026-11-25: canonical boards to move with tile sum >= TH from the games whose arrival index (games reaching TH, file order) is even.
# args: TH OUT TRACE...   (keys of real play for the trace-coverage test; the odd games are the test set)
import numpy as np, sys
TH = int(sys.argv[1]); M64 = np.uint64(0xFFFFFFFFFFFFFFFF)
def fsym(b, k):
    if k & 4:
        a = (b & np.uint64(0xF0F00F0FF0F00F0F)) | ((b & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((b & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
        b = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
    if k & 1: b = ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
    if k & 2: b = (b >> np.uint64(48)) | ((b >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((b << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (b << np.uint64(48))
    return b
out = []; ai = 0
for f in sys.argv[3:]:
    d = np.fromfile(f, dtype='<u8'); s = np.zeros(len(d), np.int64)
    for i in range(16):
        e = ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, np.left_shift(1, e), 0); del e
    z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    for a, b in zip(st, en):
        if b - a < 2: continue
        bs = d[a:b:2]; ss = s[a:b:2]
        if not (ss >= TH).any(): continue
        k = ai; ai += 1
        if k % 2 == 0: out.append(bs[ss >= TH - 64])
    del d, s
x = np.concatenate(out); c = x.copy()
for k in range(1, 8): c = np.minimum(c, fsym(x, k))
c = np.unique(c); c.astype('<u8').tofile(sys.argv[2]); print(ai, 'games reach', TH, ';', len(x), 'boards from the even ones,', len(c), 'canonical keys')
