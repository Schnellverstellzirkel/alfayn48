# data agent 2026-11-25: union of sorted 9-byte mask files (u64 canonical board, u8 mask), in 16 passes by the top 4 bits; boards in both must
# carry the same mask (both are exact cuts of the same table). args: OUT IN...
import numpy as np, sys
dt = np.dtype([('b', '<u8'), ('m', 'u1')]); ins = [np.memmap(f, dtype=dt, mode='r') for f in sys.argv[2:]]
# bucket boundaries per input (the files are sorted by board): a bisection on the memmap, so no field is copied
def lower(d, v):
    lo, hi = 0, len(d)
    while lo < hi:
        mid = (lo + hi) // 2
        if int(d[mid]['b']) < v: lo = mid + 1
        else: hi = mid
    return lo
bnd = [[lower(d, j << 60) for j in range(16)] + [len(d)] for d in ins]
o = open(sys.argv[1], 'wb'); n = 0; both = 0
for j in range(16):
    parts = [np.array(d[b[j]:b[j + 1]]) for d, b in zip(ins, bnd)]
    x = np.concatenate(parts); k = np.argsort(x['b'], kind='stable'); x = x[k]
    dup = np.flatnonzero(np.diff(x['b']) == 0); assert (x['m'][dup] == x['m'][dup + 1]).all(), 'mask differs on a shared board'
    both += len(dup); keep = np.ones(len(x), bool); keep[dup + 1] = False; x = x[keep]; o.write(x.tobytes()); n += len(x)
o.close(); print(sys.argv[1], n, 'boards,', round(n * 4.48e-6, 1), 'MB at 4.48 B;', both, 'boards in more than one input')
