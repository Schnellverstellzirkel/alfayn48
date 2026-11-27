import numpy as np, collections, sys
v = {}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); frame = v['frame']
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/early/death.py').read().split('for name, pat')[0].split("BN = ")[0])
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/early/'
exec(open(D + 'death.py').read().split('def band')[0].split('rng = ')[0])
src = open(D + 'death.py').read(); exec(src[src.index('def shape'):src.index('for name, pat')])
BN = ['8192 to 12287', '12288 to 16383', '16384 to 20479', '20480 to 24575', '24576 to 28671']
for k in range(5):
    for name in ('ours', 'd8'):
        R = []
        for l in open(D + f'{name}_{k}.surv'):
            p = l.split('|'); b = int(p[0].split()[0], 16); sv = [float(x) for x in p[1].split()[1:5]]
            R.append(([(b >> (4 * i)) & 15 for i in range(16)], 1 - max(sv)))
        X = np.array([r[0] for r in R]); dg = np.array([r[1] for r in R]); F = frame(X.astype(np.int16)); sp = shape(X)
        o = np.argsort(-dg); tot = dg.sum()
        line = f"{BN[k]:15s} {name:4s}: danger {100*dg.mean():.4f}%, top 10 boards {dg[o[:10]].sum()/max(tot,1e-12):.2f} of it"
        for lab, m in (('OFF', F['off']), ('CUT', F['cut']), ('row', sp == 'row'), ('block', sp == 'block'), ('other', sp == 'other')):
            if m.any(): line += f" | {lab} {100*m.mean():.0f}% d {100*dg[m].mean():.3f}% mass {dg[m].sum()/max(tot,1e-12):.2f}"
        print(line)
