import numpy as np, glob
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
ST = ['empty to 8192', '8192 to 16384', '16384 to 28671', '28672 to 30719', '30720 to 31743', '31744 and after']
def stage(c, s):
    m = c.max()
    if m < 13: return 0
    if m < 14: return 1
    return 2 if s < 28672 else 3 if s < 30720 else 4 if s < 31744 else 5
for name, pat in (('ours (r4, rung 4)', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    n = 0; won = 0; lost = np.zeros(6); reach = np.zeros(6); starts = []
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 2: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            n += 1; starts.append(s[0])
            if c.max() >= 15: won += 1; continue
            lost[stage(c[-1], s[-1])] += 1
    se = lambda p: 100 * np.sqrt(p * (1 - p) / n)
    print(f"{name}: {n} games, start tile sums {min(starts)} to {max(starts)}, won {100*won/n:.2f} +- {se(won/n):.2f}%")
    print('   ' + ' | '.join(f"{ST[i]}: {100*lost[i]/n:.2f} +- {se(lost[i]/n):.2f}" for i in range(6)))
