# count never-updated entries (exact +0.0) per stage table of a network file, chunked, read-only
import numpy as np, sys
p = sys.argv[1]; T6 = 1 << 24; NP = 8
w = np.memmap(p, dtype=np.uint32, mode='r')
st = w.size // (NP * T6)
for s in range(st):
    z = 0; nz = 0; neg = 0; nan = 0
    for t in range(NP):
        x = np.asarray(w[(s * NP + t) * T6:(s * NP + t + 1) * T6])
        z += int((x == 0).sum()); nz += int((x == 0x80000000).sum())
        f = x.view(np.float32); neg += int((f < 0).sum()); nan += int(np.isnan(f).sum())
        if s == st - 1 and t == 0:
            v, c = np.unique(x, return_counts=True); o = np.argsort(-c)[:4]
            print('  most common bit patterns in the last table, tuple 0:', [(hex(int(v[i])), int(c[i])) for i in o])
    n = NP * T6
    print(f'table {s}: exact +0.0 {100*z/n:.2f}%  -0.0 {nz}  negative {100*neg/n:.2f}%  NaN {nan}', flush=True)
