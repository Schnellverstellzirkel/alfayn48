# techniques agent A, for the networks agent: root decisions at the two table crossings a move decides.
# stage x: extract boards from r4_s30009-17 traces; stage y: read luck --score output (3-ply, scores left right up down)
import sys, numpy as np
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'); import mx_cmp2 as X
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_cls'
SH = np.arange(16, dtype=np.uint64) * np.uint64(4); POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64)
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def tob(c): return sum(int(v) << (4 * i) for i, v in enumerate(c))
if sys.argv[1] == 'x':
    fa = open(D + '/cr_a.txt', 'w'); fb = open(D + '/cr_b.txt', 'w'); na = nb = 0
    for s in range(30009, 30018):
        d = np.fromfile(f'/mnt/steamlibrary/g2048math/traces/r4_s{s}.bin', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
        for gi, (a, e) in enumerate(zip(st, z)):
            g = d[a:e]; B = g[0:len(g) - 1:2]; Xa = g[1::2][:len(B)]
            C = ((B[:, None] >> SH) & np.uint64(15)).astype(np.int64); mx = C.max(1); ts = POW[C].sum(1)
            for i in np.flatnonzero((mx == 14) & (ts < 30720))[gi % 40::40]: fa.write(f"{int(B[i]):016x} {int(Xa[i]):016x}\n"); na += 1
            for i in np.flatnonzero((mx == 13) & ((C == 13).sum(1) >= 2)):
                c = cells(int(B[i]))
                if any(max(X.slide_board(c, dd)) == 14 for dd in range(4)): fb.write(f"{int(B[i]):016x} {int(Xa[i]):016x}\n"); nb += 1
    print(na, 'boards for (a),', nb, 'boards for (b)')
else:
    def read(f):
        out = []
        for l in open(f):
            p = l.split('|'); w = p[0].split(); sc = [None if v == 'nan' else float(v) for v in p[1].split()]
            out.append((int(w[0], 16), int(w[1], 16), sc))
        return out
    A = read(D + '/cr_a.out'); n = split = ok = 0; opened = 0; agree = 0
    for b, x, sc in A:
        c = cells(b); legal = [d for d in range(4) if sc[d] is not None]
        if len(legal) < 2: continue
        o = sorted(legal, key=lambda d: -sc[d]); e1 = X.slide_board(c, o[0]).count(0); e2 = X.slide_board(c, o[1]).count(0)
        n += 1; agree += tob(X.slide_board(c, o[0])) == x
        if (e1 <= 3) != (e2 <= 3): split += 1; opened += e1 > 3
    print(f"(a) under 30720, {n} root decisions with 2 or more moves (3-ply search alone; it matches the played move on {100*agree/n:.0f}%): best and second on opposite sides of the 3/4 empty line on {split} ({100*split/n:.1f}%); in those, the best move is the open one on {100*opened/max(split,1):.0f}%")
    Bv = read(D + '/cr_b.out'); n = chosen = best = 0; gaps = []
    for b, x, sc in Bv:
        c = cells(b); mk = [d for d in range(4) if sc[d] is not None and max(X.slide_board(c, d)) == 14]; other = [d for d in range(4) if sc[d] is not None and d not in mk]
        if not mk: continue
        n += 1; chosen += max(cells(x)) == 14
        if other:
            bm = max(sc[d] for d in mk); bo = max(sc[d] for d in other); best += bm > bo; gaps.append((bm - bo) / abs(bo))
        else: best += 1
    g = np.array(gaps)
    print(f"(b) boards where a move makes the 16384: {n}; the played move makes it on {100*chosen/n:.1f}%; the 3-ply search ranks the merge first on {100*best/n:.1f}%; merge minus best other: median {100*np.median(g):+.1f}% of the value (p10 {100*np.percentile(g,10):+.1f}%, p90 {100*np.percentile(g,90):+.1f}%), {len(g)} boards with another legal move")
