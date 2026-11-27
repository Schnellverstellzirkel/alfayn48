# lines.py LAYOUT FILLS: the table lines (16 numbers) that the recorded band sums touch, under each choice of the cell kept inside the line
import sys, struct, collections
import numpy as np
lay, fills = sys.argv[1], sys.argv[2]
names = "lines,squares,L,T,S".split(',')
shapes = {}; big = []; cur = None
for line in open(lay):
    f = line.split()
    if not f or f[0].startswith('#'): continue
    if f[0] == 'shape': cur = (f[1], None); shapes[cur] = []; continue
    if f[0] == 'bigshape':
        st = int(f[f.index('stage') + 1]); cur = (f[1], st); shapes[cur] = []; continue
    shapes[cur].append([int(x) for x in f])
def bandof(p):
    rows = [c >> 2 for c in p]; cols = [c & 3 for c in p]
    r0, r1, c0, c1 = min(rows), max(rows), min(cols), max(cols)
    if r1 - r0 <= 1:
        k = min(r0, 2); return k, [4 * (rows[j] - k) + cols[j] for j in range(len(p))]
    k = min(c0, 2); return 3 + k, [4 * (cols[j] - k) + rows[j] for j in range(len(p))]
a = np.fromfile(fills, dtype=np.uint64)
cells = (a & 0xFFFFFFFF).astype(np.uint64); kk = ((a >> 32) & 7).astype(np.int64); st = (a >> 35).astype(np.int64)
print(len(a), 'band sums; stages', sorted(set(st.tolist())))
nib = [((cells >> (4 * i)) & 15).astype(np.int64) for i in range(8)]
W = [23000, 230000, len(a)]
res = collections.OrderedDict()
for s in sorted(set(st.tolist())):
    lists = [(n, shapes[(n, None)]) for n in names] + [(n, pl) for (n, s2), pl in shapes.items() if s2 == s]
    for name, places in lists:
        m = len(places[0]); tot = 0
        # per placement: ids of the cells (in band) in canonical order, for the fills of its band
        keys = [[] for _ in range(m + 1)]   # choice j: line key when cell j is the one inside the line; choice m: the present layout (cell 0)
        order = []
        for p in places:
            k, pos = bandof(p); sel = np.nonzero((kk == k) & (st == s))[0]
            if len(sel) == 0: continue
            v = [nib[q][sel] for q in pos]; tot += len(sel)
            for j in range(m):
                key = np.zeros(len(sel), dtype=np.int64)
                for i in range(m):
                    if i != j: key = key * 16 + v[i]
                keys[j].append((sel, key))
        if tot == 0: continue
        out = []
        for j in range(m):
            selall = np.concatenate([x[0] for x in keys[j]]); keyall = np.concatenate([x[1] for x in keys[j]])
            o = np.argsort(selall, kind='stable'); selall = selall[o]; keyall = keyall[o]
            r = []
            for w in W:
                win = selall // w; d = len(np.unique(win * (1 << 40) + keyall)); r.append(d)
            out.append(r)
        res[(s, name)] = (tot, out)
        print('stage', s, name, 'reads', tot, '| distinct lines per window of', W, 'by the cell inside the line:', ' '.join('%d:%s' % (j, '/'.join(str(x) for x in out[j])) for j in range(m)))
