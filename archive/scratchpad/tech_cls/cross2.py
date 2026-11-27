import sys
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'); import mx_cmp2 as X
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_cls'
n = 0; st = 0; close = {700: [0, 0], 1400: [0, 0], 3000: [0, 0]}
for l in open(D + '/cr_a.out'):
    p = l.split('|'); b = int(p[0].split()[0], 16); sc = [None if v == 'nan' else float(v) for v in p[1].split()]
    lg = [d for d in range(4) if sc[d] is not None]
    if len(lg) < 2: continue
    c = [(b >> (4 * i)) & 15 for i in range(16)]; o = sorted(lg, key=lambda d: -sc[d]); gap = sc[o[0]] - sc[o[1]]
    e1 = X.slide_board(c, o[0]).count(0); e2 = X.slide_board(c, o[1]).count(0); n += 1
    if (e1 <= 3) != (e2 <= 3):
        st += 1
        for t in close:
            if gap < t: close[t][0] += 1; close[t][1] += e1 > 3
print(f"{n} decisions, {st} straddle the 3/4 line; with a score lead under: " + "; ".join(f"{t}: {v[0]} ({100*v[0]/n:.2f}% of all decisions, open best on {100*v[1]/max(v[0],1):.0f}%)" for t, v in close.items()))
