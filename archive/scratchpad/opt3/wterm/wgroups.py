# data agent 2026-11-26 18:45: real P(32768) of the squeeze tables' terminals (class 3, played) in the 12,000 base games, by arrival
# family. Terminal = the table's afterstate that the solve values 1: the stage tile 2^E made (target) or the doubled rule (dup).
# Family on the terminal afterstate: home or away (st11k: the table's own patterns, bcde for a target, acde for a dup; st12i and st13c
# the same rule one and two stages up: target cde / de, dup bde / ce, any of the 8 turns), the layout code (canonical turn of the board
# masked to tiles of 2^(E-1) and more), and the free cells (empty cells of the afterstate). W = the game's own win (rec field w).
# Shrinkage: beta-binomial, between-group variance by moments; the spread is visit-weighted (each game visits one terminal).
import numpy as np, collections, sys
W = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/wterm'
TABS = [('st11k', 11, 7, (0xbcde, 0xacde)), ('st12i', 12, 8, (0xcde, 0xbde)), ('st13c', 13, 9, (0xde, 0xce))]
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def turn(c, t):
    o = [0] * 16
    for i in range(16):
        r, q = divmod(i, 4)
        if t & 4: r, q = q, r
        if t & 1: q = 3 - q
        if t & 2: r = 3 - r
        o[4 * r + q] = c[i]
    return o
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
def pat(p):  # pattern hex: cell i must hold nibble i (nonzero nibbles only)
    return [(i, (p >> (4 * i)) & 15) for i in range(16) if (p >> (4 * i)) & 15]
def match(c, p): return any(all(turn(c, t)[i] == v for i, v in p) for t in range(8))
def canon(c): return min(pack(turn(c, t)) for t in range(8))
def eb(n, k):  # beta-binomial moments: pooled p, between-group variance tau2 (visit-weighted), prior strength m
    p = k.sum() / n.sum(); r = k / n; w = n / n.sum(); vb = (w * (r - p) ** 2).sum(); vs = (w * p * (1 - p) / n).sum(); tau2 = max(vb - vs, 0.0)
    m = p * (1 - p) / tau2 - 1 if tau2 > 0 else np.inf; return p, vb, vs, tau2, m
out = {}
for nm, E, D, (ph, pd) in TABS:
    t = np.load(f'{W}/{nm}_c3.npy'); t = t[t['pl'] == 1]; n = len(t)
    C = [cells(y) for y in t['y']]; tgt = np.array([max(c) >= E and E in c for c in C]); hm = np.array([match(c, pat(ph)) if g else match(c, pat(pd)) for c, g in zip(C, tgt)])
    fr = np.array([sum(x == 0 for x in c) for c in C]); lay = np.array([canon([x if x >= E - 1 else 0 for x in c]) for c in C]); w = t['w'].astype(float)
    print(f'== {nm}: {n} terminals, W {w.mean():.4f}; target {tgt.mean():.3f} (W {w[tgt].mean():.3f}), dup {1 - tgt.mean():.3f} (W {w[~tgt].mean():.3f}); home {hm.mean():.3f} (W {w[hm].mean():.3f} +- {np.sqrt(w[hm].var() / hm.sum()):.3f}), away (W {w[~hm].mean():.3f} +- {np.sqrt(w[~hm].var() / max((~hm).sum(), 1)):.3f})')
    print('   free cells:', ' '.join(f'{f}:{int((fr == f).sum())}/{w[fr == f].mean():.3f}' for f in range(16) if (fr == f).sum()))
    fb = np.minimum(np.maximum(fr, 1), 8)   # free-cell buckets 0-1, 2, ..., 7, 8+
    cnt = collections.Counter(lay.tolist()); top = {k for k, v in cnt.items() if v >= 100}; lc = np.array([l if l in top else (-1 if h else -2) for l, h in zip(lay.tolist(), hm)])
    print(f'   layout codes: {len(cnt)} distinct, {len(top)} with 100+ terminals ({sum(cnt[k] for k in top) / n:.3f} of them)')
    for gname, key in [('home/away', hm.astype(int)), ('target/dup x home/away', 2 * tgt + hm), ('home/away x free cells', 10 * hm + fb), ('layout code', lc), ('layout code x free cells', [(a, b) for a, b in zip(lc.tolist(), fb.tolist())])]:
        key = np.array([hash(x) if isinstance(x, tuple) else x for x in (key.tolist() if hasattr(key, 'tolist') else key)])
        u, inv = np.unique(key, return_inverse=True); ng = np.bincount(inv).astype(float); kg = np.bincount(inv, weights=w)
        p, vb, vs, tau2, m = eb(ng, kg); r = kg / ng; sh = (kg + m * p) / (ng + m) if np.isfinite(m) else np.full(len(ng), p)
        wsd = np.sqrt((ng * (sh - p) ** 2).sum() / ng.sum())
        print(f'   {gname}: {len(u)} groups; raw visit-weighted sd of W {np.sqrt(vb):.4f} (sampling part {np.sqrt(vs):.4f}); between-group sd {np.sqrt(tau2):.4f} = {np.sqrt(tau2) / p:.3f} of W; shrunk-value sd {wsd:.4f} ({wsd / p:.3f} relative); prior strength {m:.0f} games')
        out[(nm, gname)] = (u, ng, kg, sh, p)
        if gname in ('home/away x free cells', 'target/dup x home/away'):
            o = np.argsort(-ng)
            print('     ' + ' | '.join(f'{int(u[j])}: n {int(ng[j])} W {r[j]:.3f} +- {np.sqrt(r[j] * (1 - r[j]) / ng[j]):.3f} -> {sh[j]:.3f} (rel {sh[j] / p:.3f})' for j in o[:12]))
np.save(f'{W}/groups.npy', np.array([(k[0], k[1], len(v[0])) for k, v in out.items()], dtype=object), allow_pickle=True)
