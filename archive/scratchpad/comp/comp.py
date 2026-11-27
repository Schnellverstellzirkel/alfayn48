# Lean agent 2026-11-23: composition of full boards at the start of a visit, ours against d8, in 20480-30719 and 30720-31743.
import numpy as np, glob, sys, collections, pickle
exec(open(S := '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
rng = np.random.default_rng(3); sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(B):
    b = B.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
def npairs(b): return int(pairs(np.array(b)[None])[0])
def legal(b): return [d for d in range(4) if mv(b, d) != b]
def dead(b): return all(mv(b, d) == b for d in range(4))
def u(b): return sum(int(v) << (4 * i) for i, v in enumerate(b))
def feats(b, won, died_in_visit):
    L = legal(b); f = {}
    f['legal'] = len(L); f['merges'] = npairs(b)
    best_kill = 1.0; best_pairs = 0; sum_emp = 0
    for d in L:
        a = mv(b, d); emp = [i for i in range(16) if a[i] == 0]; sum_emp = max(sum_emp, len(emp))
        kill = 0.0
        for i in emp:
            for tile, w in ((1, 0.9), (2, 0.1)):
                c = list(a); c[i] = tile; kill += w * dead(tuple(c)) / len(emp)
        best_kill = min(best_kill, kill)
        best_pairs = max(best_pairs, max([npairs(mv(tuple(list(a[:i]) + [1] + list(a[i+1:])), 0)) for i in emp] or [0]) if False else npairs(a))
    f['kill_best'] = best_kill; f['pairs_after_best'] = best_pairs; f['empties_after_max'] = sum_emp
    m = max(b); im = b.index(m); r0, c0 = divmod(im, 4)
    small = [i for i in range(16) if 0 < b[i] <= 5]
    f['n_small'] = len(small); f['distinct_small'] = len(set(b[i] for i in range(16) if 0 < b[i] <= 8))
    f['small_dist'] = float(np.mean([abs(i // 4 - r0) + abs(i % 4 - c0) for i in small])) if small else 0.0
    big = set(i for i in range(16) if b[i] >= 9)
    f['small_next_big'] = sum(1 for i in small if any(j in big for j in (i - 4, i + 4) + ((i - 1,) if i % 4 else ()) + ((i + 1,) if i % 4 < 3 else ())))
    f['small_small_adj'] = sum(1 for i in small for j in ((i + 1,) if i % 4 < 3 else ()) + ((i + 4,) if i < 12 else ()) if j in small)
    f['n_big'] = len(big); f['corner'] = int(im in (0, 3, 12, 15))
    f['died'] = died_in_visit; f['won'] = won
    return f
out = {}
for name, pat in (('ours', '/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'), ('d8', '/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')):
    V = collections.defaultdict(list)
    for f in sorted(glob.glob(pat)):
        d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for a0, e0 in zip(st, z):
            g = d[a0:e0]
            if len(g) < 6: continue
            c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
            Bw = g[0::2] if s[0] == s[1] else g; B = c[0::2] if s[0] == s[1] else c; sb = s[0::2] if s[0] == s[1] else s
            mx = B.max(1)
            if mx.max() < 14: continue
            won = int(mx.max() >= 15); e = (B == 0).sum(1); P = pairs(B)
            lg = np.ones(len(B), bool); lg[-1] = bool(won) or P[-1] > 0
            inF = (e == 0) & lg
            stv = np.flatnonzero(inF & ~np.r_[False, inF[:-1]])
            for t in stv:
                if mx[t] != 14: continue
                band = 'b30720' if 30720 <= sb[t] < 31744 else ('band' if 20480 <= sb[t] < 30720 else None)
                if band is None: continue
                t2 = t
                while t2 + 1 < len(B) and inF[t2 + 1]: t2 += 1
                died = int((not won) and t2 + 1 >= len(B) - 1)
                V[band].append((int(Bw[t]), won, died))
    for band, L in V.items():
        idx = rng.choice(len(L), size=min(4000, len(L)), replace=False)
        rows = []
        for i in idx:
            bw, won, died = L[i]; b = tuple((bw >> (4 * k)) & 15 for k in range(16))
            rows.append((bw, feats(b, won, died)))
        out[(name, band)] = rows; print(name, band, len(L), 'visits,', len(rows), 'sampled,', sum(x[2] for x in L), 'died in visit', flush=True)
pickle.dump(out, open(S.replace('plug_origin.py', 'comp/comp.pkl'), 'wb'))
for key, rows in out.items():
    open(S.replace('plug_origin.py', 'comp/%s_%s.hex' % key), 'w').write(''.join('%016x %016x\n' % (r[0], r[0]) for r in rows))
names = list(out[next(iter(out))][0][1].keys())
for band in ('band', 'b30720'):
    print('\n', band, f"{'feature':18s} {'ours':>8s} {'d8':>8s}")
    for k in names:
        a = np.mean([r[1][k] for r in out[('ours', band)]]); b = np.mean([r[1][k] for r in out[('d8', band)]])
        print(f"   {k:18s} {a:8.3f} {b:8.3f}")
