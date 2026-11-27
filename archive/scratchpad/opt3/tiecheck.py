import numpy as np, sys
d = np.fromfile(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')]); w = np.sort(d['w'])[::-1]; cs = np.cumsum(w)
for f, n_list in [(0.999, 3453550), (0.9999, 8836026)]:
    n = int(np.searchsorted(cs, f * cs[-1])) + 1; t = w[n - 1]
    print(f"{f}: exact cut {n}, weight there {t:.4e} (2^{np.log2(t):.2f}), boards with w >= it {int((w >= t).sum())}, boards with w equal to it {int((w == t).sum())}, list file {n_list}, share at list size {cs[n_list - 1] / cs[-1]:.6f}")
