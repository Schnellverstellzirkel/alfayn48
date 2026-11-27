# data agent 2026-11-25: states per layer (tile sum = 30720 + the small tiles) of a free12 closure dump (u64 masked keys)
import numpy as np, sys
k = np.fromfile(sys.argv[1], dtype='<u8'); s = np.zeros(len(k), np.int64)
for i in range(16):
    e = ((k >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where((e > 0) & (e < 15), np.left_shift(1, e), 0); del e
ts = 30720 + s; u, c = np.unique(ts, return_counts=True); d = dict(zip(u.tolist(), c.tolist()))
print(len(k), 'keys,', len(u), 'layers, largest', c.max(), 'at', u[c.argmax()])
for t in [30742, 30870, 30998, 31126, 31254, 31382, 31508, 31744, 32000, 32256, 32512, 32760]: print(t, d.get(t, 0))
cs = np.cumsum(c); print('cumulative at 31382:', int(cs[u <= 31382][-1]), 'at 31508:', int(cs[u <= 31508][-1]))
