#!/usr/bin/env python3
"""runs/regretfit.py OUT LUCKFILE: the regret audit of runs/regretpool.py. LUCKFILE = the game lines of luck played
from OUT.bin (one game per pool row, in order). For every board: the win rate of each move. Split-sample estimate of
what a rollout player would gain: the best move is picked on the even repetitions and its win rate is read on the odd
ones (and the other way round), so the pick does not flatter itself."""
import sys, numpy as np
out, luck = sys.argv[1], sys.argv[2]
Z = np.load(out + '.npz'); rows, chosen = Z['rows'], Z['chosen']
won = np.array([int(l.split()[0]) for l in open(luck) if l.strip() and l[0].isdigit()]); assert len(won) == len(rows), (len(won), len(rows))
nb = len(chosen); gain = []; diff = 0; pc = []; pb = []; big = 0
for bi in range(nb):
    m = rows[:, 0] == bi; ds = np.unique(rows[m, 1]); ch = chosen[bi]
    est = {}
    for half in (0, 1):
        for d in ds:
            s = m & (rows[:, 1] == d) & (rows[:, 2] % 2 == half); est[(d, half)] = won[s].mean()
    g = 0.0
    for half in (0, 1):
        best = max(ds, key=lambda d: est[(d, half)])
        g += 0.5 * (est[(best, 1 - half)] - est[(ch, 1 - half)])
    gain.append(g); allr = {d: 0.5 * (est[(d, 0)] + est[(d, 1)]) for d in ds}
    best = max(ds, key=lambda d: allr[d]); diff += int(best != ch); pc.append(allr[ch]); pb.append(allr[best])
    big += int(allr[best] - allr[ch] > 0.05)
gain = np.array(gain); pc = np.array(pc)
print('%d boards | win rate after the move the player chose: %.2f%% | split-sample gain of the rollout pick: %+.2f points +- %.2f per board' % (nb, 100 * pc.mean(), 100 * gain.mean(), 100 * gain.std(ddof=1) / np.sqrt(nb)))
print('the move with the best win rate (all repetitions) is not the chosen one on %.1f%% of the boards, and beats it by more than 5 points on %.1f%% (noisy count)' % (100 * diff / nb, 100 * big / nb))
q = np.percentile(gain, [5, 25, 50, 75, 95]); print('gain per board, percentiles 5 25 50 75 95: ' + ' '.join('%+.1f' % (100 * x) for x in q))
