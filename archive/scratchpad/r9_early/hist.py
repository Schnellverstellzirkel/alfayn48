import sys, numpy as np, collections
sys.path.insert(0, '.')
from tr import *
for f in sys.argv[1:]:
    w, st, en = load(f); S, E, M = fields(w)
    n = len(st); last = np.array([S[b - 1] if b > a else 0 for a, b in zip(st, en)]); first = np.array([S[a] if b > a else 0 for a, b in zip(st, en)])
    # stage start: first board with the tiles 14, 13, 12, 11
    has = np.ones(len(w), dtype=bool)
    for k in (14, 13, 12, 11):
        hk = np.zeros(len(w), dtype=bool)
        for i in range(16): hk |= ((w >> np.uint64(4 * i)) & np.uint64(15)) == np.uint64(k)
        has &= hk
    reach = np.array([has[a:b].any() for a, b in zip(st, en)]); r14 = np.array([(M[a:b] >= 14).any() for a, b in zip(st, en)])
    ss = [int(S[a + np.argmax(has[a:b])]) for a, b in zip(st, en) if has[a:b].any()]
    print('%s: %d games, first boards with tile sum %d to %d' % (f.split('/')[-1], n, first.min(), first.max()))
    print('  games with a 16384 on a board to move: %.2f%% | games that reach the stage start (a board with 16384, 8192, 4096, 2048): %d = %.2f%% +- %.2f | tile sum at the stage start: min %d median %d max %d' % (100 * r14.mean(), reach.sum(), 100 * reach.mean(), 100 * np.sqrt(reach.mean() * (1 - reach.mean()) / n), min(ss), int(np.median(ss)), max(ss)))
    d = last[~reach]; print('  games lost before the stage start: %d, of which last tile sum 30720 or more: %d' % (len(d), (d >= 30720).sum()))
    h = collections.Counter((int(s) // 512) * 512 for s in d)
    for k in sorted(h): print('   %5d-%5d %3d %s' % (k, k + 511, h[k], '#' * h[k]))
