# f4d.py (Lean 2026-11-27): are the certain-death afterstates (K1: one empty cell, no equal neighbours, no 4 beside the hole) chosen or
# forced, and what did the exact table (sqX) offer instead? Real boards and afterstates of the 28,000 base games from empty in sqX's
# domain; V(board) and its four move values, and the afterstate value A(x) = mean over holes of 0.9 V(2) + 0.1 V(4), from the probe.
import numpy as np, collections, pickle, glob, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'; X = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'
T = '/mnt/steamlibrary/g2048math/traces/base'
files = [f'{T}/c_a81d905e0877_empty_4000_{i}.tr' for i in range(1, 6)] + [f'{T}/c_a81d905e0877_empty_500_{i}.tr' for i in range(30010, 30026)]
V = {}
for l in open(f'{L}/sqX_xv_probe.txt'):
    p = l.split(); v = float(p[1])
    if v == v: V[int(p[0], 16)] = (v, sorted([float(p[2]), float(p[3]), float(p[4]), float(p[5])], reverse=True))
AF = collections.defaultdict(dict)
for l in open(f'{X}/aft_top.txt'): p = l.split(); AF[int(p[1])][int(p[2])] = int(p[0], 16)
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
NB = [nb(i) for i in range(16)]
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def merges(c): return sum(1 for i in range(16) for j in NB[i] if j > i and c[i] and c[i] == c[j])
def aval(x):
    c = nibs(x); em = [j for j in range(16) if c[j] == 0]; s = 0.0
    for j in em:
        a, b = V.get(x | (1 << (4 * j))), V.get(x | (2 << (4 * j)))
        if a is None or b is None: return None
        s += 0.9 * a[0] + 0.1 * b[0]
    return s / len(em) if em else None
def k1(x):
    c = nibs(x); em = [j for j in range(16) if c[j] == 0]
    if len(em) != 1 or merges(c): return 0
    j = em[0]; t2 = any(c[i] == 1 for i in NB[j]); t4 = any(c[i] == 2 for i in NB[j])
    return 1 if (t2 and not t4) else 2 if (not t2 and t4) else 3 if (not t2 and not t4) else 0   # 1: a 4 kills, 2: a 2 kills, 3: both kill
rows = []; g = 0; bad = 0
for f in files:
    w = np.fromfile(f, '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1]); won = [l.startswith('1') for l in open(f[:-3] + '.out')]
    assert len(won) == len(z), f
    for gi, (a, b) in enumerate(zip(s0, z)):
        gm = w[a:b]; B = gm[0::2]; Xs = gm[1::2]
        for k, x in AF.get(g, {}).items():
            if int(Xs[k]) != x: bad += 1; continue
            bk = int(B[k]); vb = V.get(bk); ax = aval(x); c = nibs(bk); kk = k1(x)
            nxt_dead = (k + 1 == len(Xs)) and (k + 1 < len(B))   # the game ends on the next board with no move
            rows.append((g, k, x, bk, kk, vb[0] if vb else np.nan, vb[1][1] if vb else np.nan, ax if ax is not None else np.nan, sum(1 for q in c if q == 0), int(won[gi]), int(nxt_dead), len(Xs) - 1 - k))
        g += 1
print(g, 'games,', len(rows), 'afterstates in the domain,', bad, 'mismatches with the traces'); pickle.dump(rows, open(f'{L}/f4_path.pkl', 'wb'))
R = np.array([(r[0], r[1], r[4], r[5], r[6], r[7], r[8], r[9], r[10], r[11]) for r in rows], float)
ng = len(np.unique(R[:, 0])); reg = R[:, 3] - R[:, 5]; ok = ~np.isnan(reg)
print(f"{ng} games in the domain; afterstates per game {len(R) / ng:.2f}; win rate of these games {np.mean([r[9] for r in rows if r[1] == min(AF[r[0]])]):.4f}")
print(f"regret of the played move under sqX (V(board) - A(afterstate)), {ok.sum()} decisions with both values: mean {100 * reg[ok].mean():.4f} points, zero (under 1e-6) in {np.mean(np.abs(reg[ok]) < 1e-6):.4f}, sum per game {100 * reg[ok].sum() / ng:.3f} points")
for kk, nm in ((1, 'K1: a 4 kills'), (2, 'a 2 kills'), (3, 'both kill')):
    m = R[:, 2] == kk
    if not m.any(): continue
    mo = m & ok; second = R[mo, 4]; forced = second < 0     # second best move value -1: no second legal move
    print(f"{nm}: {m.sum()} afterstates in {len(np.unique(R[m, 0]))} games ({m.sum() / ng:.4f} a game); the game ends there in {R[m, 8].mean():.4f}; A {np.nanmean(R[m, 5]):.4f}")
    print(f"   with the board's values ({mo.sum()}): played move's regret mean {100 * reg[mo].mean():.4f} points, zero in {np.mean(np.abs(reg[mo]) < 1e-6):.4f}; one legal move only {forced.mean():.4f}; when a second move exists its value is {np.mean(second[~forced]):.4f} against the played {np.mean(R[mo, 5][~forced]):.4f} (gap {100 * np.mean(R[mo, 3][~forced] - second[~forced]):.2f} points)")
