# Lean agent 2026-11-23: what separates band boards whose game reaches the fill 32 to 256 moves later from boards whose game does not,
# matched on tile sum, f94's 1-ply value and empty cells. Fill = a full board to move with at most one merge, 16384 on, tile sum 20480 to 31743.
import numpy as np, glob, collections
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/'
dt = np.dtype([('b', '<u8'), ('g', '<u4'), ('t', '<u4'), ('left', '<u4'), ('sum', '<u4'), ('v1', '<f4'), ('vc', '<f4'),
               ('file', 'u1'), ('won', 'u1'), ('emp', 'u1'), ('pemp', 'u1'), ('fl', 'u1'), ('pad', 'u1', 3)])
R = np.fromfile(S + 'resid_rows.bin', dt); R = R[(R['fl'] & 1).astype(bool) & np.isfinite(R['v1']) & (R['sum'] >= 20480) & (R['sum'] < 30720) & (R['emp'] > 0)]
want = collections.defaultdict(list)
for i, (g, t) in enumerate(zip(R['g'], R['t'])): want[int(g)].append((int(t), i))
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def pairs(c):
    b = c.reshape(-1, 4, 4); return ((b[:, :, 1:] == b[:, :, :-1]) & (b[:, :, 1:] > 0)).sum((1, 2)) + ((b[:, 1:, :] == b[:, :-1, :]) & (b[:, 1:, :] > 0)).sum((1, 2))
F = collections.defaultdict(list); n_ok = 0
for fi, f in enumerate(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; games = 0
    for a0, e0 in zip(st, z):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); s = np.where(c > 0, 1 << c, 0).sum(1)
        if s[0] != s[1]: continue
        gid = fi * 1000000 + games; games += 1
        if gid not in want: continue
        B = c[0::2]; A = c[1::2]; sb = s[0::2]; e = (B == 0).sum(1); P = pairs(B); mx = B.max(1)
        PA = pairs(A); eA = (A == 0).sum(1)
        fill = np.flatnonzero((e == 0) & (P <= 1) & (mx == 14) & (sb >= 20480) & (sb < 31744))
        for t, i in want[gid]:
            if t >= len(B) or int(g[2 * t]) != int(R['b'][i]): continue
            n_ok += 1
            if ((fill > t) & (fill <= t + 32)).any(): continue
            y = int(((fill > t + 32) & (fill <= t + 256)).any())
            dead = (B.max() < 15) and (20480 <= sb[-1] < 31744); td = len(B) - 1
            F['yd'].append(int(dead and t + 32 < td <= t + 256)); F['ya'].append(int(dead and td > t + 32))
            b = B[t]; small = b[(b > 0) & (b <= 8)]
            lo = max(0, t - 16); lo32 = max(0, t - 32)
            feat = dict(
                merges=int(P[t]),
                merges_after=int(PA[t]) if t < len(A) else np.nan,
                n_small=int(((b > 0) & (b <= 5)).sum()),             # tiles of 32 or less
                distinct_small=len(set(small.tolist())),              # distinct values among tiles of 256 or less
                small_sum=int(np.where((b > 0) & (b <= 8), 1 << b, 0).sum()),
                emp_mean16=float(e[lo:t + 1].mean()),
                emp_drop32=int(e[lo32] - e[t]),
                min_emp16=int(e[lo:t + 1].min()),
                big_adj=int(sum(1 for k in range(16) for k2 in ((k + 1) if k % 4 < 3 else None, k + 4 if k < 12 else None) if k2 is not None and b[k] >= 9 and b[k2] >= 9 and abs(b[k] - b[k2]) == 1)),
            )
            F['y'].append(y); F['i'].append(i)
            for k, v in feat.items(): F[k].append(v)
print('rows matched to traces', n_ok, 'kept', len(F['y']))
y = np.array(F['y'], float); I = np.array(F['i']); s = R['sum'][I].astype(int); v = R['v1'][I].astype(float); emp = R['emp'][I].astype(int)
sb = (s - 20480) // 1024
vq = np.zeros(len(y), int)
for k in np.unique(sb):
    m = sb == k; vq[m] = np.searchsorted(np.quantile(v[m], np.linspace(0, 1, 11)[1:-1]), v[m])
strat = sb * 1000 + vq * 20 + np.minimum(emp, 19)
print(f"base rate of a fill 32 to 256 moves later: {100*y.mean():.1f}% of {len(y)} boards")
# raw association with f94: Y by decile of v within tile-sum bins
print('Y by f94 decile:', ' '.join(f"{100*y[vq==q].mean():.1f}" for q in range(10)))
def demean(x):
    o = np.zeros(len(x)); 
    for k in np.unique(strat): m = strat == k; o[m] = x[m] - x[m].mean()
    return o
names = [k for k in F if k not in ('y', 'i', 'yd', 'ya')]
X = np.column_stack([np.array(F[k], float) for k in names]); ok = np.isfinite(X).all(1)
games = R['g'][I]; half = ((games.astype(np.uint64) * np.uint64(0x9E3779B1)) >> np.uint64(7)) & np.uint64(1)
for yname in ('y', 'yd', 'ya'):
    y = np.array(F[yname], float); print('\noutcome', {'y': 'a fill 32 to 256 moves later', 'yd': 'death in the band 32 to 256 moves later', 'ya': 'death in the band at any later time'}[yname], f'base {100*y.mean():.2f}%')
    print('Y by f94 decile:', ' '.join(f"{100*y[vq==q].mean():.2f}" for q in range(10)))
    print(f"{'feature':16s} {'mean':>7s} {'sd':>6s} | matched effect on Y per sd (alone) | halves | joint")
    yd = demean(y)
    Xd = np.column_stack([demean(np.nan_to_num(X[:, j])) for j in range(X.shape[1])])
    sd = Xd.std(0)
    bj = np.linalg.lstsq(Xd[ok] / sd, yd[ok], rcond=None)[0]
    for j, k in enumerate(names):
        x = Xd[:, j] / sd[j]; b = (x[ok] @ yd[ok]) / (x[ok] @ x[ok])
        hb = [ (x[ok & (half == h)] @ yd[ok & (half == h)]) / (x[ok & (half == h)] @ x[ok & (half == h)]) for h in (0, 1)]
        print(f"{k:16s} {np.nanmean(X[:, j]):7.2f} {np.nanstd(X[:, j]):6.2f} | {100*b:+6.2f} points | {100*hb[0]:+6.2f} {100*hb[1]:+6.2f} | {100*bj[j]:+6.2f}")
