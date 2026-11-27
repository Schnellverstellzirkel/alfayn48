import numpy as np, collections, os
exec(open('../plug_origin.py').read().split('recs = []')[0])
def tup(x): return tuple((int(x) >> (4 * i)) & 15 for i in range(16))
def u(b): return sum(int(v) << (4 * i) for i, v in enumerate(b))
R = 4; rows = np.load('cp.npy'); K = [1, 2, 4, 8, 16, 32, 64, 128, 256]
w = np.loadtxt('cpA.out', usecols=0)
if os.path.exists('cpB.out'): w = np.r_[w, np.loadtxt('cpB.out', usecols=0)]
V = w.reshape(-1, R).mean(1); rows = rows[:len(V)]
first = {}
for h, off in [(h, o) for h, o in (('A', 0), ('B', 5400)) if os.path.exists('cp%s.src' % h)]:
    for l in open('cp%s.src' % h):
        g, m, b, a, c, li = l.split()
        if m == '0' and (int(g) + off) % R == 0: first[(int(g) + off) // R] = (int(b, 16), int(a, 16), int(c), int(li))
N = {0: 'search', 1: 'table one allowed', 2: 'table changed', 3: 'table kept', 4: 'rel table', 5: 'frame', 6: 'env', 7: 'other'}
st = collections.defaultdict(list)
for i, r in enumerate(rows):
    b = tup(r[6]); nl = sum(1 for d in range(4) if mv(b, d) != b); f = first.get(i)
    if f is None: continue
    assert f[0] == int(r[6]), 'first board differs'
    k = int(r[2]); emp = sum(1 for v in b if v == 0)
    st[(k, 'legal %d' % nl)].append(V[i])
    if nl >= 2: st[(k, N[f[2]] + (' t%d' % f[3] if f[2] in (1, 2, 3) else ''))].append(V[i])
for key in sorted(st):
    if key[0] <= 16: v = np.array(st[key]); print(f"k={key[0]:3d} {key[1]:22s} n={len(v):4d} V={100*v.mean():5.1f}")
