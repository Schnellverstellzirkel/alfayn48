# techniques agent: the 1024 build (chain 16384 8192 4096 2048 each once, tail 2048): steps, deaths, chosen and forced breaks, the
# cell where the 1024 is completed, from a --tracex trace. Also writes the boards of the step (for scoring) when a 3rd argument is given.
import sys, numpy as np, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_breaks2.py').read().split("steps = []")[0].split("d = np.fromfile")[0])
exec("def slide" + open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_breaks2.py').read().split("def slide")[1].split("steps = []")[0])
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.nonzero(d == 0)[0]; st = np.concatenate([[0], z[:-1] + 1])
def ex(b): b = int(b); return [(b >> (4*i)) & 15 for i in range(16)]
def canon(c):
    # orientation with the 16384 at cell 0 and the 8192 in row 0 (cell 1)
    best = None
    for k in range(8):
        g = [c[4*r:4*r+4] for r in range(4)]
        for _ in range(k % 4): g = [list(x) for x in zip(*g[::-1])]
        if k >= 4: g = [r[::-1] for r in g]
        s = [v for r in g for v in r]
        if s[0] == 14 and s[1] == 13: return s
    return None
W = open(sys.argv[2], 'w') if len(sys.argv) > 2 else None
N = collections.Counter(); C = collections.Counter(); cellc = collections.Counter(); games = 0; died = 0; nb = 0; brk = [0, 0]; steps = 0
for a, e in zip(st, z):
    g = d[a:e]; bs = g[0:-1:2]; xs = g[1:-1:2]; won = max(ex(g[-1])) >= 15; inb = False; seen = False
    for b, x in zip(bs, xs):
        c = ex(b); s = sum(1 << v for v in c if v)
        isb = max(c) == 14 and all(c.count(v) == 1 for v in (14, 13, 12, 11)) and c.count(10) <= 1 and s >= 30720 and not (c.count(10) == 1 and c.count(9) == 0 and False)
        v = 14
        while v > 1 and c.count(v) == 1: v -= 1
        tv = v + 1
        if tv == 11 and max(c) == 14:
            if not seen: steps += 1; seen = True
            inb = True; nb += 1
            if W: W.write(f"{int(b):016x}\n")
            cells = [i for i in range(16) if c[i] >= tv]; y = ex(x)
            if any(y[i] != c[i] and not (y[i] > c[i]) for i in cells):
                alt = [w for w in (mv(c, dd) for dd in range(4)) if w != c]
                forced = all(any(w[i] != c[i] and not (w[i] > c[i]) for i in cells) for w in alt)
                brk[1 if forced else 0] += 1
        elif inb and tv == 10:
            cc = canon(c); cellc[cc.index(10) if cc else -1] += 1; inb = False
    if inb and not won: died += 1
print(f"{sys.argv[1].split('/')[-1]}: {len(z)} games, {steps} enter the 1024 build, {died} die in it ({died/max(steps,1)*100:.2f}%), {nb} boards ({nb/max(steps,1):.0f} a step)")
print(f"  chosen breaks {brk[0]} ({brk[0]/max(nb,1)*1000:.1f} per 1000 boards), forced {brk[1]} ({brk[1]/max(nb,1)*1000:.1f})")
print("  cell of the completed 1024 (16384 at cell 0, 8192 at cell 1): " + ", ".join(f"{k}: {v}" for k, v in cellc.most_common(5)))
