# data agent 2026-11-25: union of sorted 9-byte mask files (u64 canonical board, u8 mask), in 64 slices. Canonical boards mostly have a 0 top
# nibble, so the slices are cut at quantiles of the first input (not at the top bits as in unionm9.py, whose first slice held nearly all).
# Boards in more than one input must carry the same mask (exact cuts of the same table). args: OUT IN...
import numpy as np, sys
dt = np.dtype([('b', '<u8'), ('m', 'u1')]); ins = [np.memmap(f, dtype=dt, mode='r') for f in sys.argv[2:]]
def lower(d, v):
    lo, hi = 0, len(d)
    while lo < hi:
        mid = (lo + hi) // 2
        if int(d[mid]['b']) < v: lo = mid + 1
        else: hi = mid
    return lo
K = 64; d0 = ins[0]; cut = sorted(set(int(d0[(len(d0) * i) // K]['b']) for i in range(1, K)))
bnd = [[0] + [lower(d, v) for v in cut] + [len(d)] for d in ins]
o = open(sys.argv[1], 'wb'); n = 0; both = 0; last = -1
for j in range(len(cut) + 1):
    x = np.concatenate([np.array(d[b[j]:b[j + 1]]) for d, b in zip(ins, bnd)])
    x = x[np.argsort(x['b'], kind='stable')]
    dup = np.flatnonzero(np.diff(x['b']) == 0); assert (x['m'][dup] == x['m'][dup + 1]).all(), 'mask differs on a shared board'
    keep = np.ones(len(x), bool); keep[dup + 1] = False; x = x[keep]; both += len(dup)
    if len(x): assert int(x['b'][0]) > last; last = int(x['b'][-1])
    o.write(x.tobytes()); n += len(x); del x
o.close(); print(sys.argv[1], n, 'boards,', round(n * 4.48e-6, 1), 'MB at 4.48 B;', both, 'boards in more than one input')
