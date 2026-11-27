# data agent 2026-11-27 (coordinator): loss counts per 512 for ours and d8, and the points the 4s cost by where they land, top windows.
import numpy as np, sys
sys.argv = [sys.argv[0], sys.argv[1]]; S = sys.argv[1]
exec(open(f'{S}/smap/smap.py').read().split('res = {}')[0])
for nm in ('ours', 'd8'):
    won, last, W = load(f'{S}/smap/{nm}.txt'); n = len(won)
    print(nm, 'losses per 512 window (count, percent of games):', ' '.join(f"{16384 + 512 * w}:{int(((won == 0) & (last >= 16384 + 512 * w) & (last < 16896 + 512 * w)).sum())}" for w in range(28, 32)),
          '| 30720-31744:', f"{100 * ((won == 0) & (last >= 30720) & (last < 31744)).mean():.2f}%", '| 31744-32768:', f"{100 * ((won == 0) & (last >= 31744) & (last < 32768)).mean():.2f}%")
won, last, W = load(f'{S}/smap/ours.txt')
for lo, hi in ((27, 28), (28, 29), (29, 30), (30, 31), (31, 32), (28, 32)):
    d = window(won, last, W, lo, hi)
    pts = [100 * d['reach'] * b * m for b, m in zip(d['bc'], d['m4c'])]; se = [100 * d['reach'] * s * m for s, m in zip(d['sc'], d['m4c'])]
    print(f"  ours {d['s0']}-{d['s1']}: E[n4] feed b {d['m4c'][0]:.2f} feed s {d['m4c'][1]:.2f} other {d['m4c'][2]:.2f} | pts the 4s cost: feed b {pts[0]:+.2f} ({se[0]:.2f}) feed s {pts[1]:+.2f} ({se[1]:.2f}) other {pts[2]:+.2f} ({se[2]:.2f}) | per 4: "
          + ' '.join(f"{100 * b:+.3f} ({100 * s:.3f})" for b, s in zip(d['bc'], d['sc'])))
