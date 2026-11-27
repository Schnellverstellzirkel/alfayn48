# caspool (Lean 2026-11-27, coordinator 10:33 item 3): pools for the exact cascade solves. Per player, the games that reach tile sum
# 30592 with a 16384 (d8: all 934+; ours: the first games of the base traces up to the same count): every board from 30592 until the
# first board with a 2048 (the pool), and the first board at 30592 (the entries).
import numpy as np, glob, sys
def nibs(w): return np.stack([((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64) for i in range(16)], 1)
def tsum(w): n = nibs(w); return np.where(n > 0, np.int64(1) << n, 0).sum(1), n
def collect(files, nmax):
    P, E = [], []; ng = 0
    for path in files:
        w = np.fromfile(path, '<u8'); z = np.flatnonzero(w == 0); s0 = 0
        for e in z:
            B = w[s0:e:2]; s0 = e + 1
            if len(B) < 2: continue
            s, n = tsum(B)
            k = np.flatnonzero(s >= 30592)
            if not len(k) or not (n[k[0]] == 14).any(): continue
            k0 = k[0]; h = np.flatnonzero((n[k0:] == 11).any(1)); k1 = k0 + (h[0] if len(h) else len(B) - k0)
            P.append(B[k0:k1]); E.append(B[k0:k0 + 1]); ng += 1
            if ng >= nmax: return np.concatenate(P), np.concatenate(E), ng
    return np.concatenate(P), np.concatenate(E), ng
L = '/mnt/steamlibrary/g2048math/lean_sq'
d8f = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))
p, e, n = collect(d8f, 10 ** 9); p.tofile(f'{L}/cas_d8_pool.bin'); e.tofile(f'{L}/cas_d8_ent.bin'); print('d8', n, 'games', len(p), 'boards')
T = '/mnt/steamlibrary/g2048math/traces/base'
p2, e2, n2 = collect(sorted(glob.glob(f'{T}/c_a81d905e0877_empty_500_300*.tr')), n); p2.tofile(f'{L}/cas_us_pool.bin'); e2.tofile(f'{L}/cas_us_ent.bin'); print('ours', n2, 'games', len(p2), 'boards')
