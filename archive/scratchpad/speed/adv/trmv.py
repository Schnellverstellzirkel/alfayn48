def mv(b, d):   # d: 0 left, 1 right, 2 up, 3 down (the bit order of the masks); returns the afterstate
    rows = [[(b >> (4 * (4 * r + c))) & 15 for c in range(4)] for r in range(4)]
    def slide(l):
        t = [x for x in l if x]; o = []; i = 0
        while i < len(t):
            if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
            else: o.append(t[i]); i += 1
        return o + [0] * (4 - len(o))
    if d in (0, 1): g = [slide(r) if d == 0 else slide(r[::-1])[::-1] for r in rows]
    else:
        cols = [[rows[r][c] for r in range(4)] for c in range(4)]
        cols = [slide(c) if d == 2 else slide(c[::-1])[::-1] for c in cols]; g = [[cols[c][r] for c in range(4)] for r in range(4)]
    return sum(g[r][c] << (4 * (4 * r + c)) for r in range(4) for c in range(4))
