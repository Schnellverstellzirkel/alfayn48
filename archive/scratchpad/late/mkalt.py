# boards k in {1,2,4,8,16} before death with 2+ legal moves: pairs (played afterstate, one other legal afterstate), R copies each
import numpy as np, sys, pickle
exec(open('../plug_origin.py').read().split('recs = []')[0])
def tup(x): return tuple((int(x) >> (4 * i)) & 15 for i in range(16))
def u(b): return sum(int(v) << (4 * i) for i, v in enumerate(b))
h, off = sys.argv[1], int(sys.argv[2]); R = 4
rows = np.load('cp.npy'); first = {}
for l in open('cp%s.src' % h):
    g, m, b, a, c, li = l.split()
    if m == '0' and int(g) % R == 0: first[(int(g) + off) // R] = (int(b, 16), int(a, 16), int(c), int(li))
pairs = []
for i, f in sorted(first.items()):
    r = rows[i]; k = int(r[2])
    if k > 16: continue
    b = tup(r[6]); legal = {u(mv(b, d)): d for d in range(4) if mv(b, d) != b}
    if len(legal) < 2: continue
    for a, d in legal.items():
        if a != f[1]: pairs.append((i, k, f[2], f[3], legal[f[1]], d, f[1], a))
pickle.dump(pairs, open('alt%s.pkl' % h, 'wb'))
np.array([p[6] for p in pairs for _ in range(R)], dtype='<u8').tofile('alt%s_played.bin' % h)
np.array([p[7] for p in pairs for _ in range(R)], dtype='<u8').tofile('alt%s_other.bin' % h)
print(len(pairs), 'pairs')
