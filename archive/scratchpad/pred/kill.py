# children of the dangerous one-merge boards: every legal move, every empty cell, spawn 2 or 4
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/'
def line(v):
    t = [x for x in v if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):
    b = list(b); n = [0] * 16
    for k in range(4):
        idx = {0: [4*k, 4*k+1, 4*k+2, 4*k+3], 1: [4*k+3, 4*k+2, 4*k+1, 4*k], 2: [k, k+4, k+8, k+12], 3: [k+12, k+8, k+4, k]}[d]
        for i, x in zip(idx, line([b[i] for i in idx])): n[i] = x
    return tuple(n)
enc = lambda t: sum(x << (4 * k) for k, x in enumerate(t))
out = open(D + 'kids.hex', 'w'); meta = open(D + 'kids.meta', 'w'); n = 0
for name in ('ours', 'd8'):
    for l in open(D + name + '.surv'):
        p = l.split('|'); b = int(p[0].split()[0], 16); sv = [float(x) for x in p[2].split()[1:5]]
        if 1 - max(sv) <= 0.005: continue
        t = tuple((b >> (4 * k)) & 15 for k in range(16))
        for d in range(4):
            if sv[d] < 0: continue
            a = mv(t, d)
            for k in range(16):
                if a[k]: continue
                for v in (1, 2):
                    c = list(a); c[k] = v; c = tuple(c)
                    out.write('%016x %016x\n' % (enc(c), enc(c))); meta.write(f"{name} {b:016x} {d} {sv[d]:.6f} {k} {v}\n"); n += 1
print(n, 'children')
