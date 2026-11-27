import numpy as np, sys
f = sys.argv[1]; sz = int(sys.argv[2]) if len(sys.argv) > 2 else 0
import os; L = os.path.getsize(f)
for frac in (0.05, 0.3, 0.55, 0.8):
    with open(f, 'rb') as h:
        h.seek(int(L * frac) // 4096 * 4096); b = np.frombuffer(h.read(4 << 20), np.uint8)
    s = np.stack([(b >> (2 * i)) & 3 for i in range(4)], 1).ravel().astype(np.int64)
    def H(c): p = c[c > 0] / c.sum(); return -(p * np.log2(p)).sum()
    h0 = H(np.bincount(s, minlength=4))
    ctx = s[:-1] * 4 + s[1:]; h1 = H(np.bincount(ctx, minlength=16)) - h0
    c2 = s[:-2] * 16 + s[1:-1] * 4 + s[2:]; h2 = H(np.bincount(c2, minlength=64)) - H(np.bincount(s[:-2] * 4 + s[1:-1], minlength=16))
    print(f"{frac:.2f}: order0 {h0:.3f} bits, order1 {h1:.3f}, order2 {h2:.3f}, counts {np.bincount(s, minlength=4).tolist()}")
