# data agent 2026-11-26 20:55: late roots of the stage after 31744 from the 12,000 base games: per game in the free12 window, the
# first board at tile sum >= L (walls 16384 8192 4096 2048, fifth tile under 2048, no second 2048 yet), for L in 32000, 32256, 32512.
# Writes rootsL.bin (u64) and rootsL_win.npy; prints the share of the stage's losses that die after the root.
import numpy as np
TR = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{}'; W = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32'
SH = np.arange(16, dtype=np.uint64) * np.uint64(4); LS = [32000, 32256, 32512]; R = {L: [] for L in LS}; nl = 0
for seed in (1, 2, 3):
    d = np.fromfile(TR.format(seed) + '.tr', '<u8'); z = np.flatnonzero(d == 0); s0 = np.r_[0, z[:-1] + 1]
    won = [l.startswith('1') for l in open(TR.format(seed) + '.out')]
    for gi in range(len(z)):
        B = d[s0[gi]:z[gi]:2]; c = ((B[:, None] >> SH) & np.uint64(15)).astype(np.int64); T = np.where(c > 0, np.left_shift(1, c), 0).sum(1)
        srt = -np.sort(-c, 1); wl = (srt[:, 0] == 14) & (srt[:, 1] == 13) & (srt[:, 2] == 12) & (srt[:, 3] == 11) & (srt[:, 4] < 11)
        if not (wl & (T >= 31744)).any(): continue
        nl += 1 - won[gi]
        for L in LS:
            a = np.flatnonzero(wl & (T >= L))
            if len(a): R[L].append((int(B[a[0]]), int(won[gi]), int(T[a[0]]), int(srt[a[0], 4]), int(srt[a[0], 5])))
for L in LS:
    r = np.array(R[L], dtype=np.uint64); b = r[:, 0]; w = r[:, 1].astype(int); b.tofile(f'{W}/roots{L}.bin'); np.save(f'{W}/roots{L}_win.npy', w)
    f5 = r[:, 3].astype(int); f6 = r[:, 4].astype(int)
    print(f'L {L}: {len(r)} roots, win {w.mean():.4f}; losses after the root {int((w == 0).sum())} of the stage\'s {nl} ({(w == 0).sum() / nl:.3f}); tile sums {int(r[:, 2].min())} to {int(r[:, 2].max())}; fifth tile 1024 in {(f5 == 10).mean():.3f}, sixth 512 in {((f5 == 10) & (f6 == 9)).mean():.3f}')
