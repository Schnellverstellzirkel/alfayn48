# read1.py: frame retention read. Per arm: win, deaths in 30720-31743 per game that reaches 30720, the square (four largest tiles in a
# 2x2 block) on the first board at 30720, 31232 and 31744, the row (four largest in one line) there, and the source player's own numbers.
import numpy as np, os
W = os.path.dirname(os.path.abspath(__file__)); SH = [np.uint64(4 * i) for i in range(16)]
def shape(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; top = sorted(range(16), key=lambda i: -c[i])[:4]; r = {x // 4 for x in top}; k = {x % 4 for x in top}
    return 'sq' if len(r) == 2 and len(k) == 2 and max(r) - min(r) == 1 and max(k) - min(k) == 1 else ('row' if len(r) == 1 or len(k) == 1 else 'other')
for arm, src in (('tf', 'd8'), ('tf', 'own'), ('s5', 'd8')):
    f = f'{W}/{arm}_{src}_30592'
    if not os.path.exists(f + '.out'): print(arm, src, 'not played'); continue
    won = np.array([int(l.split()[0]) for l in open(f + '.out')]); sw = np.array([[int(x) for x in l.split()] for l in open(f'{W}/pool_{src}_30592.txt')])
    w = np.fromfile(f + '.tr', '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1]); assert len(z) == len(won), (len(z), len(won))
    reach = died = 0; SHP = {t: {'sq': 0, 'row': 0, 'other': 0} for t in (30720, 31232, 31744)}; mv = []
    for gi, (a, e) in enumerate(zip(s0, z)):
        B = w[a:e:2]; nb = np.stack([((B >> s) & np.uint64(15)).astype(np.int64) for s in SH]); sm = np.where(nb > 0, np.int64(1) << nb, 0).sum(0); last = int(sm[-1])
        if last >= 30720: reach += 1; died += (not won[gi]) and last < 31744
        for t in SHP:
            k = int(np.searchsorted(sm, t))
            if k < len(B): SHP[t][shape(int(B[k]))] += 1
    n = len(won); p = won.mean()
    print(f'{arm} from {src} boards at 30592: {n} games, win {100 * p:.2f} +- {100 * (p * (1 - p) / n) ** 0.5:.2f}% (source player from the same boards {100 * sw[:, 0].mean():.2f}%) | deaths in 30720-31743: {died} of {reach} = {100 * died / max(reach, 1):.2f}% (source {100 * np.mean((sw[:, 0] == 0) & (sw[:, 1] >= 30720) & (sw[:, 1] < 31744)):.2f}%)')
    for t in SHP: m = max(sum(SHP[t].values()), 1); print(f'   first board at {t}: {sum(SHP[t].values())} games, square {100 * SHP[t]["sq"] / m:.1f}%, row {100 * SHP[t]["row"] / m:.1f}%, other {100 * SHP[t]["other"] / m:.1f}%')
