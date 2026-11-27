# Lean agent 2026-11-23: f94 residual (won minus a win map of f94's 1-ply value) by board class on full and fill boards.
import numpy as np, sys
dt = np.dtype([('b', '<u8'), ('g', '<u4'), ('t', '<u4'), ('left', '<u4'), ('sum', '<u4'), ('v1', '<f4'), ('vc', '<f4'),
               ('file', 'u1'), ('won', 'u1'), ('emp', 'u1'), ('pemp', 'u1'), ('fl', 'u1'), ('pad', 'u1', 3)])
R = np.fromfile(sys.argv[1], dt)
print(f"rows {len(R)}, games {len(np.unique(R['g']))}, win rate per game {R['won'][np.unique(R['g'], return_index=True)[1]].mean():.4f}")
ok = np.isfinite(R['v1'])
won = R['won'].astype(float); s = R['sum'].astype(np.int64); v = R['v1'].astype(float)
fold = (R['g'] * 0x9E3779B1 >> 7) & 1
SB = 256; sb = np.clip((s - 16384) // SB, 0, 63)
samp = (R['fl'] & 1).astype(bool) & ok
p = np.full(len(R), np.nan)
def pava(y, w):
    yy = list(y); ww = list(w); n = [1] * len(y); i = 0
    while i < len(yy) - 1:
        if yy[i] > yy[i + 1]:
            m = (yy[i] * ww[i] + yy[i + 1] * ww[i + 1]) / (ww[i] + ww[i + 1]); yy[i] = m; ww[i] += ww[i + 1]; n[i] += n[i + 1]
            del yy[i + 1], ww[i + 1], n[i + 1]; i = max(i - 1, 0)
        else: i += 1
    return np.repeat(yy, n)
def fitmap(won):
    p = np.full(len(R), np.nan)
    NQ = 40
    for k in range(64):
        for f in (0, 1):
            cal = samp & (sb == k) & (fold != f); app = ok & (sb == k) & (fold == f)
            if app.sum() == 0: continue
            if cal.sum() < 200:   # widen to the neighbour bins
                cal = samp & (abs(sb - k) <= 2) & (fold != f)
            vv = v[cal]; yy = won[cal]
            qs = np.unique(np.quantile(vv, np.linspace(0, 1, NQ + 1)))
            idx = np.clip(np.searchsorted(qs, vv, 'right') - 1, 0, len(qs) - 2)
            cnt = np.bincount(idx, minlength=len(qs) - 1).astype(float); sw = np.bincount(idx, yy, minlength=len(qs) - 1)
            cen = np.bincount(idx, vv, minlength=len(qs) - 1)
            m = cnt > 0; rate = sw[m] / cnt[m]; cen = cen[m] / cnt[m]; w = cnt[m]
            mono = pava(rate, w)
            p[app] = np.interp(v[app], cen, mono)
    return p
p = fitmap(won)
res = won - p
# features of the board to move
B = R['b']; E = ((B[:, None] >> (np.arange(16, dtype=np.uint64) * np.uint64(4))) & np.uint64(15)).astype(np.int8)
idx = np.arange(16).reshape(4, 4); SY = []
for k in range(4):
    r = np.rot90(idx, k); SY.append(r.flatten()); SY.append(r.T.flatten())
mx = E.max(1)
def chainlen(O):
    L = np.ones(len(O), int); alive = np.ones(len(O), bool)
    for j in range(1, 4):
        alive &= (O[:, j] < O[:, j - 1]) & (O[:, j] > 0); L += alive
    return L
best = np.full(len(R), -1); bestsc = np.full(len(R), -1); OR = np.zeros_like(E)
for si, P in enumerate(SY):
    O = E[:, P]; cand = O[:, 0] == mx
    sc = chainlen(O) * 32 + O[:, 1]
    up = cand & (sc > bestsc); bestsc[up] = sc[up]; OR[up] = O[up]
corner = bestsc >= 0
L = np.where(corner, bestsc // 32, 0)
O = OR.reshape(-1, 4, 4)
hp = (O[:, :, 1:] == O[:, :, :-1]) & (O[:, :, 1:] > 0); vp = (O[:, 1:, :] == O[:, :-1, :]) & (O[:, 1:, :] > 0)
# pairs when not cornered: count on the raw board
Er = E.reshape(-1, 4, 4)
np_raw = ((Er[:, :, 1:] == Er[:, :, :-1]) & (Er[:, :, 1:] > 0)).sum((1, 2)) + ((Er[:, 1:, :] == Er[:, :-1, :]) & (Er[:, 1:, :] > 0)).sum((1, 2))
npairs = np_raw
# location of the pair nearest row 1: 0 row 1, 1 between rows 1 and 2, 2 row 2, 3 lower; value of that pair
loc = np.full(len(R), 9); pval = np.zeros(len(R), int)
def take(mask, l, val):
    global loc, pval
    up = mask & (l < loc) | (mask & (l == loc) & (val < pval))
    loc = np.where(up, l, loc); pval = np.where(up, val, pval)
for r in range(4):
    for c in range(3):
        take(hp[:, r, c] & corner, min(2 * r, 3) if r < 2 else 3, O[:, r, c])
for r in range(3):
    for c in range(4):
        take(vp[:, r, c] & corner, 1 if r == 0 else 3, O[:, r, c])
pcls = np.where(pval <= 2, 0, np.where(pval <= 6, 1, 2))
full = (R['emp'] == 0) & ok
# fill board: full, and the board to move before it was not full (no full row of the same game at t - 1)
key = R['g'].astype(np.int64) * (1 << 24) + R['t'].astype(np.int64)
fk = np.sort(key[full])
prevfull = np.zeros(len(R), bool); q = key - 1; j = np.searchsorted(fk, q); j = np.minimum(j, len(fk) - 1); prevfull = fk[j] == q
fill = full & ~prevfull & (R['t'] > 0)
print(f"full boards {full.sum()}, fill boards {fill.sum()}")
g = R['g']; half = R['file'] % 2
def stat(m):
    n = int(m.sum())
    if n < 30: return None
    r = res[m]; gg = g[m]; mu = r.mean()
    ug, inv = np.unique(gg, return_inverse=True)
    Rg = np.bincount(inv, r); Ng = np.bincount(inv)
    se = np.sqrt(((Rg - Ng * mu) ** 2).sum()) / n
    hs = [res[m & (half == h)].mean() if (m & (half == h)).sum() else np.nan for h in (0, 1)]
    # contrast against the whole set of its block (CUR), clustered by game
    ra = res[CUR]; ga = g[CUR]; mua = ra.mean(); na = len(ra)
    allg = np.unique(np.r_[ug, np.unique(ga)])
    cg = np.zeros(len(allg)); i1 = np.searchsorted(allg, ug); cg[i1] += (Rg - Ng * mu) / n
    ua, inva = np.unique(ga, return_inverse=True); Ra = np.bincount(inva, ra); Na = np.bincount(inva)
    i2 = np.searchsorted(allg, ua); cg[i2] -= (Ra - Na * mua) / na
    cse = np.sqrt((cg ** 2).sum())
    return n, len(ug), mu, se, hs, won[m].mean(), p[m].mean(), mu - mua, cse
def line(name, m):
    st = stat(m)
    if st is None: print(f"    {name:38s} n < 30"); return
    n, ng, mu, se, hs, w, pp, c, cse = st
    flag = ' *' if abs(c) > 2.5 * cse and abs(mu) > 0.02 and ng >= 50 and np.sign(hs[0]) == np.sign(hs[1]) else ''
    print(f"    {name:38s} boards {n:8d} games {ng:5d} | won {100*w:5.1f} map {100*pp:5.1f} | resid {100*mu:+6.2f} +- {100*se:4.2f} | against all {100*c:+6.2f} +- {100*cse:4.2f} | halves {100*hs[0]:+6.2f} {100*hs[1]:+6.2f}{flag}")

print("\nALL BOARDS TO MOVE (1/8 sample), by empty cells and corner")
for lo, hi in ((16384, 28672), (28672, 30720), (30720, 31744), (31744, 32768)):
    S0 = samp & (s >= lo) & (s < hi); CUR = S0
    print(f"\nsample, tile sum {lo} to {hi}"); line('all', S0)
    line('max not in a corner', S0 & ~corner)
    line('max not in a corner, 0-1 empty', S0 & ~corner & (R['emp'] <= 1))
    line('max not in a corner, 2-3 empty', S0 & ~corner & (R['emp'] >= 2) & (R['emp'] <= 3))
    line('max not in a corner, 4+ empty', S0 & ~corner & (R['emp'] >= 4))
    line('cornered, 8192 not next to it', S0 & corner & (O[:, 0, 1] != 13))
    line('two 16384s on the board', S0 & ((E == 14).sum(1) >= 2))
# per game: the first board (full or sampled) at sum >= LO with the 16384 out of every corner; its map against the win
for nm0, m0 in (('full', full), ('sample', samp)):
    CUR = m0 & (s >= 32768); print(f"\n{nm0} boards with tile sum 32768 or more, no 32768 yet"); line('all', CUR); line('max not in a corner', CUR & ~corner); line('two 16384s', CUR & ((E == 14).sum(1) >= 2))
print("\nFIRST EVENT PER GAME: map at the first board with the max out of the corners, against the game's win")
gl = np.unique(g[s >= 28672]); NG = len(gl)
for lo in (28672, 30720, 31744):
    pass
for lo in (28672, 30720, 31744):
    m = ok & (s >= lo) & (s < 32768) & ~corner & (full | samp)
    order = np.lexsort((R['t'][m], g[m])); gm = g[m][order]; first = np.r_[True, gm[1:] != gm[:-1]]
    pm = p[m][order][first]; wm = won[m][order][first]
    print(f"  from {lo}: {first.sum()} games of {NG} reaching 28672 | won {100*wm.mean():.1f}% | map {100*pm.mean():.1f}% | lost against the map {first.sum()*(pm.mean()-wm.mean()):.0f} games = {100*first.sum()*(pm.mean()-wm.mean())/NG:.2f} points of P(32768) of the games reaching 28672")
