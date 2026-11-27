# part 2: ours near the arrival, the examples with true tile values, and f94's 1-ply view of d8's moves before formation
import sys, subprocess, random, collections
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_open/fa.py').read()
exec(src[:src.index("d8 = sorted")])
def show(c): return ' / '.join(' '.join(f"{(1 << int(v)) if v else '.':>5}" for v in c[4 * r:4 * r + 4]) for r in range(4))
d8 = sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))
ours = [f'/mnt/steamlibrary/g2048math/traces/r4_s{s}.bin' for s in range(30009, 30018)]
rep = open(f'{OUT}/fa3.txt', 'w'); import os
def P(*a): print(*a); print(*a, file=rep); rep.flush()
# f94 1-ply on the 50 boards
L = [l.split() for l in open(f'{OUT}/onep.txt')]
MV = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_target/release/mvals'
o = subprocess.run([MV, '/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin', '8x6', '3'] + [l[1] for l in L], capture_output=True, text=True, env=dict(os.environ, G2048_SUMSPLIT='24576,28672,30720,31744,32256,32512,32768', G2048_TIGHT='3', G2048_TMAP='5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10')).stdout.split('\n')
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
