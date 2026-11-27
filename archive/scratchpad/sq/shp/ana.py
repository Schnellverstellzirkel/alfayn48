# ana.py: read the exact solve of the three arrival shapes (probe_out0.txt = exits worth 0, probe_out1.txt = exits worth 1).
# Per shape: exact value at the first board of 32512 and more, move loss of our play (value minus the value of the move we
# played, from the afterstate in the trace) by tile-sum band, and the boards where our play loses most.
import numpy as np, random
from collections import defaultdict
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/shp/'
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
def fsym(b, k):
    M = (1 << 64) - 1
    if k & 4:
        a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12); a &= M
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24); b &= M
    if k & 1: b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12); b &= M
    if k & 2: b = ((b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | (b << 48)) & M
    return b
def dec(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def enc(c): return sum(int(v) << (4 * i) for i, v in enumerate(c))
def row(r):
    t = [x for x in r if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(c, dd):
    g = [c[4 * r:4 * r + 4] for r in range(4)]
    if dd == 1: g = [row(x[::-1])[::-1] for x in g]
    elif dd == 0: g = [row(x) for x in g]
    else:
        cols = [[g[r][k] for r in range(4)] for k in range(4)]
        cols = [row(x) if dd == 2 else row(x[::-1])[::-1] for x in cols]
        g = [[cols[k][r] for k in range(4)] for r in range(4)]
    return [x for r in g for x in r]
def show(c): return ' / '.join(' '.join(('%d' % (1 << int(v)) if v else '.') for v in c[4 * r:4 * r + 4]) for r in range(4))
PR = {}
import os
for o in (0, 1):
    if not os.path.exists(S + f'probe_out{o}.txt') or (o == 1 and os.path.exists(S + 'solve.txt') and 'outv 1' in open(S + 'solve.txt').read() and 'probe: mean' not in open(S + 'solve.txt').read().split('outv 1')[1]): continue
    for l in open(S + f'probe_out{o}.txt'):
        x = l.split(); PR.setdefault(int(x[0], 16), {})[o] = (float(x[1]), [float(v) for v in x[2:6]], int(x[6]))
L = [l.split() for l in open('/mnt/steamlibrary/g2048math/techA/loss/free/c6.txt')]
random.seed(7); s1 = [l for l in L if l[5] == '2_3_4_5']; pick = random.sample(s1, 150) + [l for l in L if l[5] in ('2_6_5_3', '2_11_4_5')]
NAME = {'2_3_4_5': 'shape 1', '2_6_5_3': 'shape 2', '2_11_4_5': 'shape 3'}
first = defaultdict(list); loss = defaultdict(lambda: defaultdict(list)); worst = defaultdict(list); miss = defaultdict(int)
BANDS = [(32512, 32640), (32640, 32768), (32768, 33000)]
for l in pick:
    gi = int(l[0]); won = l[1] == '1'; g = d[st[gi]:z[gi]]; G = g[0::2]; A = g[1::2]; ka = len(G) - 1 - int(l[2]); f = None
    gl = defaultdict(float)
    for t in range(ka, len(G)):
        b = int(G[t]); c = dec(b); s = sum(1 << v for v in c if v)
        if s < 32512: continue
        if b not in PR or 0 not in PR[b]: miss[l[5]] += 1; continue
        v0, m0, tn = PR[b][0]; v1 = PR[b].get(1, (float('nan'),))[0]
        if f is None: f = (v0, v1, won, c); first[l[5]].append(f)
        if t >= len(A): continue
        a = int(A[t]); pd = next((dd for dd in range(4) if enc(mv(c, dd)) == a), None)
        if pd is None: continue
        ta = fsym(a, tn); tb = dec(fsym(b, tn)); dp = next(dd for dd in range(4) if enc(mv(tb, dd)) == ta)
        q = m0[dp]; ls = v0 - q
        for lo, hi in BANDS:
            if lo <= s < hi: gl[(lo, hi)] += ls
        mq = {}
        for e in range(4):
            ae = enc(mv(c, e))
            if ae == b: continue
            te = fsym(ae, tn); de = next(dd for dd in range(4) if enc(mv(tb, dd)) == te); mq['LRUD'[e]] = round(m0[de], 3)
        worst[l[5]].append((ls, gi, won, s, show(c), 'LRUD'[pd], mq))
    for k in BANDS: loss[l[5]][k].append(gl[k])
for sname in ('2_3_4_5', '2_6_5_3', '2_11_4_5'):
    F = first[sname]; v0 = np.array([x[0] for x in F]); v1 = np.array([x[1] for x in F]); w = np.array([x[2] for x in F])
    print(f'== {NAME[sname]}: {len(F)} games at 32512 in the table (boards not in the table {miss[sname]}); exact value there {v0.mean():.4f} (exits 0) to {v1.mean():.4f} (exits 1); win {w.mean():.3f}')
    print('   move loss of our play per game (exits 0), by tile sum:', ', '.join(f'{lo}-{hi} {np.mean(loss[sname][(lo, hi)]):.4f}' for lo, hi in BANDS))
    lay = defaultdict(list)
    for x in F: lay[' '.join(f'{i}:{1 << int(x[3][i])}' for i in range(16) if x[3][i] >= 9)].append(x)
    for a, q in sorted(lay.items(), key=lambda y: -len(y[1]))[:4]:
        print(f'   at 32512, {a}: {len(q)} games, exact {np.mean([y[0] for y in q]):.4f} to {np.mean([y[1] for y in q]):.4f}, win {np.mean([y[2] for y in q]):.3f}')
    for x in sorted(worst[sname], reverse=True)[:6]: print('   loss', round(x[0], 4), 'game', x[1], 'won', x[2], 'sum', x[3], ':', x[4], '| played', x[5], x[6])
