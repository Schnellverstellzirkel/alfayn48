# readc.py: judge read of the curriculum wave. Arms f94 and w1 at rung 3, table-free, from the held-out square entries at 30592,
# the same seeds in both arms. Per arm: win, deaths in 30720-31743 per game that reaches 30720, the square (four largest tiles in a
# 2x2 block) on the first board at 31744. Then the paired difference w1 minus f94 on the win and on the cascade deaths.
import numpy as np, os
C = os.path.dirname(os.path.abspath(__file__)); SH = [np.uint64(4 * i) for i in range(16)]
def sq(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; top = sorted(range(16), key=lambda i: -c[i])[:4]; r = {x // 4 for x in top}; k = {x % 4 for x in top}
    return len(r) == 2 and len(k) == 2 and max(r) - min(r) == 1 and max(k) - min(k) == 1
R = {}
for a in ('f94', 'w1'):
    W_, D_, S_ = [], [], []
    for s in (201, 202):
        f = f'{C}/j_{a}_{s}'
        if not os.path.exists(f + '.out'): continue
        won = [int(l.split()[0]) for l in open(f + '.out')]; w = np.fromfile(f + '.bin', '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1]); assert len(z) == len(won)
        for gi, (x, e) in enumerate(zip(s0, z)):
            B = w[x:e:2]; nb = np.stack([((B >> h) & np.uint64(15)).astype(np.int64) for h in SH]); sm = np.where(nb > 0, np.int64(1) << nb, 0).sum(0); last = int(sm[-1])
            k = int(np.searchsorted(sm, 31744)); W_.append(won[gi]); D_.append(int((not won[gi]) and 30720 <= last < 31744)); S_.append(int(k < len(B) and sq(int(B[k]))))
    if not W_: print(a, 'not played'); continue
    R[a] = (np.array(W_), np.array(D_)); n = len(W_); p = np.mean(W_)
    print(f'{a}: {n} games, win {100 * p:.2f} +- {100 * (p * (1 - p) / n) ** 0.5:.2f}%, deaths in 30720-31743 {100 * np.mean(D_):.2f}%, square at 31744 {100 * np.mean(S_):.1f}% of games')
if len(R) == 2 and len(R['f94'][0]) == len(R['w1'][0]):
    for i, nm in ((0, 'win'), (1, 'cascade deaths')):
        d = R['w1'][i] - R['f94'][i]; print(f'w1 minus f94, {nm}: {100 * d.mean():+.2f} +- {100 * d.std(ddof=1) / len(d) ** 0.5:.2f} points ({int((d > 0).sum())} up, {int((d < 0).sum())} down)')
