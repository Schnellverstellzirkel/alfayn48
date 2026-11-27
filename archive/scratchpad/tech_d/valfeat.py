# techniques agent D: formation features at the stage entry boards, against the rung-3 search value
import sys, numpy as np, collections
sys.path.insert(0, sys.path[0]); from forms import *
L = dict(np.load('lab.npz')); win = L['win']; l4 = label4(L); l6 = label6(L, l4)
rows = []
for ln in open('sc_out.txt'):
    a, b = ln.split('|'); w = a.split(); sc = [float(x) for x in b.split() if x != 'nan']
    rows.append((int(w[0]), int(w[1]), int(w[2], 16), int(w[3]), max(sc) if sc else 0.0))
g = np.array([r[0] for r in rows]); st = np.array([r[1] for r in rows]); bd = [r[2] for r in rows]; li = np.array([r[3] for r in rows]); v = np.array([r[4] for r in rows])
W = win[g]
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def perm(o):
    P = []
    for i in range(16):
        r, k = divmod(i, 4)
        if o & 4: r, k = k, r
        if o & 2: r = 3 - r
        if o & 1: k = 3 - k
        P.append(r * 4 + k)
    return P
PS = [perm(o) for o in range(8)]
def canon(c):
    # frame: largest in cell 0 and the second largest rank's cell smallest (row along the top)
    best = None
    for P in PS:
        cc = [c[P[i]] for i in range(16)]
        if cc[0] != max(c): continue
        key = tuple(-x for x in cc)
        if best is None or key < best[0]: best = (key, cc)
    return best[1] if best else None
def feats(b):
    c = cells(b); m = max(c); f = {}
    cc = canon(c)
    f['corner'] = cc is not None
    if cc is None: cc = c
    f['line4'] = cc[0:4] == [m, m-1, m-2, m-3] or [cc[0], cc[4], cc[8], cc[12]] == [m, m-1, m-2, m-3]
    # distinct-rank chain along the snake from cell 0 (top row left to right, then back right to left)
    sn = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]; pa = [0, 1, 2, 3, 4, 5, 6, 7]
    n = 1
    while n < 16 and cc[sn[n]] and cc[sn[n]] < cc[sn[n-1]]: n += 1
    f['snake_len'] = n
    f['empty'] = c.count(0)
    f['tiles_out'] = sum(1 for i in range(8, 16) if cc[i] >= 6)   # tiles of 64 and up outside the two top rows
    f['big_out'] = max(cc[8:16])                                    # largest exponent outside the two top rows
    f['row2_full'] = all(cc[4:8])
    f['row2_mono'] = (all(cc[4:8]) and (cc[4] >= cc[5] >= cc[6] >= cc[7] or cc[4] <= cc[5] <= cc[6] <= cc[7]))
    f['row2_dir_tail'] = cc[7] > cc[4]
    return f
F = [feats(b) for b in bd]
def strat(mask, s, nbin=8):
    # win difference (feature minus rest) inside bins of search value at stage s, weighted by the feature group
    idx = np.flatnonzero(st == s); vv = v[idx]; q = np.quantile(vv, np.linspace(0, 1, nbin + 1)); bins = np.clip(np.searchsorted(q, vv, 'right') - 1, 0, nbin - 1)
    tot = var = wsum = 0.0
    for k in range(nbin):
        j = idx[bins == k]; a = j[mask[j]]; b = j[~mask[j]]
        if len(a) == 0 or len(b) < 3: continue
        pa, pb = W[a].mean(), W[b].mean(); wgt = len(a)
        tot += wgt * (pa - pb); var += wgt**2 * (max(pa*(1-pa), 0.02)/len(a) + max(pb*(1-pb), 0.02)/len(b)); wsum += wgt
    return (tot / wsum, np.sqrt(var) / wsum) if wsum else (np.nan, np.nan)
def auc(x, y):
    o = np.argsort(x); r = np.empty(len(x)); r[o] = np.arange(len(x)); n1 = y.sum(); n0 = len(y) - n1
    return (r[y].sum() - n1 * (n1 - 1) / 2) / (n1 * n0)
for s in sorted(set(st)):
    idx = np.flatnonzero(st == s); print(f"\nstage {s}: {len(idx)} boards, win {100*W[idx].mean():.1f}%, AUC of the search value {auc(v[idx], W[idx]):.3f}")
    tests = {
        'top4 not row': l4[li] != 0, 'R+head': l6[li] == 0, 'R+tail': l6[li] == 2, 'R+mid': l6[li] == 1,
        'two full rows': L['m8'][li] == 0xFF, 'max off corner': ~np.array([f['corner'] for f in F]),
        'no line of 4 ranks': ~np.array([f['line4'] for f in F]),
        'snake >= 8': np.array([f['snake_len'] >= 8 for f in F]), 'snake <= 5': np.array([f['snake_len'] <= 5 for f in F]),
        'row 2 full, one-way': np.array([f['row2_mono'] for f in F]), 'row 2 full': np.array([f['row2_full'] for f in F]),
        '2+ tiles >=64 below rows 1-2': np.array([f['tiles_out'] >= 2 for f in F]),
        'a 256+ below rows 1-2': np.array([f['big_out'] >= 8 for f in F]),
        '0-1 empty': np.array([f['empty'] <= 1 for f in F]), '5+ empty': np.array([f['empty'] >= 5 for f in F])}
    for name, m in tests.items():
        a = idx[m[idx]]
        if len(a) < 10 or len(a) > len(idx) - 10: continue
        d, e = strat(m, s)
        print(f"   {name:>28}: {len(a):4d} ({100*len(a)/len(idx):5.1f}%) win {100*W[a].mean():5.1f} against {100*W[idx[~m[idx]]].mean():5.1f} | at equal value {100*d:+5.1f} +- {100*e:4.1f}")
