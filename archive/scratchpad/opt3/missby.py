# data agent 2026-11-24: mass of a closure outside a keep list, by tile sum above the arrival sum
import sys, numpy as np
r = np.memmap(sys.argv[1], dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); k = np.fromfile(sys.argv[2], '<u8'); edges = [32512, 32520, 32540, 32580, 32660, 32800, 40000]
miss = np.zeros(len(edges) - 1); tot = np.zeros(len(edges) - 1)
for i in range(0, len(r), 1 << 22):
    c = r[i:i + (1 << 22)]; b = np.asarray(c['b']); w = np.asarray(c['w'])
    e = np.stack([((b >> np.uint64(4 * j)) & np.uint64(15)).astype(np.int64) for j in range(16)], 1); s = np.where(e > 0, 1 << e, 0).sum(1)
    p = np.searchsorted(k, b); p[p == len(k)] = 0; m = k[p] != b; idx = np.digitize(s, edges) - 1
    for j in range(len(edges) - 1): sel = idx == j; tot[j] += w[sel].sum(); miss[j] += w[sel & m].sum()
for j in range(len(edges) - 1): print(f"tile sum {edges[j]}-{edges[j+1]-1}: mass {tot[j]:.4f}, outside the list {miss[j]:.4f} ({100*miss[j]/max(tot[j],1e-300):.2f}%)")
print(f"total outside {miss.sum():.4f} of {tot.sum():.4f}")
