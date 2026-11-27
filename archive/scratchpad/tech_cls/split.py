# techniques agent A, 2026-11-21 (user rule: no closes on a whole average): split existing paired results by board class.
# Per line, every class with n >= 20 is printed with its paired mean and error; classes at z >= 2 are marked. With about 25 classes a
# line, about 0.6 pass z >= 2 by chance, so every marked class needs a fresh paired test of that condition alone.
import sys, re, math, collections, struct
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
sys.path.insert(0, S); import numpy as np, mx_cmp2 as X
def ex(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def ts(c): return sum(1 << v for v in c if v)
BANDS = [16384, 24576, 28672, 29696, 30720, 31744, 32256, 32512, 32640, 32768]
def classes(b):
    c = ex(b); s = ts(c); m = max(c); e = c.count(0); out = {}
    out['band'] = max(x for x in BANDS if x <= s) if s >= 16384 else 0
    out['empty'] = '0-1' if e <= 1 else '2-3' if e <= 3 else '4-5' if e <= 5 else '6+'
    out['corner'] = 'held' if any(c[i] == m for i in (0, 3, 12, 15)) else 'broken'
    top = tuple(sorted(sorted(range(16), key=lambda i: (-X.canon(np.array([c], np.uint8))[0][i], i))[:4]))
    out['shape'] = {1: 'row', 2: 'block'}.get(X.cls(np.array([list(top)]), X.CL4)[0], 'other')
    out['moves'] = sum(1 for d in range(4) if X.slide_board(c, d) != c)
    out['second'] = sorted(c)[-2]   # rank of the second largest tile
    return out
def report(name, rows):  # rows: (board, diff in win share, extra class dict)
    print(f"\n=== {name}: {len(rows)} paired units, mean {100*np.mean([r[1] for r in rows]):+.2f}")
    keys = collections.defaultdict(list)
    for b, d, extra in rows:
        cl = classes(b); cl.update(extra)
        for k, v in cl.items(): keys[(k, v)].append(d)
    for (k, v), ds in sorted(keys.items(), key=lambda kv: (kv[0][0], str(kv[0][1]))):
        n = len(ds)
        if n < 20: continue
        mu = np.mean(ds); se = np.std(ds, ddof=1) / math.sqrt(n); z = mu / se if se > 0 else 0
        print(f"  {'**' if z >= 2 else '  '} {k}={v}: n {n} | {100*mu:+.2f} +- {100*se:.2f} | z {z:+.1f}")
# 1. return to the table: returning minus played, 600 boards, 5 rollouts per arm
D = S + '/tech_fall/rr'; ix = [l.split() for l in open(D + '/idx.txt')]
a = [int(l.split()[0]) for l in open(D + '/P.out')]; q = [int(l.split()[0]) for l in open(D + '/Q.out')]
P = collections.defaultdict(list); Q = collections.defaultdict(list); T = {}
for (k, t), x, y in zip(ix, a, q): P[int(k)].append(x); Q[int(k)].append(y); T[int(k)] = t
rows = []; k = 0
for t, n in (('st11k', 300), ('uni6x', 200), ('uni8q', 100)):
    L = [l.split() for l in open(f'{S}/tech_fall/ret_{t}.txt')]; step = len(L) / n
    for i in range(n):
        r = L[int(i * step)]; rows.append((int(r[0], 16), np.mean(Q[k]) - np.mean(P[k]), {'table': t, 'share_played': '<0.25' if float(r[3]) < 0.25 else '0.25-0.5'})); k += 1
report('return to the table (returning minus played)', rows)
# 2. the record player's d8 move: theirs minus ours, 10 rollouts per arm
D = S + '/tech_mx'; ours = [l.split() for l in open(D + '/boards.txt')]
mx = [re.findall(r'[0-9a-f]{16}', l) for l in open(D + '/mxout.txt') if re.search(r'[0-9a-f]{16} [0-9a-f]{16}', l)]
idx = [int(l) for l in open(D + '/idx_p1.txt')]; o = [int(l.split()[0]) for l in open(D + '/o_p1.out')]; t = [int(l.split()[0]) for l in open(D + '/t_p1.out')]
O = collections.defaultdict(list); TT = collections.defaultdict(list)
for kk, x, y in zip(idx, o, t): O[kk].append(x); TT[kk].append(y)
def kind(kk):
    b = ex(int(ours[kk][3], 16)); xt = ex(int(mx[kk][1], 16))
    if xt.index(14) != b.index(14): return '16384'
    if any(xt[i] != b[i] and b[i] >= 11 for i in range(16)): return 'chain'
    return 'keeps'
def mdir(b, x):
    c = ex(b)
    for d in range(4):
        if sum(int(v) << (4 * i) for i, v in enumerate(X.slide_board(c, d))) == x: return 'LRUD'[d]
    return '?'
rows = []
for kk in sorted(O):
    if kind(kk) != 'keeps': continue
    b = int(ours[kk][3], 16); rows.append((b, np.mean(TT[kk]) - np.mean(O[kk]), {'their_dir': mdir(b, int(mx[kk][1], 16)), 'our_dir': mdir(b, int(ours[kk][4], 16))}))
report("record player's d8 move on chain-keeping boards (theirs minus ours)", rows)
# 3. the corner step-out: step-out (b) minus table (a), 291 boards
D = S + '/tech_so/a3'; L = [l.split() for l in open(S + '/cornerum_fired.txt') if len(l.split()) >= 3]
idx = [tuple(map(int, l.split())) for l in open(f'{D}/idx_p1.txt')]
A = [int(l.split()[0]) for l in open(f'{D}/a_p1.out')]; B = [int(l.split()[0]) for l in open(f'{D}/b_p1.out')]
WA = collections.defaultdict(list); WB = collections.defaultdict(list)
for (kk, band), x, y in zip(idx, A, B): WA[kk].append(x); WB[kk].append(y)
kindso = [l.strip() for l in open(S + '/tech_so/kind.txt')]
report('corner step-out (step-out minus table move)', [(int(L[kk][0], 16), np.mean(WB[kk]) - np.mean(WA[kk]), {'kind': kindso[kk]}) for kk in sorted(WA)])
# 4. game-level pairs split by the entry board: tfeed (5 chunks), opening 1% and 5% (chunk 0)
def pairs(name, pool_chunks, A_outs, B_outs):
    rows = []
    for pc, fa, fb in zip(pool_chunks, A_outs, B_outs):
        d = open(pc, 'rb').read(); ent = struct.unpack(f'<{len(d)//8}Q', d)
        wa = [int(l.split()[0]) for l in open(fa)]; wb = [int(l.split()[0]) for l in open(fb)]
        rows += [(e, y - x, {}) for e, x, y in zip(ent, wa, wb)]
    report(name, rows)
F = S + '/tech_feed'; pairs('tfeed (feed minus base, by entry board)', [f'{F}/chunk{c}.bin' for c in range(5)], [f'{F}/base{c}.out' for c in range(5)], [f'{F}/feed{c}.out' for c in range(5)])
O_ = S + '/tech_open'; pairs('opening 1% (steer minus off, by entry board)', [f'{O_}/pc0.bin'], [f'{O_}/off0.out'], [f'{O_}/on0.out'])
pairs('opening 5% (steer minus off, by entry board)', [f'{O_}/pc0.bin'], [f'{O_}/off0.out'], [f'{O_}/o5_0.out'])
