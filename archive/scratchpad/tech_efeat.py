# techniques agent: features of the entry boards at 32640 against their rollout value
import sys, numpy as np, collections
ent = [l.split() for l in open(sys.argv[1])]; R = int(sys.argv[3])
W = np.loadtxt(sys.argv[2], ndmin=2)[:, 0]; n = len(W) // R; V = W[:n*R].reshape(n, R).mean(1); ent = ent[:n]
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def feats(b):
    c = cells(b); f = {}
    pos = {v: [i for i in range(16) if c[i] == v] for v in range(1, 16)}
    big = [i for i in range(16) if c[i] >= 7]
    f['corner16k'] = c.index(14) in (0, 3, 12, 15)
    # tail = the smallest tile of the top chain 16384, 8192, ... (each rank once); the builder = the largest tile under it
    v = 14
    while v > 1 and len(pos[v]) == 1: v -= 1
    tv = v + 1; t = pos[tv][0]
    small = [i for i in range(16) if 0 < c[i] < tv]
    bmax = max((c[i] for i in small), default=0)
    f['tail tile'] = 1 << tv
    f['largest small tile'] = 1 << bmax if bmax else 0
    f['largest small next to tail'] = any(c[j] == bmax for j in nb(t)) if bmax else False
    # the falling line from the tail: next to the tail the largest small tile, then a neighbour one rank lower, ...
    L = 0
    nx = [j for j in nb(t) if 0 < c[j] < tv]
    if nx:
        cur = max(nx, key=lambda j: c[j]); L = 1
        while True:
            nn = [j for j in nb(cur) if 0 < c[j] < c[cur] and c[j] == c[cur] - 1]
            if not nn: break
            cur = nn[0]; L += 1
    f['falling line from the tail (cells)'] = min(L, 5)
    f['small tiles in the working area'] = min(len(small), 9)
    # the steering key: the falling line that starts at the largest small tile touching the tail (0 if it does not touch)
    Lp = 0
    st0 = [j for j in nb(t) if bmax and c[j] == bmax]
    if st0:
        cur = st0[0]; Lp = 1
        while Lp < 3:
            nn = [j for j in nb(cur) if c[j] == c[cur] - 1 and c[j] > 0]
            if not nn: break
            cur = nn[0]; Lp += 1
    f['steer key (0-3)'] = Lp
    f['steer key x empty'] = (min(Lp, 2), min(c.count(0), 2))
    # working area = cells not holding tiles >= 128; connected?
    wa = [i for i in range(16) if c[i] < 7]; seen = {wa[0]} if wa else set(); st = list(seen)
    while st:
        i = st.pop()
        for j in nb(i):
            if j in wa and j not in seen: seen.add(j); st.append(j)
    f['working area connected'] = len(seen) == len(wa)
    # two full lines of big tiles (box form)
    rows = [[r*4+k for k in range(4)] for r in range(4)]; cols = [[k*4+r for k in range(4)] for r in range(4)]
    full = [l for l in rows + cols if all(c[i] >= 7 for i in l)]
    f['big tiles in two full lines'] = len(big) == 8 and len(full) == 2
    f['working cells next to the 128'] = sum(1 for j in nb(t) if c[j] < 7) if t is not None else -1
    f['small duplicates'] = min(sum(max(0, len(pos[v]) - 1) for v in range(1, 7)), 4)
    f['empty'] = min(c.count(0), 3)
    return f
F = [feats(int(e[2], 16)) for e in ent]
print(n, "entry boards, mean rollout value %.3f" % V.mean())
for k in F[0]:
    g = collections.defaultdict(list)
    for f, v in zip(F, V): g[f[k]].append(v)
    print(f"{k}: " + ' | '.join(f"{a}: {np.mean(b):.3f} +- {np.std(b)/np.sqrt(len(b)):.3f} (n {len(b)})" for a, b in sorted(g.items(), key=lambda x: str(x[0]))))
