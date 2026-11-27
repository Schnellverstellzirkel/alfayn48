# ho/arrcls.py TRACE OUT (networks agent 2026-11-24, round 4 idea 8): the board at the first tile sum >= H (H = 22528, 26624) of each game,
# classed by the cells and exponents of its tiles of 1024 and up (canonical under the 8 symmetries), and by the multiset of its tiles
# under 1024 bucketed (count of distinct small values). Win rate per class with at least 60 games, and the spread of class win rates
# against what binomial noise alone gives (chi-square over classes, its degrees of freedom).
import sys, numpy as np, collections, math
v = np.fromfile(sys.argv[1], dtype='<u8'); won = [int(l.split()[0]) for l in open(sys.argv[2])]
z = np.flatnonzero(v == 0); st = np.concatenate(([0], z[:-1] + 1)); sh = np.arange(16, dtype=np.uint64) * 4
def syms(g):
    out = []; a = np.array(g).reshape(4, 4)
    for k in range(4):
        r = np.rot90(a, k); out.append(tuple(r.flatten())); out.append(tuple(r.T.flatten()))
    return out
for H in (22528, 26624):
    cls = collections.defaultdict(list); cls2 = collections.defaultdict(list)
    for g, (a, b) in enumerate(zip(st, z)):
        x = v[a:b][0::2]; e = ((x[:, None] >> sh) & 15).astype(np.int64); s = np.where(e > 0, 1 << e, 0).sum(1)
        i = np.flatnonzero(s >= H)
        if len(i) == 0: continue
        bd = e[i[0]]; big = [int(t) if t >= 7 else 0 for t in bd]; key = min(syms(big))
        nd = len(set(int(t) for t in bd if 0 < t < 7)); cls[key].append(won[g]); cls2[(key, min(nd, 9))].append(won[g])
    for nm, C in (('big-tile frame', cls), ('frame and distinct small tiles', cls2)):
        tot = sum(len(w) for w in C.values()); p = sum(sum(w) for w in C.values()) / tot
        big = [(k, w) for k, w in C.items() if len(w) >= 60]; cov = sum(len(w) for k, w in big)
        chi = sum((sum(w) - len(w) * p) ** 2 / (len(w) * p * (1 - p)) for k, w in big)
        print('H %d, %s: %d games, win %.1f%%, %d classes, %d with 60+ games covering %d games; chi-square %.1f on %d df' % (H, nm, tot, 100 * p, len(C), len(big), cov, chi, len(big) - 1))
        for k, w in sorted(big, key=lambda kw: -sum(kw[1]) / len(kw[1]))[:4] + sorted(big, key=lambda kw: sum(kw[1]) / len(kw[1]))[:3]:
            print('   %s: %d games, %.1f%%' % ((' '.join(map(str, map(int, k)))) if nm.startswith('big') else ' '.join(map(str, map(int, k[0]))) + ' small %d' % k[1], len(w), 100 * sum(w) / len(w)))
