# networks agent 2026-11-26: (afterstate, game won) from live-conf traces, tile sum 30720 to 31743; plus uni6x_vals afterstates with exact values
import sys, numpy as np
C = sys.argv[1]; T = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_%d'; LO, HI = 30720, 31744; CAP = 3_000_000
def tsum(x):
    s = np.zeros(len(x), np.int64)
    for i in range(16):
        e = ((x >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64); s += np.where(e > 0, np.left_shift(1, e), 0)
    return s
rng = np.random.default_rng(1)
for seed in (1, 2, 3):
    w = np.fromfile(T % seed + '.tr', dtype=np.uint64); won = np.array([int(l.split()[0]) for l in open(T % seed + '.out')], np.uint8)
    z = np.flatnonzero(w == 0); assert len(z) == len(won), (len(z), len(won))
    st = np.concatenate([[0], z[:-1] + 1]); X, G, Sm = [], [], []
    for gi in range(len(z)):
        a = w[st[gi]:z[gi]][1::2]; sm = tsum(a); kk = (sm >= LO) & (sm < HI)   # b0 x0 b1 x1 ... bT xT b_last: the x are the odd places
        X.append(a[kk]); Sm.append(sm[kk]); G.append(np.full(kk.sum(), gi, np.int64))
    xs, gs, s = np.concatenate(X), np.concatenate(G), np.concatenate(Sm); del w; k = np.ones(len(xs), bool)
    if len(xs) > CAP: sel = np.sort(rng.choice(len(xs), CAP, replace=False)); xs, gs, s = xs[sel], gs[sel], s[sel]
    xs.tofile(f'{C}/x{seed}.bin'); won[gs].tofile(f'{C}/y{seed}.bin'); s.astype(np.int32).tofile(f'{C}/s{seed}.bin'); gs.astype(np.int32).tofile(f'{C}/g{seed}.bin')
    print(f'seed {seed}: {len(won)} games, win {won.mean():.4f}, {k.sum()} afterstates in the window, kept {len(xs)}, win share of kept {won[gs].mean():.4f}', flush=True)
# uni6x_vals: the move values are not in L R U D order (a 3-move board always reads value value value -1), so the check is per
# board: the exact board value = the largest listed value, against the largest mapped value over the legal afterstates
def row_left(r):
    t = [v for v in r if v]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; o = [0] * 16
    for k in range(4):
        ids = [4 * k + j for j in range(4)] if d < 2 else [4 * j + k for j in range(4)]
        if d in (1, 3): ids = ids[::-1]
        for i, v in zip(ids, row_left([c[i] for i in ids])): o[i] = v
    return sum(v << (4 * i) for i, v in enumerate(o))
xv, bi, ev, sb = [], [], [], []
for l in open(sys.argv[2]):
    p = l.split(); b = int(p[0], 16); n = len(ev); ev.append(max(float(x) for x in p[1:5])); sb.append(int(tsum(np.array([b], np.uint64))[0]))
    for d in range(4):
        a = mv(b, d)
        if a != b: xv.append(a); bi.append(n)
np.array(xv, np.uint64).tofile(f'{C}/xv.bin'); np.array(bi, np.int32).tofile(f'{C}/bv.bin'); np.array(ev, np.float64).tofile(f'{C}/ev.bin'); np.array(sb, np.int32).tofile(f'{C}/sv.bin')
print(f'uni6x_vals: {len(ev)} boards, {len(xv)} legal afterstates, tile sums {min(sb)} to {max(sb)}, mean exact value {np.mean(ev):.4f}')
