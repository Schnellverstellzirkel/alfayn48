# data agent 2026-11-24: how well a keep list (sorted u64 canonical boards) covers another closure's advised mass.
# usage: overlap.py DUMP (u64 board, f64 weight) LIST [LIST...]  -> per list: boards of the list seen in the dump, mass covered, mass left outside
import sys, numpy as np
r = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r')
lists = [(f, np.fromfile(f, '<u8')) for f in sys.argv[2:]]
tot = 0.0; cov = [0.0] * len(lists); seen = [0] * len(lists)
for i in range(0, len(r), 1 << 22):
    c = r[i:i + (1 << 22)]; b = np.asarray(c['b']); w = np.asarray(c['w']); tot += w.sum()
    for j, (f, k) in enumerate(lists):
        p = np.searchsorted(k, b); p[p == len(k)] = 0; m = k[p] == b; cov[j] += w[m].sum(); seen[j] += int(m.sum())
print(f"{sys.argv[1]}: {len(r)} advised boards, mass {tot:.5f} visits a game")
for j, (f, k) in enumerate(lists):
    print(f"  {f.split('/')[-1]}: {len(k)} boards, {seen[j]} of them in this closure; covers {cov[j]:.5f} ({100*cov[j]/tot:.4f}%), outside {tot-cov[j]:.5f} visits a game")
