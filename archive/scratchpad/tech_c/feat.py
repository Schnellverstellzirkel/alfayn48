# feat.py: board helpers and the features of a move pair (techniques agent C)
def slide(row):
    t = [v for v in row if v]; out = []; i = 0; mg = []
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: out.append(t[i] + 1); mg.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out)), mg
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def enc(c): return sum(v << (4*i) for i, v in enumerate(c))
DN = 'LRUD'
def move_full(b, d):
    c = cells(b); n = [0] * 16; merges = []
    for r in range(4):
        idx = [r*4+k for k in range(4)] if d < 2 else [k*4+r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        s, mg = slide([c[i] for i in idx]); merges += mg
        for i, v in zip(idx, s): n[i] = v
    return enc(n), merges
def move(b, d): return move_full(b, d)[0]
def tsum(b): return sum(1 << v for v in cells(b) if v)
def empty(b): return sum(1 for v in cells(b) if v == 0)
CORN = (0, 3, 12, 15)
def snakes():
    out = []
    for o in range(8):
        path = []
        for r in range(4):
            row = [(r, k) for k in range(4)]
            if r % 2: row.reverse()
            path += row
        def tf(rc):
            r, k = rc
            if o & 1: k = 3 - k
            if o & 2: r = 3 - r
            if o & 4: r, k = k, r
            return r * 4 + k
        out.append([tf(x) for x in path])
    return out
SN = snakes()
def prefix(b):
    # longest strictly falling chain along a snake from a corner, and the snake that gives it
    c = cells(b); best = (0, None)
    for p in SN:
        n = 1 if c[p[0]] else 0
        while n and n < 16 and c[p[n]] and c[p[n]] < c[p[n-1]]: n += 1
        if n > best[0]: best = (n, p)
    return best
def maxcell(b):
    c = cells(b); m = max(c); return m, [i for i in range(16) if c[i] == m]
def corner_of(b):
    m, pos = maxcell(b); cs = [i for i in pos if i in CORN]; return cs[0] if cs else None
def wall_dirs(corner):
    # the two directions that push toward the corner of the largest tile, then the two away
    r, k = divmod(corner, 4)
    tow = ['L' if k == 0 else 'R', 'U' if r == 0 else 'D']
    return tow, [x for x in 'LRUD' if x not in tow]
def changed_cells(b, x):
    cb, cx = cells(b), cells(x); return [i for i in range(16) if cb[i] != cx[i]]
def top_cells(b, k):
    c = cells(b); order = sorted(range(16), key=lambda i: -c[i]); return set(order[:k])
def describe(b, da, db):
    # features of the played move da against the strong move db on board b
    xa, ma = move_full(b, da); xb, mb = move_full(b, db)
    cn = corner_of(b); f = {}
    s = tsum(b); m, _ = maxcell(b)
    f['sum'] = s; f['under_carry'] = (2 << m) - s; f['empty'] = empty(b); f['maxexp'] = m
    f['corner'] = cn is not None
    pl, sn = prefix(b); f['prefix'] = pl
    f['prefix_a'] = prefix(xa)[0]; f['prefix_b'] = prefix(xb)[0]
    if cn is not None:
        tow, away = wall_dirs(cn)
        f['kind_a'] = 'tow' if DN[da] in tow else 'away'; f['kind_b'] = 'tow' if DN[db] in tow else 'away'
    else: f['kind_a'] = f['kind_b'] = 'nocorner'
    # the axis: same axis (L/R or U/D) or across
    f['axis'] = 'same' if (da < 2) == (db < 2) else 'cross'
    f['merge_a'] = max(ma, default=0); f['merge_b'] = max(mb, default=0)
    f['nmerge_a'] = len(ma); f['nmerge_b'] = len(mb)
    f['empty_a'] = empty(xa); f['empty_b'] = empty(xb)
    t6 = top_cells(b, 6)
    f['moves_top6_a'] = len(t6 & set(changed_cells(b, xa))); f['moves_top6_b'] = len(t6 & set(changed_cells(b, xb)))
    f['maxmoved_a'] = cells(xa)[cn] != m if cn is not None else None
    f['maxmoved_b'] = cells(xb)[cn] != m if cn is not None else None
    return f
def fmt(v): return '.' if v == 0 else (str(1 << v) if v < 10 else ['1k', '2k', '4k', '8k', '16k', '32k'][v-10])
def show(b):
    c = cells(b); return [' '.join(f"{fmt(v):>4}" for v in c[r*4:r*4+4]) for r in range(4)]
