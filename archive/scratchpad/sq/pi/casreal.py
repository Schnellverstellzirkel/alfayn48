# casreal (Lean 2026-11-27): real rates on the same games as the exact cascade solves (caspool.py's selection): the 2048 made after
# the first board at 30592, and made with the 16384 in a corner and the 8192 beside it on the edge (the solves' structure-keeping win)
import numpy as np, glob
def nibs(w): return np.stack([((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
def home(n):
    c14 = int(np.flatnonzero(n == 14)[0]) if (n == 14).any() else -1; c13 = int(np.flatnonzero(n == 13)[0]) if (n == 13).any() else -1
    if c14 not in (0, 3, 12, 15) or c13 < 0: return False
    r1, k1, r2, k2 = c14 // 4, c14 % 4, c13 // 4, c13 % 4
    return abs(r1 - r2) + abs(k1 - k2) == 1
def run(files, nmax):
    ng = made = mh = 0
    for path in files:
        w = np.fromfile(path, '<u8'); z = np.flatnonzero(w == 0); s0 = 0
        for e in z:
            B = w[s0:e:2]; s0 = e + 1
            if len(B) < 2: continue
            n = nibs(B); s = np.where(n > 0, np.int64(1) << n, 0).sum(1); k = np.flatnonzero(s >= 30592)
            if not len(k) or not (n[k[0]] == 14).any(): continue
            ng += 1; h = np.flatnonzero((n[k[0]:] == 11).any(1))
            if len(h): made += 1; mh += home(n[k[0] + h[0]])
            if ng >= nmax: return ng, made, mh
    return ng, made, mh
T = '/mnt/steamlibrary/g2048math/traces/base'
for nm, f in (('d8', sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))), ('ours', sorted(glob.glob(f'{T}/c_a81d905e0877_empty_500_300*.tr')))):
    ng, made, mh = run(f, 939); print(f"{nm}: {ng} games; the 2048 made {made / ng:.5f}, made with the 16384 cornered and the 8192 beside it {mh / ng:.5f}")
