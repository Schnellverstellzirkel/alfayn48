# tl.py (networks agent 2026-11-27, whole-frame line step 1): the frame timeline from traces, ours against macroxue by depth.
# Per game from empty: won (a 32768 on some board), the tile sum of the last board (death window), and at the first board at each
# tile sum threshold with a 16384 and no 32768: the 16384 in a corner (c16), the 8192 next to it (pair), the place of the third tile
# (largest tile under the 8192) relative to the pair: line (next cell along the pair's line), u13 (beside the 8192, off the line: the
# block), u14 (beside the 16384, off the line), other; and the shape of the four largest tiles: line4, square (2x2), L (three in
# line and the fourth beside one of them), other. Output: one table per source.
import numpy as np, glob, sys, collections
M = '/mnt/steamlibrary/g2048math'
TH = [16384, 18432, 20480, 22528, 24576, 25600, 26624, 27648, 28672, 29184, 29696, 30208, 30592, 30720, 31744, 32256, 32640]
WIN = [(0, 16384), (16384, 24576), (24576, 28672), (28672, 30720), (30720, 31744), (31744, 32640), (32640, 99999)]
SH = [np.uint64(4 * i) for i in range(16)]
def adj(a, b): return abs(a // 4 - b // 4) + abs(a % 4 - b % 4) == 1
def cls(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]
    if c.count(14) != 1 or 15 in c: return None
    p14 = c.index(14); c16 = p14 in (0, 3, 12, 15)
    if c.count(13) != 1: return (c16, None, None, None, 0)
    p13 = c.index(13); pair = c16 and adj(p14, p13)
    if not pair: return (c16, False, None, None, 0)
    rest = sorted(((c[i], i) for i in range(16) if i not in (p14, p13) and c[i]), reverse=True)
    if not rest: return (c16, True, None, None, 0)
    e3, p3 = rest[0]; d = p13 - p14; nxt = p13 + d
    inline = 0 <= nxt < 16 and adj(p13, nxt) and (nxt // 4 == p13 // 4 or nxt % 4 == p13 % 4)
    t3 = 'line' if inline and p3 == nxt else ('u13' if adj(p3, p13) else ('u14' if adj(p3, p14) else 'other'))
    sh = None
    if len(rest) > 1:
        p4 = rest[1][1]; cells = {p14, p13, p3, p4}; rows = {x // 4 for x in cells}; cols = {x % 4 for x in cells}
        if len(rows) == 1 or len(cols) == 1: sh = 'line4'
        elif len(rows) == 2 and len(cols) == 2 and max(rows) - min(rows) == 1 and max(cols) - min(cols) == 1: sh = 'square'
        elif t3 == 'line' and any(adj(p4, q) for q in (p14, p13, p3)): sh = 'L'
        else: sh = 'other'
    return (c16, True, t3, sh, e3)
def run(name, files):
    ng = nw = 0; dw = collections.Counter(); T = {t: collections.Counter() for t in TH}; E3 = {t: [] for t in TH}
    for f in files:
        w = np.fromfile(f, '<u8')
        if len(w) < 4: continue
        z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1])
        for a, e in zip(s0, z):
            B = w[a:e:2]
            if len(B) < 50: continue
            nb = np.stack([((B >> s) & np.uint64(15)).astype(np.int64) for s in SH]); sm = np.where(nb > 0, np.int64(1) << nb, 0).sum(0)
            won = bool((nb == 15).any()); ng += 1; nw += won
            if not won:
                fs = int(sm[-1]); dw[next(i for i, (lo, hi) in enumerate(WIN) if lo <= fs < hi)] += 1
            for t in TH:
                k = int(np.searchsorted(sm, t))
                if k >= len(B): break
                r = cls(int(B[k]))
                if r is None: continue
                C = T[t]; C['n'] += 1; C['c16'] += r[0]
                if r[1] is None: C['no8192'] += 1; continue
                C['has13'] += 1; C['pair'] += bool(r[1])
                if r[2]: C['t3_' + r[2]] += 1; E3[t].append(r[4])
                if r[3]: C['sh_' + r[3]] += 1
    print(f'== {name}: {ng} games, win {100 * nw / max(ng, 1):.2f}% +- {100 * (nw / max(ng, 1) * (1 - nw / max(ng, 1)) / max(ng, 1)) ** 0.5:.2f}')
    print('   deaths, % of games, by last tile sum: ' + ', '.join(f'{lo}-{hi - 1 if hi < 99999 else ""}: {100 * dw[i] / max(ng, 1):.2f}' for i, (lo, hi) in enumerate(WIN)))
    n30 = T[30720]['n']
    if n30: print(f'   reach 30720 with a 16384: {n30}; deaths in 30720-31743 per such game: {100 * dw[4] / n30:.2f}%')
    print('   sum     n   c16  pair | third tile: line  u13  u14 other  (2^e) | four largest: line4 square  L other')
    for t in TH:
        C = T[t]; n = C['n']
        if not n: continue
        h = max(C['has13'], 1); p = max(C['pair'], 1); q = max(sum(C[k] for k in C if k.startswith('sh_')), 1)
        print(f'   {t:5d} {n:5d} {100 * C["c16"] / n:5.1f} {100 * C["pair"] / h:5.1f} | {100 * C["t3_line"] / p:5.1f} {100 * C["t3_u13"] / p:5.1f} {100 * C["t3_u14"] / p:5.1f} {100 * C["t3_other"] / p:5.1f}  ({np.mean(E3[t]) if E3[t] else 0:.2f}) | {100 * C["sh_line4"] / q:5.1f} {100 * C["sh_square"] / q:5.1f} {100 * C["sh_L"] / q:5.1f} {100 * C["sh_other"] / q:5.1f}')
    sys.stdout.flush()
R = M + '/macroxue/run/'
run('ours (live conf a81d905e0877, empty_4000_1)', [M + '/traces/base/c_a81d905e0877_empty_4000_1.tr'])
run('macroxue d8', sorted(glob.glob(R + 'mx_d8_n*.bin') + glob.glob(R + 'mx_d8_q*.bin')))
for d in (6, 5, 3): run(f'macroxue d{d}', sorted(glob.glob(R + f'mx_d{d}_*.bin')))
run('macroxue d4 (first 150 files)', sorted(glob.glob(R + 'mx_d4_q*.bin') + glob.glob(R + 'mx_d4_n*.bin'))[:150])
