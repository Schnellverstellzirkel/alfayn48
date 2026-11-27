# techniques agent: played move against the rung-3 choice on sampled 1024-build boards (luck --score --scorecut output)
import sys, numpy as np, collections
exec("def slide" + open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_breaks2.py').read().split("def slide")[1].split("steps = []")[0])
def ex(b): return [(b >> (4*i)) & 15 for i in range(16)]
def pack(c): x = 0
for fn in sys.argv[1:]:
    R = collections.defaultdict(lambda: [0, 0, []])
    for l in open(fn):
        w = l.split('|'); f = w[0].split(); b, x, o = int(f[0], 16), int(f[1], 16), f[2]
        sc = [float(v) if v != 'nan' else None for v in w[1].split()]
        c = ex(b); y = ex(x); pd = [d for d in range(4) if mv(c, d) == y]
        if not pd: continue
        best = max(v for v in sc if v is not None); bd = [d for d in range(4) if sc[d] is not None and sc[d] == best]
        r = R[o]; r[0] += 1
        if pd[0] not in bd: r[1] += 1; r[2].append(best - sc[pd[0]])
    for o, (n, k, g) in R.items(): print(f"{fn.split('/')[-1]} {o}: {n} boards, played move differs from rung 3 alone on {k} ({k/n*100:.2f}%), median gap {np.median(g) if g else 0:.0f} points")
