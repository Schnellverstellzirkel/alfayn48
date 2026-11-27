# data agent 2026-11-26 18:35: the stage after 31744 in the 12,000 base games (live conf). Per game that reaches the free12 window
# (walls 16384 8192 4096 2048, the fifth tile under 2048) at 31744 or more: the arrival, the first board with a second 2048 (the free
# model's won leaf, n11 >= 2), the death sum, the win. P(win | second 2048) is the leaf's real value.
import numpy as np
TR = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{}'
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
rows = []
for seed in (1, 2, 3):
    d = np.fromfile(TR.format(seed) + '.tr', '<u8'); z = np.flatnonzero(d == 0); s0 = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(TR.format(seed) + '.out')]
    for gi in range(len(z)):
        B = d[s0[gi]:z[gi]:2]; c = ((B[:, None] >> SH) & np.uint64(15)).astype(np.int64); T = np.where(c > 0, np.left_shift(1, c), 0).sum(1)
        srt = -np.sort(-c, 1); wl = (srt[:, 0] == 14) & (srt[:, 1] == 13) & (srt[:, 2] == 12) & (srt[:, 3] == 11) & (srt[:, 4] < 11)
        a = np.flatnonzero(wl & (T >= 31744))
        if len(a) == 0: continue
        i0 = a[0]; n11 = (c == 11).sum(1); n12 = (c == 12).sum(1); sec = np.flatnonzero((np.arange(len(B)) > i0) & ((n11 >= 2) | (n12 >= 2) | (c.max(1) == 15)))
        j = sec[0] if len(sec) else -1; leave = np.flatnonzero((np.arange(len(B)) > i0) & ~wl & ~((n11 >= 2) | (n12 >= 2) | (c.max(1) == 15)))
        rows.append((seed, gi, int(won[gi]), int(T[i0]), len(B) - i0, int(T[-1]), j - i0 if j >= 0 else -1, int(T[j]) if j >= 0 else -1, int(leave[0] - i0) if len(leave) else -1))
    print('seed', seed, len(rows), flush=True)
r = np.array(rows); np.save('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/late.npy', r)
w = r[:, 2]; sec = r[:, 6] >= 0
print(f'{len(r)} games reach the window at 31744+, win {w.mean():.4f}; arrival sums {r[:, 3].min()} to {r[:, 3].max()}')
print(f'second 2048 made in {sec.sum()} ({sec.mean():.4f}); win given it {w[sec].mean():.4f} ({int((sec & (w == 0)).sum())} lost after it); win without it {w[~sec].mean():.4f}')
print(f'moves from the arrival to the second 2048: median {np.median(r[sec, 6]):.0f}, 99% {np.percentile(r[sec, 6], 99):.0f}; its tile sum: median {np.median(r[sec, 7]):.0f}, range {r[sec, 7].min()} to {r[sec, 7].max()}')
L = r[w == 0]; print(f'{len(L)} losses: death tile sum quartiles {np.percentile(L[:, 5], [0, 25, 50, 75, 100]).tolist()}; before 32256 {(L[:, 5] < 32256).mean():.3f}, 32256 to 32767 {((L[:, 5] >= 32256) & (L[:, 5] < 32768)).mean():.3f}, 32768+ {(L[:, 5] >= 32768).mean():.3f}')
print(f'boards off the walls rule before the second 2048 (a wall moves out of order? should be none): {int((r[:, 8] >= 0).sum())}')
