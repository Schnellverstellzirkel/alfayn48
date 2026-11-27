# move function from bsteps.py
def slide(v):
    t = [e for e in v if e]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
LN = [[r * 4 + k for k in range(4)] for r in range(4)]
IDX = [LN, [l[::-1] for l in LN], [[k * 4 + r for k in range(4)] for r in range(4)], [[k * 4 + r for k in range(4)][::-1] for r in range(4)]]
def mv(c, dd):
    y = [0] * 16
    for idx in IDX[dd]:
        o = slide([c[i] for i in idx])
        for k, i in enumerate(idx): y[i] = o[k]
    return y
