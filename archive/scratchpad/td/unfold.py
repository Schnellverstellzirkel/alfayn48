# unfold.py IN OUT NSTAGES: the file written for rails (value + points already earned, folded into the lines table of each stage) back to the bare value, to go on learning with --load
import sys, numpy as np
a = np.fromfile(sys.argv[1], dtype='<f4').copy(); per = 5 * 65536; i = np.arange(65536); fold = np.zeros(65536, dtype=np.float32)
for k in range(4):
    e = (i >> (4 * k)) & 15; fold += np.where(e > 0, 0.5 * (e - 1.0) * (2.0 ** e), 0).astype(np.float32)
for st in range(int(sys.argv[3])): a[st * per: st * per + 65536] -= fold
a.tofile(sys.argv[2])
