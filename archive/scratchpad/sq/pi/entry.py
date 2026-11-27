# entry.py (Lean 2026-11-27): the entry pool of the st11k policy iteration. From the 12,000 traced live games from empty (base traces,
# seeds 1 to 3, --tracex), per game the first board to move with tile sum 30528 to 30591 that holds 16384, 8192 and 4096 and no 2048.
# The hybrid table (live below 30592, the round's solve from 30592) then plays from there. Out: PI/entry30528.bin (u64 boards).
import numpy as np
T = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_'; out = []
for k in (1, 2, 3):
    d = np.fromfile(f'{T}{k}.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; m = np.zeros(len(d), bool)
    for c0 in range(0, len(d), 1 << 23):
        x = d[c0:c0 + (1 << 23)]; s = np.zeros(len(x), np.int64); h = {e: np.zeros(len(x), bool) for e in (11, 12, 13, 14)}
        for i in range(16):
            e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, 1 << e, 0)
            for v in h: h[v] |= e == v
        m[c0:c0 + len(x)] = (s >= 30528) & (s <= 30591) & h[12] & h[13] & h[14] & ~h[11]
    idx = np.flatnonzero(m); g = np.searchsorted(z, idx); ok = ((idx - st[g]) % 2 == 0) & (idx + 1 < z[g])
    gg, first = np.unique(g[ok], return_index=True); out.append(d[idx[ok][first]])
    print(f'trace {k}: {len(z)} games, {len(gg)} enter the window')
b = np.concatenate(out); b.tofile('/mnt/steamlibrary/g2048math/lean_pi/entry30528.bin'); print(f'entry pool: {len(b)} boards')
