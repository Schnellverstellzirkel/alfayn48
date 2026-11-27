# entry32640.py (Lean 2026-11-27): the entry pool for the targeted-ring pair. Per base-trace game that enters sq8y's domain
# (lean_sq/sqexit2.txt), its first board of tile sum 32640 or more inside the domain (the entry sum of that file). Writes entry32640.bin.
import numpy as np, glob
M = "/mnt/steamlibrary/g2048math"; L = [l.split() for l in open(f"{M}/lean_sq/sqexit2.txt")]; ent = {int(l[0]): int(l[3]) for l in L}
def ts(b):
    s = np.zeros(len(b), np.int64)
    for i in range(16): n = ((b >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(n > 0, 1 << n, 0)
    return s
out = []; g0 = 0
for tr in sorted(glob.glob(f"{M}/traces/base/c_a81d905e0877_*.tr")):
    d = np.fromfile(tr, dtype="<u8"); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a, b) in enumerate(zip(st, z)):
        g = g0 + gi
        if g not in ent: continue
        bd = d[a:b][0::2]; k = np.flatnonzero(ts(bd) == ent[g])
        if len(k): out.append(bd[k[0]])
    g0 += len(z)
o = np.array(out, dtype="<u8"); o.tofile(f"{M}/lean_sq/entry32640.bin"); print(len(ent), "games entered,", len(o), "entry boards written; tile sums", np.quantile(ts(o), [0, 0.5, 1]).tolist())
