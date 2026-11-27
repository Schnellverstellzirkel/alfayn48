# data agent 2026-11-26 05:20: free11 window (walls 16384 8192 4096, the 2048 being built) from the live conf base games (a81d905e0877,
# empty board, seeds 1 to 3, 12,000 games). Per game: the first board with the walls 16384 8192 4096 and no 2048 (the free11 root), the
# first board with the walls 16384 8192 4096 2048 (the free12 arrival), the final board and the stage it dies in.
# Writes roots11.bin (u64 free11 roots, game order), arr12.bin (u64 free12 arrivals) and games11.txt (seed game won final_sum stage i11 i12 n).
import numpy as np
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11'
sh = np.arange(16, dtype=np.uint64) * np.uint64(4); rows = []; r11 = []; a12 = []
def stage(c):  # c: nibbles of one board
    h = lambda v: (c == v).any()
    if h(15): return 'won'
    if h(14) and h(13) and h(12) and h(11): return 'f12'
    if h(14) and h(13) and h(12): return 'f11'
    if h(14) and h(13): return 'f10'
    if h(14): return 'f9'
    return 'pre'
for seed in (1, 2, 3):
    f = f'/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{seed}'
    d = np.fromfile(f + '.tr', '<u8'); won = [l.startswith('1') for l in open(f + '.out')]
    z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a, e) in enumerate(zip(st, z)):
        B = d[a:e:2]; c = ((B[:, None] >> sh) & np.uint64(15)).astype(np.int8)
        h14, h13, h12, h11, h15 = [(c == v).any(1) for v in (14, 13, 12, 11, 15)]
        w11 = np.flatnonzero(h14 & h13 & h12 & ~h11 & ~h15); w12 = np.flatnonzero(h14 & h13 & h12 & h11 & ~h15)
        i11 = int(w11[0]) if len(w11) else -1; i12 = int(w12[0]) if len(w12) else -1
        if i11 >= 0: r11.append(B[i11])
        if i12 >= 0: a12.append(B[i12])
        s = int(np.where(c[-1] > 0, 1 << c[-1].astype(np.int64), 0).sum())
        rows.append((seed, gi, int(won[gi]), s, stage(c[-1]), i11, i12, len(B)))
    del d
np.array(r11, dtype='<u8').tofile(f'{D}/roots11.bin'); np.array(a12, dtype='<u8').tofile(f'{D}/arr12.bin')
open(f'{D}/games11.txt', 'w').write(''.join(' '.join(map(str, r)) + '\n' for r in rows))
import collections
n = len(rows); lost = [r for r in rows if r[2] == 0]; print(f'{n} games, {n - len(lost)} won, {len(lost)} lost')
print('losses by the stage of the final board:', sorted(collections.Counter(r[4] for r in lost).items()))
for lo, hi in [(0, 16384), (16384, 28672), (28672, 30720), (30720, 31744), (31744, 1 << 17)]:
    k = sum(1 for r in lost if lo <= r[3] < hi); print(f'  final sum {lo} to {hi - 1}: {k} losses, {k / len(lost):.4f} of the losses, {k / n:.4f} of the games')
k11 = sum(1 for r in rows if r[5] >= 0); k12 = sum(1 for r in rows if r[6] >= 0); d11 = sum(1 for r in lost if r[4] == 'f11')
print(f'free11 roots {k11}; free12 arrivals {k12}; lost in free11 {d11} ({d11 / max(k11, 1):.4f} of the games that enter it, {d11 / len(lost):.4f} of all losses)')
d12 = sum(1 for r in lost if r[4] == 'f12' and r[3] < 31744); print(f'lost in free12 under 31744: {d12} ({d12 / max(k12, 1):.4f} of the arrivals)')
