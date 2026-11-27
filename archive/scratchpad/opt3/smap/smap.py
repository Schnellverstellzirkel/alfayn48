# data agent 2026-11-27 13:40 (coordinator): the 4-spawn sensitivity map. Per window of tile sum from 16384 to 32768, ours (28,000 base
# games from empty, conf a81d905e0877) and macroxue d8 (989 games from empty): reach, loss in the window and the following 1024, the share
# of all losses that fall in the window, and the slopes per extra 4. The regressor is the excess 4 count x = n4 - 0.1 spawns over the spawns
# in the window (up to the death). Spawn values are random and independent of the board, so x has mean zero and the slope is the average
# effect of a 4 instead of a 2 on those spawns. No spawn-count control: a game that crosses the window has 2 n2 + 4 n4 = 512, so the count
# is collinear with x (that broke the first pass). Two outcomes: the loss in the window + 1024, and the final loss (the effect on the result).
# Points: 100 reach b_final sd(x) per SD of 4 luck; and 100 reach b_final E[n4] = the first-order points the window's 4s cost against 2s.
# Feed axis: spawn on an empty cell next to the end of the chain (greedy path down from the largest tile), chain end 64+ (b) or under (s).
import numpy as np, sys
S = sys.argv[1]
def load(f):
    R = np.array([[int(x) for x in l.split()] for l in open(f) if len(l.split()) == 3 + 32 * 7], dtype=np.int64)
    return R[:, 1], R[:, 2], R[:, 3:].reshape(-1, 32, 7)
def ols(y, X):
    X = np.column_stack([np.ones(len(y))] + X)
    if y.std() == 0 or np.linalg.matrix_rank(X) < X.shape[1]: return np.zeros(X.shape[1]), np.full(X.shape[1], np.nan)
    b, *_ = np.linalg.lstsq(X, y, rcond=None); e = y - X @ b; XtXi = np.linalg.inv(X.T @ X)
    V = XtXi @ (X.T * e ** 2) @ X @ XtXi * len(y) / max(len(y) - X.shape[1], 1); return b, np.sqrt(np.diag(V))
def window(won, last, W, lo, hi):
    s0, s1 = 16384 + 512 * lo, 16384 + 512 * hi
    r = W[:, lo:hi, 0].max(1) == 1; c = W[r][:, lo:hi, 1:].sum(1)
    n2 = c[:, 0::2]; n4 = c[:, 1::2]; nsp = (n2 + n4).sum(1); x = n4.sum(1) - 0.1 * nsp; xc = [n4[:, k] - 0.1 * (n2[:, k] + n4[:, k]) for k in range(3)]
    lw = ((won[r] == 0) & (last[r] >= s0) & (last[r] < s1 + 1024)).astype(float); lf = (won[r] == 0).astype(float)
    inw = ((won == 0) & (last >= s0) & (last < s1)).sum()
    bw, sw = ols(lw, [x]); bf, sf = ols(lf, [x]); bc, sc = ols(lf, xc); bcw, scw = ols(lw, xc)
    return dict(s0=s0, s1=s1, reach=r.mean(), n=int(r.sum()), lw=lw.mean(), inw=inw, bw=bw[1], sw=sw[1], bf=bf[1], sf=sf[1], sdx=x.std(), m4=n4.sum(1).mean(),
                bc=bc[1:], sc=sc[1:], bcw=bcw[1:], scw=scw[1:], cls=(n2 + n4).sum(0) / max(nsp.sum(), 1), m4c=n4.mean(0))
res = {}
for name, f, step in (('ours', 'ours.txt', 1), ('ours pooled by 2048', 'ours.txt', 4), ('d8 pooled by 2048', 'd8.txt', 4), ('ours pooled by 4096', 'ours.txt', 8), ('d8 pooled by 4096', 'd8.txt', 8)):
    won, last, W = load(f'{S}/smap/{f}'); nl = int((won == 0).sum())
    print(f'== {name}: {len(won)} games, win {won.mean():.4f}, losses {nl}')
    print('  window: reach n | loss in window+1024 | slope on it per extra 4 (se) | slope on the final loss (se) z | share of all losses in the window | pts/SD of 4 luck | pts the 4s cost | feed b/s share | final-loss slope per 4 on feed b, feed s, other (se)')
    for lo in range(0, 32, step):
        d = window(won, last, W, lo, lo + step); res[(name, lo)] = d
        if d['n'] < 30: continue
        z = d['bf'] / d['sf'] if d['sf'] > 0 else 0
        print(f"  {d['s0']}-{d['s1']}: {d['reach']:.3f} {d['n']:6d} | {d['lw']:.4f} | {100 * d['bw']:+.3f} ({100 * d['sw']:.3f}) | {100 * d['bf']:+.3f} ({100 * d['sf']:.3f}) z {z:+.1f} | {d['inw'] / max(nl, 1):.3f} | "
              f"{100 * d['reach'] * d['bf'] * d['sdx']:+.3f} | {100 * d['reach'] * d['bf'] * d['m4']:+.2f} | {d['cls'][0]:.3f}/{d['cls'][1]:.3f} | "
              + ' '.join(f"{100 * b:+.3f} ({100 * s:.3f})" for b, s in zip(d['bc'], d['sc'])))
print('== gap by 2048 window: (our slope - d8 slope) on the final loss, and the points our extra fragility costs = 100 reach_ours (b_ours - b_d8) E[n4]_ours')
for lo in range(0, 32, 4):
    a, b = res[('ours pooled by 2048', lo)], res[('d8 pooled by 2048', lo)]
    g = a['bf'] - b['bf']; sg = np.hypot(a['sf'], b['sf'])
    print(f"  {a['s0']}-{a['s1']}: ours {100 * a['bf']:+.3f} ({100 * a['sf']:.3f}) d8 {100 * b['bf']:+.3f} ({100 * b['sf']:.3f}) gap {100 * g:+.3f} ({100 * sg:.3f}) pts {100 * a['reach'] * g * a['m4']:+.2f} ({100 * a['reach'] * sg * a['m4']:.2f}) | d8 losses in window {b['inw']}")
