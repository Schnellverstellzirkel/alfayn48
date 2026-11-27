# data agent 2026-11-25: (u64 board, f64 visit, u8 mask) dump -> architecture's 9-byte mask records (u64 canonical board, u8 mask), sorted by board,
# for the boards with visit >= 2^-x. args: DUMP X OUT
import numpy as np, sys
d = np.fromfile(sys.argv[1], dtype=np.dtype([('b', '<u8'), ('w', '<f8'), ('m', 'u1')]))
d = d[d['w'] >= 2.0 ** -float(sys.argv[2])]; o = np.argsort(d['b'], kind='stable'); b = d['b'][o]; m = d['m'][o]
assert (np.diff(b) > 0).all() and m.min() >= 1 and m.max() <= 14
r = np.empty(len(b), dtype=np.dtype([('b', '<u8'), ('m', 'u1')])); r['b'] = b; r['m'] = m; r.tofile(sys.argv[3])
print(sys.argv[3], len(r), 'boards,', round(len(r) * 4.48e-6, 1), 'MB at 4.48 bytes a board; visit mass', d['w'].sum())
