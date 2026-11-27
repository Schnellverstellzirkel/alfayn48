# entry_live.py (Lean 2026-11-27): the live next-2048 rate from the entry boards of entry30528.bin, read from the base traces the pool came
# from (same games, same order as entry.py). Success as --stopmore 11: a later board of the game holds more tiles of 2048 or more than the
# entry board. Out: PI/entry30528.live.u8 (1 success, 0 not), then the comparison with the hybrid's play0.out (not seed-paired).
import numpy as np
T = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_'; PI = '/mnt/steamlibrary/g2048math/lean_pi'; res = []; ent = []
for k in (1, 2, 3):
    d = np.fromfile(f'{T}{k}.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; m = np.zeros(len(d), bool); cnt = np.zeros(len(d), np.uint8)
    for c0 in range(0, len(d), 1 << 23):
        x = d[c0:c0 + (1 << 23)]; s = np.zeros(len(x), np.int64); h = {e: np.zeros(len(x), bool) for e in (11, 12, 13, 14)}; c = np.zeros(len(x), np.uint8)
        for i in range(16):
            e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, 1 << e, 0); c += (e >= 11)
            for v in h: h[v] |= e == v
        m[c0:c0 + len(x)] = (s >= 30528) & (s <= 30591) & h[12] & h[13] & h[14] & ~h[11]; cnt[c0:c0 + len(x)] = c
    idx = np.flatnonzero(m); g = np.searchsorted(z, idx); ok = ((idx - st[g]) % 2 == 0) & (idx + 1 < z[g])
    gg, first = np.unique(g[ok], return_index=True); e0 = idx[ok][first]; ent.append(d[e0])
    seg = np.maximum.reduceat(cnt, np.ravel(np.column_stack([e0, z[gg]])))[::2]; res.append((seg > cnt[e0]).astype(np.uint8))
live = np.concatenate(res); assert (np.concatenate(ent) == np.fromfile(f'{PI}/entry30528.bin', '<u8')).all(), 'entry order differs'
live.tofile(f'{PI}/entry30528.live.u8'); n = len(live)
hyb = np.array([l.startswith('1') for l in open(f'{PI}/play0.out')], np.uint8); assert len(hyb) == n
pl, ph = live.mean(), hyb.mean(); se = np.sqrt(pl * (1 - pl) / n + ph * (1 - ph) / n)
print(f"live next 2048 from the {n} entry boards: {pl:.4f} +- {np.sqrt(pl * (1 - pl) / n):.4f}; hybrid round 0: {ph:.4f} +- {np.sqrt(ph * (1 - ph) / n):.4f}")
print(f"hybrid minus live {100 * (ph - pl):+.2f} +- {100 * se:.2f} points (not seed-paired: the base games had their own spawns)")
print(f"boards where the two differ: {int(((hyb == 1) & (live == 0)).sum())} hybrid only, {int(((hyb == 0) & (live == 1)).sum())} live only; both {int(((hyb == 1) & (live == 1)).sum())}, neither {int(((hyb == 0) & (live == 0)).sum())}")
