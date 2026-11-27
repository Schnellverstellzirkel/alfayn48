# part 2: ours near the arrival, the examples with true tile values, and f94's 1-ply view of d8's moves before formation
import sys, subprocess, random, collections
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_open/fa.py').read()
exec(src[:src.index("d8 = sorted")])
def show(c): return ' / '.join(' '.join(f"{(1 << int(v)) if v else '.':>5}" for v in c[4 * r:4 * r + 4]) for r in range(4))
d8 = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))
ours = [f'/mnt/steamlibrary/g2048math/traces/r4_s{s}.bin' for s in range(30009, 30018)]
rep = open(f'{OUT}/fa2.txt', 'w')
def P(*a): print(*a); print(*a, file=rep); rep.flush()
for name, fs, step in (('ours', ours, 4), ('d8', d8, 1)):
    for S in (16640, 17408, 18432, 20480, 22528):
        lay = collections.Counter(); mm = []; nb = 0; blk = 0
        for f in fs:
            for gi, g in enumerate(games(f)):
                if gi % step: continue
                w = np.flatnonzero((g.M >= 14) & (g.T >= S))
                if not len(w): continue
                c = list(g.C[w[0]]); nb += 1; lay[X.cls(np.array([list(top4cells(c))]), X.CL4)[0]] += 1
                if len(mm) < 300: mm.append(minmoves(c, 5))
        mm = np.array(mm); P(f"{name} sum {S}: {nb} boards | top 4 row {100*lay[1]/nb:.0f}% block {100*lay[2]/nb:.0f}% other {100*lay[0]/nb:.0f}% | fewest moves to block: 0 {100*np.mean(mm==0):.0f}%, 1 {100*np.mean(mm==1):.0f}%, 2-3 {100*np.mean((mm>=2)&(mm<=3)):.0f}%, 4-5 {100*np.mean((mm>=4)&(mm<=5)):.0f}%, over 5 {100*np.mean(mm>5):.0f}%")
# block share by tile sum band in ours, all boards after the arrival
for name, fs, step in (('ours', ours, 2), ('d8', d8, 1)):
    n = np.zeros(8); k = np.zeros(8)
    for f in fs:
        for gi, g in enumerate(games(f)):
            if gi % step: continue
            m = (g.M == 14); b = ((g.T[m] - 16384) // 2048).clip(0, 7); np.add.at(n, b, 1); np.add.at(k, b, g.K[m])
    P(f"{name} block share by tile sum from 16384 in steps of 2048: " + ' '.join(f"{100*a/max(c,1):.0f}%" for a, c in zip(k, n)))
# examples with true values
random.seed(5); ex = []
for f in d8[:12]:
    for g in games(f):
        w = np.flatnonzero(g.M >= 14)
        if not len(w): continue
        arr = w[0]; f1 = np.flatnonzero(g.K[arr:] & (g.M[arr:] == 14))
        if len(f1) and f1[0] >= 20: ex.append((arr, arr + f1[0], g))
for arr, first, g in random.sample(ex, 5):
    P(f"example: arrival at sum {g.T[arr]}, formation {first - arr} moves later at sum {g.T[first]}, then the block holds {int(np.argmin(g.K[first:])) if not g.K[first:].all() else len(g.K)-first} boards")
    for k in (24, 16, 10, 5, 2, 1, 0): P(f"   -{k:2} (sum {g.T[first-k]}): {show(canon(list(g.C[first - k])))}")
    P(f"   +40 (sum {g.T[min(first+40, len(g.C)-1)]}): {show(canon(list(g.C[min(first+40, len(g.C)-1)])))}")
# f94 1-ply on the 50 boards
L = [l.split() for l in open(f'{OUT}/onep.txt')]
MV = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_target/release/mvals'
o = subprocess.run([MV, '/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin', '8x6', '3'] + [l[1] for l in L], capture_output=True, text=True).stdout.split('\n')
recs = []; cur = None
for line in o:
    if line.startswith('board'): cur = []; recs.append(cur)
    elif line.strip().startswith('move') and cur is not None:
        p = line.split(); q3 = float(p[3]); q1 = float(p[5]); aft = line.split('after')[1]
        ex_ = [0 if tok == '.' else int(tok) for tok in aft.replace('/', ' ').split()]; cur.append((q3, q1, ex_))
n = 0; s1 = s3 = 0; g1 = []; g3 = []; blkp = 0; f1blk = 0
for l, r in zip(L, recs):
    x = [int(v) for v in cells(int(l[2], 16))]
    j = next((k for k, (_, _, a) in enumerate(r) if a == x), None)
    if j is None: continue
    n += 1; b1 = max(range(len(r)), key=lambda k: r[k][1]); b3 = max(range(len(r)), key=lambda k: r[k][0])
    s1 += b1 == j; s3 += b3 == j; g1.append((r[b1][1] - r[j][1]) / abs(r[b1][1])); g3.append((r[b3][0] - r[j][0]) / abs(r[b3][0]))
P(f"f94 on {n} d8 boards 1 to 5 moves before the first block (sums about 16500): 1-ply picks d8's move on {s1} ({100*s1/n:.0f}%), 3-ply on {s3} ({100*s3/n:.0f}%); "
  f"when it differs, d8's move is below f94's best by median {100*np.median([g for g in g1 if g > 0]) if any(g > 0 for g in g1) else 0:.2f}% (1-ply), {100*np.median([g for g in g3 if g > 0]) if any(g > 0 for g in g3) else 0:.2f}% (3-ply) of the value")
open(f'{OUT}/mvals.txt', 'w').write('\n'.join(o))
