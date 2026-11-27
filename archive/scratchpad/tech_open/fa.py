# techniques agent A, 2026-11-21: how the record player forms the 2x2 corner block after the 16384 arrival, and where ours stands.
# Trace format as mx_cmp2.py (b0 x0 b1 x1 ... then 0). Boards to move are the even positions.
import sys, glob, collections, random
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad')
import numpy as np, mx_cmp2 as X
OUT = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_open'
BLK = {0: (0, 1, 4, 5), 3: (3, 2, 7, 6), 12: (12, 13, 8, 9), 15: (15, 14, 11, 10)}
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def block4(c):
    m = max(c); top = sorted(c, reverse=True)[:4]
    return any(c[k] == m and sorted((c[i] for i in v), reverse=True) == top for k, v in BLK.items())
def tsum(c): return sum(1 << v for v in c if v)
def show(c): return ' / '.join(' '.join(f"{(1 << v) if v else '.':>5}" for v in c[4 * r:4 * r + 4]) for r in range(4))
def canon(c):  # the symmetry that puts the largest tile in cell 0 and, among those, the larger second cell first
    best = None
    for p in X.PERMS:
        t = [c[j] for j in p]
        if best is None or (t[0], t[1], t[4]) > (best[0], best[1], best[4]): best = t
    return best
def top4cells(c):
    t = canon(c); order = sorted(range(16), key=lambda i: (-t[i], i)); return tuple(sorted(order[:4]))
def minmoves(c, cap=6):  # fewest moves (spawns ignored) to a board with the block, cap+1 when not within cap
    if block4(c): return 0
    fr = {tuple(c)}
    for d in range(1, cap + 1):
        nx = set()
        for s in fr:
            for m in range(4):
                n = tuple(X.slide_board(list(s), m))
                if n == s: continue
                if block4(n): return d
                nx.add(n)
        fr = nx
    return cap + 1
SH = np.arange(16, dtype=np.uint64) * np.uint64(4); BL = np.array([v for v in BLK.values()]); CO = np.array(list(BLK))
POW = np.array([0] + [1 << k for k in range(1, 16)], dtype=np.int64)
class G:  # one game: raw u64 list g, boards to move as a cell array C, block mask K, tile sums T, max rank M
    pass
def games(f):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for a, e in zip(st, z):
        g = d[a:e]; b = g[0::2]; C = ((b[:, None] >> SH) & np.uint64(15)).astype(np.int8)
        m = C.max(1); top = np.sort(C, 1)[:, -4:]; K = np.zeros(len(C), bool)
        for k, v in BLK.items(): K |= (C[:, k] == m) & (np.sort(C[:, list(v)], 1) == top).all(1)
        o = G(); o.g = g; o.C = C; o.K = K; o.T = POW[C].sum(1); o.M = m; yield o
def study(fs, name, nshow=5):
    rows = []; ex = []
    for f in fs:
        for g in games(f):
            w = np.flatnonzero(g.M >= 14)
            if not len(w): continue
            arr = w[0]; won = g.M[-1] >= 15; L = len(g.C)
            f1 = np.flatnonzero(g.K[arr:] & (g.M[arr:] == 14))
            if not len(f1): rows.append((int(g.T[arr]), None, 0, 0, won)); continue
            first = arr + f1[0]; nk = np.flatnonzero(~g.K[first:]); hold = int(nk[0]) if len(nk) else L - first
            w15 = np.flatnonzero(g.M[first:] >= 15); end = first + (w15[0] if len(w15) else L - first)
            share = float(g.K[first:end].mean()) if end > first else 1.0
            rows.append((int(g.T[arr]), int(g.T[first]), hold, share, won))
            ex.append((first - arr, [list(g.C[max(arr, first - k)]) for k in (20, 15, 10, 5, 2, 1, 0)], [int(g.T[max(arr, first - k)]) for k in (20, 10, 5, 1, 0)]))
    return rows, ex
d8 = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))
oth = [f for f in glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d[34]_*.bin')]
ours = [f'/mnt/steamlibrary/g2048math/traces/r4_s{s}.bin' for s in range(30009, 30018)]
rep = open(f'{OUT}/fa.txt', 'w')
def P(*a): print(*a); print(*a, file=rep); rep.flush()
for name, fs in [('d8', d8)] + [(f.split('/')[-1][:-4], [f]) for f in sorted(oth)]:
    rows, ex = study(fs, name)
    fsum = [r[1] for r in rows if r[1] is not None]
    P(f"== {name}: {len(rows)} games with a 16384 | arrival sum median {np.median([r[0] for r in rows]):.0f} | block formed in {len(fsum)} ({100*len(fsum)/max(1,len(rows)):.0f}%)")
    if fsum:
        q = np.percentile(fsum, [10, 25, 50, 75, 90]); P(f"   first formation tile sum p10 {q[0]:.0f} p25 {q[1]:.0f} median {q[2]:.0f} p75 {q[3]:.0f} p90 {q[4]:.0f}")
        hold = [r[2] for r in rows if r[1] is not None]; sh = [r[3] for r in rows if r[1] is not None]
        P(f"   first hold (boards in a row) median {np.median(hold):.0f} mean {np.mean(hold):.0f} | share of boards with the block from formation to 32768 or death: mean {np.mean(sh):.3f}")
        P(f"   moves from 16384 arrival to formation: median {np.median([e[0] for e in ex]):.0f}")
        won = [r for r in rows if r[1] is not None]; P(f"   won {100*np.mean([r[4] for r in won]):.1f}% of games that formed it, {100*np.mean([r[4] for r in rows if r[1] is None]) if len(rows)>len(won) else float('nan'):.1f}% of the others")
    if name == 'd8':
        F50 = np.median(fsum); runup = collections.Counter(); mm = collections.defaultdict(list)
        for e in ex:
            for k, c in zip((20, 15, 10, 5, 2, 1, 0), e[1]):
                runup[(k, top4cells(c))] += 1
                if len(mm[k]) < 300: mm[k].append(minmoves(c, 5))
        for k in (20, 10, 5, 2, 1):
            tot = sum(v for (kk, _), v in runup.items() if kk == k); top = sorted(((v, p) for (kk, p), v in runup.items() if kk == k), reverse=True)[:3]
            P(f"   {k} boards before formation: top-4 cells (canonical, 16384 at cell 0) " + ', '.join(f"{p} {100*v/tot:.0f}%" for v, p in top) + f" | min moves to block mean {np.mean(mm[k]):.2f}, share at 1: {100*np.mean(np.array(mm[k])==1):.0f}%")
        random.seed(5)
        for e in random.sample(ex, 5):
            P(f"   example: {e[0]} moves from arrival to formation, sums {e[2]}")
            for k, c in zip((20, 10, 5, 2, 1, 0), [e[1][i] for i in (0, 2, 3, 4, 5, 6)]): P(f"     -{k:2}: {show(canon(c))}")
        # boards for the 1-ply check: d8 boards 1 to 5 before formation, with the afterstate d8 played
        sel = []
        for f in d8:
            for g in games(f):
                w = np.flatnonzero(g.M >= 14)
                if not len(w): continue
                arr = w[0]; f1 = np.flatnonzero(g.K[arr:] & (g.M[arr:] == 14))
                if not len(f1) or f1[0] < 6: continue
                first = arr + f1[0]
                for k in (1, 2, 3, 5):
                    i = first - k; sel.append((k, int(g.g[2 * i]), int(g.g[2 * i + 1]), int(g.T[i])))
        random.shuffle(sel); open(f'{OUT}/onep.txt', 'w').write(''.join(f"{k} {b:016x} {x:016x} {s}\n" for k, b, x, s in sel[:50]))
P("== ours r4 and d8 at the same tile sums (first board at or above the sum after the 16384 arrival; at most 400 boards for the move count)")
for name, fs, step in (('ours', ours, 4), ('d8', d8, 1)):
    for S in (24576, 26624, 28672):
        lay = collections.Counter(); mm = []; nb = 0
        for f in fs:
            for gi, g in enumerate(games(f)):
                if gi % step: continue
                w = np.flatnonzero((g.M >= 14) & (g.T >= S))
                if not len(w): continue
                c = list(g.C[w[0]]); nb += 1; lay[X.cls(np.array([list(top4cells(c))]), X.CL4)[0]] += 1
                if len(mm) < 400: mm.append(minmoves(c, 5))
        mm = np.array(mm); P(f"   {name} sum {S}: {nb} boards | top 4 row {100*lay[1]/nb:.0f}% block {100*lay[2]/nb:.0f}% other {100*lay[0]/nb:.0f}% | min moves to block (no spawns): 0 {100*np.mean(mm==0):.0f}%, 1 {100*np.mean(mm==1):.0f}%, 2-3 {100*np.mean((mm>=2)&(mm<=3)):.0f}%, 4-5 {100*np.mean((mm>=4)&(mm<=5)):.0f}%, over 5 {100*np.mean(mm>5):.0f}%")
