# orient.py: helpers. orient(b, *others): the symmetry that puts the top tile's corner at cell 0 and its wall line on row 0,
# applied to b and to the other boards.
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
MAPS = []
for tr in (0, 1):
    for fr in (0, 1):
        for fc in (0, 1):
            def f(i, tr=tr, fr=fr, fc=fc):
                r, c = divmod(i, 4)
                if tr: r, c = c, r
                if fr: r = 3 - r
                if fc: c = 3 - c
                return 4 * r + c
            MAPS.append([f(i) for i in range(16)])
def apply(mp, b):
    c = cells(b); o = [0] * 16
    for i in range(16): o[mp[i]] = c[i]
    return pack(o)
def orient(b, *others):
    c = cells(b); m = max(c); p = c.index(m); r, q = divmod(p, 4)
    row = [4 * r + k for k in range(4)]; col = [4 * k + q for k in range(4)]
    os = lambda cs: sum((1 << c[i]) if c[i] else 0 for i in cs if i != p)
    wall = row if os(row) >= os(col) else col
    for mp in MAPS:
        if mp[p] == 0 and sorted(mp[i] for i in wall) == [0, 1, 2, 3]:
            return [apply(mp, x) for x in (b,) + others]
    raise ValueError(hex(b))
