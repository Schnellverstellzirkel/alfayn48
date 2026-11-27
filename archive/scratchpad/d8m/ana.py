import numpy as np, pickle, sys, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
R = 4; D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/d8m/'; cl = sys.argv[1]
keep = pickle.load(open(D + cl + '_keep.pkl', 'rb'))
wo = np.loadtxt(D + cl + '_ours.out', usecols=0).reshape(-1, R).mean(1); wd = np.loadtxt(D + cl + '_d8.out', usecols=0).reshape(-1, R).mean(1)
n = len(keep); assert len(wo) == n
d = wd - wo
nsame = None
print(f"{cl}: {n} boards where d8 differs | survive to +2048: ours {100*wo.mean():.2f}% d8 {100*wd.mean():.2f}% | d8 minus ours {100*d.mean():+.2f} +- {100*d.std(ddof=1)/np.sqrt(n):.2f} (halves {100*d[::2].mean():+.2f} {100*d[1::2].mean():+.2f})")
def tup(x): return tuple((int(x) >> (4 * i)) & 15 for i in range(16))
def frame(b):
    best = None
    for P in SY:
        o = [b[i] for i in P]
        if o[0] != max(b): continue
        L = 1
        while L < 4 and 0 < o[L] < o[L - 1]: L += 1
        sc = (L, o[1])
        if best is None or sc > best[0]: best = (sc, list(P))
    return None if best is None else best[1]
def dname(P, dd):
    t = [0] * 16; t[P[5]] = 1; a = mv(tuple(t), dd); j = [k for k in range(16) if a[P[k]] == 1][0]
    return {4: 'toward the corner along row 1', 7: 'away along row 1', 1: 'toward row 1', 13: 'away from row 1'}.get(j, '?')
def merged(b, a):
    cb = collections.Counter(x for x in b if x); ca = collections.Counter(x for x in a if x)
    return max([v for v in ca if ca[v] > cb.get(v, 0) and cb.get(v - 1, 0) >= 2] or [0])
def npairs(a):
    g = [a[r*4:r*4+4] for r in range(4)]
    return sum(1 for r in range(4) for c in range(3) if g[r][c] and g[r][c] == g[r][c+1]) + sum(1 for r in range(3) for c in range(4) if g[r][c] and g[r][c] == g[r+1][c])
cats = collections.defaultdict(list)
for (m, do, dd8, a8), x in zip(keep, d):
    b = tup(m[4]); P = frame(b); ao = mv(b, do); ad = mv(b, dd8)
    if P is None: key = ('no corner',)
    else: key = (dname(P, do) + ' -> d8 ' + dname(P, dd8),)
    cats[key].append(x)
    mo, md = merged(b, ao), merged(b, ad)
    cats[('d8 merges ' + ('a larger tile' if md > mo else 'a smaller tile' if md < mo else 'the same size') ,)].append(x)
    eo = sum(1 for v in ao if v == 0); ed = sum(1 for v in ad if v == 0)
    cats[('d8 leaves ' + ('more' if ed > eo else 'fewer' if ed < eo else 'as many') + ' empty cells',)].append(x)
    po, pd = npairs(ao), npairs(ad)
    cats[('d8 leaves ' + ('more' if pd > po else 'fewer' if pd < po else 'as many') + ' pairs on the afterstate',)].append(x)
    s = int(m[3]); cats[('tile sum ' + ('20480-24575' if s < 24576 else '24576-28671' if s < 28672 else '28672-30719' if s < 30720 else '30720-31743'),)].append(x)
for k in sorted(cats, key=lambda k: -len(cats[k])):
    v = np.array(cats[k])
    if len(v) >= 20: print(f"   {k[0]:62s} {len(v):4d} boards | d8 minus ours {100*v.mean():+6.2f} +- {100*v.std(ddof=1)/np.sqrt(len(v)):.2f}")
