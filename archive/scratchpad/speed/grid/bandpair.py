# bandpair.py M LIST_REF LIST..: arms of one band from the same boards (M continuations each): share, and the difference to the first arm paired by board
import sys, numpy as np
M = int(sys.argv[1]); ref = None
for f in sys.argv[2:]:
    z = np.loadtxt(f, ndmin=2)[:, 0]; n = len(z) // M; v = z[:n * M].reshape(n, M).mean(1)
    if ref is None: ref = v
    m = min(len(v), len(ref)); d = v[:m] - ref[:m]
    print(f"{f.split('/')[-1]:34s} {100 * v.mean():6.2f} +- {100 * v.std(ddof=1) / np.sqrt(n):4.2f} | against the first {100 * d.mean():+6.2f} +- {100 * d.std(ddof=1) / np.sqrt(m):4.2f} ({n} boards)")
