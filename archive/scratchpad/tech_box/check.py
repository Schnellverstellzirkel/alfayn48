import sys, functools
sys.setrecursionlimit(100000)
def slide(v):
    t = [e for e in v if e]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: o.append(t[i]+1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0]*(4-len(o))
def mv(x, d):
    a, b = list(x[:4]), list(x[4:])
    if d == 0: a, b = slide(a), slide(b)
    elif d == 1: a, b = slide(a[::-1])[::-1], slide(b[::-1])[::-1]
    else:
        for c in range(4):
            if a[c] == 0: a[c], b[c] = b[c], 0
            elif a[c] == b[c]: a[c], b[c] = a[c]+1, 0
    y = tuple(a + b)
    return None if y == x else y
@functools.lru_cache(None)
def V(x):
    if x[3] == 7: return 1.0
    if max(x) >= 8 or sum(1 << e for e in x if e) > 300: return 0.0
    best = 0.0
    for d in range(3):
        y = mv(x, d)
        if y is not None: best = max(best, A(y) if max(y) < 8 else 0.0)
    return best
@functools.lru_cache(None)
def A(y):
    e = [i for i in range(8) if y[i] == 0]
    return sum(0.9*V(y[:i]+(1,)+y[i+1:]) + 0.1*V(y[:i]+(2,)+y[i+1:]) for i in e)/len(e)
print(V((0,0,0,6,0,0,0,0)))
