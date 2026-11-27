# data agent 2026-11-26 05:45: late free11 roots: per base game (as f11roots.py), the first free11 board (16384 8192 4096, no 2048) of
# tile sum 28672 + T or more, for each T; writes roots11_T.bin (u64, game order) and prints how many free11 deaths come after it.
import numpy as np
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11'
TS = [1024, 1536, 1792, 1920]; sh = np.arange(16, dtype=np.uint64) * np.uint64(4); out = {T: [] for T in TS}; dl = {T: 0 for T in TS}; nd = 0
for seed in (1, 2, 3):
    f = f'/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{seed}'
    d = np.fromfile(f + '.tr', '<u8'); won = [l.startswith('1') for l in open(f + '.out')]
    z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a, e) in enumerate(zip(st, z)):
        B = d[a:e:2]; c = ((B[:, None] >> sh) & np.uint64(15)).astype(np.int64)
        h = lambda v: (c == v).any(1); f11 = h(14) & h(13) & h(12) & ~h(11) & ~h(15)
        if not f11.any(): continue
        s = np.where(c > 0, 1 << c, 0).sum(1); died = (not won[gi]) and f11[-1]; nd += died
        for T in TS:
            w = np.flatnonzero(f11 & (s >= 28672 + T))
            if len(w): out[T].append(B[w[0]]); dl[T] += died
    del d
print(f'free11 deaths {nd}')
for T in TS: np.array(out[T], dtype='<u8').tofile(f'{D}/roots11_{T}.bin'); print(f'T {T} (tile sum {28672 + T}): {len(out[T])} roots, {dl[T]} of the free11 deaths come after the root ({dl[T] / nd:.3f})')
