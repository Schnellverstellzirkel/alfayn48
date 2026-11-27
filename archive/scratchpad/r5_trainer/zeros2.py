# per table: share of entries exactly at the optimistic start 5000.0, and share bit-equal to the same entry of other tables
import numpy as np, sys
p = sys.argv[1]; T6 = 1 << 24; NP = 8
w = np.memmap(p, dtype=np.uint32, mode='r'); st = w.size // (NP * T6)
OI = np.float32(5000.0).view(np.uint32)
tup = [0, 3, 7]
ref = {r: [np.array(w[(r * NP + t) * T6:(r * NP + t + 1) * T6]) for t in tup] for r in (0, 1, 5, 10)}
for s in range(st):
    oi = 0; eq = {r: 0 for r in ref}; n = 0
    for i, t in enumerate(tup):
        x = np.asarray(w[(s * NP + t) * T6:(s * NP + t + 1) * T6]); n += T6
        oi += int((x == OI).sum())
        for r in ref: eq[r] += int((x == ref[r][i]).sum())
    print(f'table {s}: exactly 5000.0 {100*oi/n:.2f}%   bit-equal to table 0: {100*eq[0]/n:.2f}%  table 1: {100*eq[1]/n:.2f}%  table 5: {100*eq[5]/n:.2f}%  table 10: {100*eq[10]/n:.2f}%', flush=True)
