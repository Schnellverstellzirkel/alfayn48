# sqxreach.py (Lean 2026-11-27, coordinator 15:50): a first size for a sqX mask store. Distinct boards (up to the 8 turns) at tile sum
# 32740 and more in the ring arm's traces (lean_sq/ring1.tr, 50,948 games from 32640), and how fast new games add new boards.
import numpy as np
w = np.fromfile('/mnt/steamlibrary/g2048math/lean_sq/ring1.tr', '<u8'); z = np.flatnonzero(w == 0); st = np.r_[0, z[:-1] + 1]
def canon(b):
    n = np.stack([((b >> np.uint64(4 * i)) & np.uint64(15)) for i in range(16)], 1).reshape(-1, 4, 4); out = None
    for t in range(8):
        m = n
        if t & 1: m = m[:, :, ::-1]
        if t & 2: m = m[:, ::-1, :]
        if t & 4: m = m.transpose(0, 2, 1)
        k = (m.reshape(-1, 16) << (np.arange(16, dtype=np.uint64) * np.uint64(4))).sum(1); out = k if out is None else np.minimum(out, k)
    return out
B = []; gid = []
for g, (a, b) in enumerate(zip(st, z)):
    x = w[a:b][0::2]; B.append(x); gid.append(np.full(len(x), g))
B = np.concatenate(B); gid = np.concatenate(gid)
n = np.stack([((B >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1); s = np.where(n > 0, 1 << n, 0).sum(1)
m = s >= 32740; C = canon(B[m]); G = gid[m]
print(f"{m.sum()} board visits at 32740+ in {len(np.unique(G))} games; distinct boards {len(np.unique(C))}")
for frac in (0.25, 0.5, 1.0):
    k = G < int(len(z) * frac); print(f"  first {frac:.0%} of the games: distinct {len(np.unique(C[k]))}")
