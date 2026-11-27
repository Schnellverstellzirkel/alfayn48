# ho/debt.py TRACE OUT (networks agent 2026-11-24, round 4 ideas 3 and 4): at each creation of a tile 2^E (E = 12, 13) after the start,
# the small-tile debt (sum of tiles under 256) and the empty cells of the afterstate, and the delay (moves since the second 2^(E-1)
# appeared), against the game's win. Prints win rates by quintile of each feature and the AUC of each feature.
import sys, numpy as np
v = np.fromfile(sys.argv[1], dtype='<u8'); won = np.array([int(l.split()[0]) for l in open(sys.argv[2])])
z = np.flatnonzero(v == 0); st = np.concatenate(([0], z[:-1] + 1))
sh = np.arange(16, dtype=np.uint64) * 4
rows = {12: [], 13: []}
for g, (a, b) in enumerate(zip(st, z)):
    x = v[a:b][1::2]  # afterstates
    if len(x) < 2: continue
    e = ((x[:, None] >> sh) & 15).astype(np.int8)
    for E in (12, 13):
        cnt = (e == E).sum(1); prev = (e == E - 1).sum(1)
        new = np.flatnonzero((cnt[1:] > cnt[:-1]))
        if len(new) == 0: continue
        i = new[0] + 1
        two = np.flatnonzero(prev[:i] >= 2); delay = i - two[0] if len(two) else -1
        small = e[i][(e[i] > 0) & (e[i] < 8)]
        rows[E].append((g, int((1 << small.astype(np.int64)).sum()), int((e[i] == 0).sum()), len(set(small.tolist())), delay, won[g]))
def auc(f, w):
    o = np.argsort(f, kind='stable'); r = np.empty(len(f)); r[o] = np.arange(1, len(f) + 1)
    # ties: average ranks
    fs = f[o]; i = 0
    while i < len(fs):
        j = i
        while j + 1 < len(fs) and fs[j + 1] == fs[i]: j += 1
        r[o[i:j + 1]] = (i + j + 2) / 2; i = j + 1
    n1 = w.sum(); n0 = len(w) - n1; return (r[w == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)
for E in (12, 13):
    R = np.array(rows[E]); print('tile 2^%d made after the start in %d of %d games, win %.1f%%' % (E, len(R), len(won), 100 * R[:, 5].mean()))
    for k, nm in ((1, 'debt (sum of tiles under 256)'), (2, 'empty cells'), (3, 'distinct small tiles'), (4, 'delay since the second 2^%d' % (E - 1))):
        f = R[:, k].astype(float); w = R[:, 5]; q = np.quantile(f, [0.2, 0.4, 0.6, 0.8])
        b = np.digitize(f, q); s = ' | '.join('q%d (%g to %g) %.1f%% of %d' % (j + 1, f[b == j].min(), f[b == j].max(), 100 * w[b == j].mean(), (b == j).sum()) for j in range(5) if (b == j).any())
        print('  %s: AUC of high values for the win %.3f | %s' % (nm, auc(f, w), s))
