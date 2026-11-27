# rl.py: helpers for rule induction on masked-table moves (techniques agent A, 2026-11-24)
import numpy as np
def load(path):
    W = 4 if 'u8l' in path else 3; a = np.fromfile(path, dtype='<u8'); a = a[:len(a) // W * W].reshape(-1, W); tb, pk, g = a[:, 0], a[:, 1], a[:, 2]
    X = dict(lw=a[:, 3]) if W == 4 else {}
    return X | dict(tb=tb, m=(pk & 15).astype(np.int8), l=((pk >> np.uint64(4)) & np.uint64(15)).astype(np.int8), p=((pk >> np.uint64(8)) & np.uint64(15)).astype(np.int8),
             t=((pk >> np.uint64(12)) & np.uint64(15)).astype(np.int8), j=((pk >> np.uint64(16)) & np.uint64(0xffff)).astype(np.int32), f=((pk >> np.uint64(32)) & np.uint64(0xff)).astype(np.int16),
             won=((pk >> np.uint64(40)) & np.uint64(1)).astype(np.int8), s=((pk >> np.uint64(48)) * np.uint64(2)).astype(np.int64), g=g.astype(np.int64))
def cells(tb): return np.stack([((tb >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8) for i in range(16)], 1)
# row LUT over 16-bit rows (nibble k = position k), slide toward position 0
LR = np.zeros(65536, np.int32); LC = np.zeros(65536, np.int8); LM = np.zeros(65536, np.int8); LS = np.zeros(65536, np.int64)
for x in range(65536):
    t = [(x >> (4 * k)) & 15 for k in range(4)]; t = [v for v in t if v]; o = []; k = 0; c = 0; mx = 0; sc = 0
    while k < len(t):
        if k + 1 < len(t) and t[k] == t[k + 1]: v = min(t[k] + 1, 15); o.append(v); c += 1; mx = max(mx, v); sc += 1 << v; k += 2
        else: o.append(t[k]); k += 1
    LR[x] = sum(v << (4 * k) for k, v in enumerate(o)); LC[x] = c; LM[x] = mx; LS[x] = sc
LINES = {  # direction -> 4 lines, each a list of 4 cell indices from the far side (position 0 = where tiles go)
    'L': [[4*r+c for c in range(4)] for r in range(4)], 'R': [[4*r+3-c for c in range(4)] for r in range(4)],
    'U': [[4*r+c for r in range(4)] for c in range(4)], 'D': [[4*(3-r)+c for r in range(4)] for c in range(4)]}
def move(C, name):  # C: (N,16) exps; returns new C, merge count, max merged exp, merge score
    N = C.shape[0]; out = np.zeros_like(C); cnt = np.zeros(N, np.int16); mx = np.zeros(N, np.int8); sc = np.zeros(N, np.int64)
    for ln in LINES[name]:
        key = sum(C[:, ln[k]].astype(np.int32) << (4 * k) for k in range(4)); r = LR[key]
        for k in range(4): out[:, ln[k]] = (r >> (4 * k)) & 15
        cnt += LC[key]; mx = np.maximum(mx, LM[key]); sc += LS[key]
    return out, cnt, mx, sc
import itertools
PERMS = list(itertools.permutations(range(4)))
def features(D):
    C = rl_cells = cells(D['tb']); N = len(C); F = {}; names = []
    for i in range(16): F[f'c{i}'] = C[:, i]
    F['empty'] = (C == 0).sum(1)
    # Lean 9.95's class key (coordinator): row 1 cell by cell (c4..c7 above), the stub = the largest tile under 256 and its cell, rows 2 and 3 as a bag
    sm = np.where(C < 8, C, 0); F['stubv'] = sm.max(1); F['stubc'] = sm.argmax(1).astype(np.int16)
    # the fresh chain after each multiple of 256 (coordinator): tile sum mod 256, the cell of the newest 256 and of the 512, their distance,
    # and the distance from the stub (largest tile under 256) to the 256
    F['smod'] = ((D['s'] % 256) // 2).astype(np.int16)
    has8 = (C == 8).any(1); has9 = (C == 9).any(1); c8 = np.where(has8, (C == 8).argmax(1), 16); c9 = np.where(has9, (C == 9).argmax(1), 16)
    F['c256'] = c8.astype(np.int16); F['c512'] = c9.astype(np.int16)
    md = lambda a, b: np.where((a < 16) & (b < 16), np.abs(a // 4 - b // 4) + np.abs(a % 4 - b % 4), 9)
    F['d256_512'] = md(c8, c9).astype(np.int16); F['dstub256'] = md(sm.argmax(1), c8).astype(np.int16)
    for v in range(1, 8): F[f'bag{v}'] = (sm[:, 8:] == v).sum(1).astype(np.int16)
    chain = C >= 8
    for d, nm in enumerate('LRUD'):
        A, cnt, mx, sc = move(C, nm); leg = (A != C).any(1)
        F[f'leg{nm}'] = leg.astype(np.int8); F[f'mer{nm}'] = cnt; F[f'emp{nm}'] = (A == 0).sum(1); F[f'mx{nm}'] = mx
        F[f'ck{nm}'] = (chain & (A == C)).sum(1); F[f'row0{nm}'] = (A[:, :4] == C[:, :4]).all(1).astype(np.int8)
        F[f'row1{nm}'] = (A[:, 4:8] == C[:, 4:8]).all(1).astype(np.int8)
        for k, v in relational(A).items(): F[f'{k}{nm}'] = np.where(leg, v, -1 if k != 'p1024' else 17).astype(np.int16) + 1
        if 'lw' in D:
            w = (D['lw'] >> np.uint64(16 * d)) & np.uint64(0xffff); F[f'inl{nm}'] = (w & np.uint64(1)).astype(np.int8)
            n2 = ((w >> np.uint64(1)) & np.uint64(31)).astype(np.int16); n4 = ((w >> np.uint64(6)) & np.uint64(31)).astype(np.int16); ne = ((w >> np.uint64(11)) & np.uint64(31)).astype(np.int16)
            F[f'sp2{nm}'] = n2; F[f'sp4{nm}'] = n4; F[f'spx{nm}'] = ne - n2   # spawns of a 2 that leave the list
            F[f'sh{nm}'] = np.where(ne > 0, (16 * n2) // np.maximum(ne, 1), 0).astype(np.int16)   # share of 2-spawns in the list, in 16ths
    return F
def permok(D):  # (N, 24) bool: the first legal move of the order is in the mask. With list data the hard rule comes first:
    # a move whose afterstate leaves the arrangements is never played (it is never in the mask), unless no legal move stays inside.
    l, m = D['l'], D['m']; N = len(l); out = np.zeros((N, 24), bool)
    if 'lw' in D:
        inl = sum(((((D['lw'] >> np.uint64(16 * d)) & np.uint64(1)) == 1).astype(np.int8) << d) for d in range(4)).astype(np.int8) & l
        l = np.where(inl != 0, inl, l).astype(np.int8)
    for k, perm in enumerate(PERMS):
        pick = np.full(N, -1, np.int64)
        for d in perm[::-1]: pick = np.where((l >> d) & 1 == 1, d, pick)
        out[:, k] = (m >> pick) & 1 == 1
    return out
def load_rec(path):  # recx format: played as the 'mask' (one-hot) so the same learners apply; cm = our table's mask (canonical frame)
    a = np.fromfile(path, dtype='<u8').reshape(-1, 3); tb, pk, g = a[:, 0], a[:, 1], a[:, 2]; u = np.uint64
    return dict(tb=tb, m=(pk & u(15)).astype(np.int8), p=(pk & u(15)).astype(np.int8), l=((pk >> u(4)) & u(15)).astype(np.int8), ci=((pk >> u(8)) & u(15)).astype(np.int8),
                t=((pk >> u(12)) & u(15)).astype(np.int8), cm=((pk >> u(16)) & u(15)).astype(np.int8), won=((pk >> u(40)) & u(1)).astype(np.int8), s=((pk >> u(48)) * u(2)).astype(np.int64), g=g.astype(np.int64))
# relational predicates (FOIL side, coordinator 2026-11-24): on a board A (N,16)
NB = [[j for j in (i - 4, i + 4, i - 1 if i % 4 else -1, i + 1 if i % 4 != 3 else -1) if 0 <= j < 16] for i in range(16)]
def relational(A):
    N = A.shape[0]; R = np.arange(N); out = {}
    eq = np.zeros(N, np.int16)
    for i in range(16):
        for j in NB[i]:
            if j > i: eq += ((A[:, i] == A[:, j]) & (A[:, i] > 0))
    out['eqn'] = eq
    # chain walk: from the largest tile, step to the unvisited neighbour holding exactly value - 1 (run), then report
    cur = A.argmax(1); val = A[R, cur].astype(np.int16); vis = np.zeros((N, 16), bool); vis[R, cur] = True; run = np.ones(N, np.int16); alive = np.ones(N, bool)
    for step in range(15):
        nxt = np.full(N, -1)
        for k in range(4):
            nb = np.array([NB[c][k] if k < len(NB[c]) else -1 for c in range(16)])[cur]
            ok = alive & (nb >= 0) & (nxt < 0); nbs = np.where(nb >= 0, nb, 0)
            ok &= (A[R, nbs] == val - 1) & ~vis[R, nbs] & (val > 1); nxt = np.where(ok, nbs, nxt)
        alive = nxt >= 0; cur = np.where(alive, nxt, cur); val = np.where(alive, val - 1, val); vis[R[alive], cur[alive]] = True; run += alive
    out['run'] = run; out['endv'] = val   # chain run length (exact descending path), the value at its end
    # neighbours of the chain end: empty count, max value below the end value, equal to end value
    ne = np.zeros(N, np.int16); nbest = np.zeros(N, np.int16); neq = np.zeros(N, np.int16)
    for k in range(4):
        nb = np.array([NB[c][k] if k < len(NB[c]) else -1 for c in range(16)])[cur]; nbs = np.where(nb >= 0, nb, 0); v = np.where((nb >= 0) & ~vis[R, nbs], A[R, nbs], -1)
        ne += v == 0; neq += v == val; nbest = np.maximum(nbest, np.where(v < val, v, 0))
    out['endemp'] = ne; out['endeq'] = neq; out['endgap'] = val - nbest
    # monotone walk with gaps: step to the unvisited neighbour holding the largest value below the current one (the snake as played)
    cur = A.argmax(1); val = A[R, cur].astype(np.int16); vis = np.zeros((N, 16), bool); vis[R, cur] = True; run = np.ones(N, np.int16); gaps = np.zeros(N, np.int16)
    for step in range(15):
        bv = np.full(N, -1, np.int16); bc = np.zeros(N, np.int64)
        for k in range(4):
            nb = np.array([NB[c][k] if k < len(NB[c]) else -1 for c in range(16)])[cur]; nbs = np.where(nb >= 0, nb, 0)
            v = np.where((nb >= 0) & ~vis[R, nbs], A[R, nbs], -1).astype(np.int16); v = np.where((v < val) & (v > 0), v, -1); better = v > bv; bv = np.where(better, v, bv); bc = np.where(better, nbs, bc)
        go = bv > 0; gaps += np.where(go, val - bv - 1, 0); cur = np.where(go, bc, cur); val = np.where(go, bv, val); vis[R[go], cur[go]] = True; run += go
    out['mono'] = run; out['monogap'] = gaps; out['monoend'] = val
    out['p1024'] = np.where((A == 10).any(1), (A == 10).argmax(1), 16).astype(np.int16)
    return out
PRS = [(r*4+c, r*4+c+1) for r in range(4) for c in range(3)] + [(r*4+c, r*4+c+4) for r in range(3) for c in range(4)]
def pairfeat(D, W):  # per move: the pair-value score rank (1 = best among legal) and the score gap to the best, in 16ths of a unit
    C = cells(D['tb']); N = len(C); sc = np.full((N, 4), -1e9)
    for d, nm in enumerate('LRUD'):
        A = move(C, nm)[0]; leg = (A != C).any(1); v = W[len(PRS) * 256 + (A == 0).sum(1)].copy()
        for k, (a, b) in enumerate(PRS): v += W[k * 256 + A[:, a].astype(np.int64) * 16 + A[:, b]]
        sc[:, d] = np.where(leg, v, -1e9)
    rk = (sc[:, :, None] < sc[:, None, :]).sum(2) + 1; best = sc.max(1, keepdims=True); gap = np.clip((best - sc) * 16, 0, 200).astype(np.int16)
    F = {}
    for d, nm in enumerate('LRUD'): F[f'prk{nm}'] = np.where(sc[:, d] > -1e8, rk[:, d], 5).astype(np.int16); F[f'pgap{nm}'] = np.where(sc[:, d] > -1e8, gap[:, d], 201).astype(np.int16)
    return F
