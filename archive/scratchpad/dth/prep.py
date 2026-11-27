# networks agent 2026-11-26: death-time head study, step 1. Test boards of tech A's list (view A) and a sum-matched won control (view B),
# with the baselines: survd 3 (tech A's full_L.s3 / full_W.s3, best and played move; boards with 2+ empty cells are 1.0), empty cells, tile sum.
# Writes rows.txt: view k lost game move_no board after s3best s3played empties tsum, and aft.u64 for f94's V.
import sys, struct, bisect, random
sys.path.insert(0, '/mnt/steamlibrary/g2048math/techA/arr32k'); from g import *
W = '/mnt/steamlibrary/g2048math/techA/win16'; D = sys.argv[1]
s3 = {}
for tag in 'LW':
    for l in open(f'{W}/full_{tag}.s3'):
        p = l.split(); q = [float(x) for x in p[6:10]]; s3[(p[1], int(p[2]))] = (float(p[11]), q[NAMES.index(p[4])])
def emp(b): return sum(1 for v in cells(b) if v == 0)
rows = []; t = [l.split() for l in open(f'{D}/../dvs/boards.txt')]
for p in t:
    g, w, i, ts, bh, ah, pat, k = p[:8]; b = int(bh, 16); a = int(ah, 16); sb, sp = s3.get((g, int(i)), (1.0, 1.0))
    rows.append(('A', int(k), 1 - int(w), g, int(i), b, a, sb, sp, emp(b), tsum(b)))
# view B: for each lost board of the list, the won test game board at the nearest tile sum in the window, from a random won game
won = sorted(set(p[0] for p in t if p[1] == '1')); rng = random.Random(5); pool = {}
for g in won:
    s, gi = map(int, g.split('_')); B, Af, _ = game(s, gi)
    pool[g] = sorted((tsum(B[j]), j, B[j], Af[j]) for j in range(len(B)) if 16384 <= tsum(B[j]) < 31744)
for r in [r for r in rows if r[2] == 1]:
    g = rng.choice(won); P = pool[g]; j = bisect.bisect_left(P, (r[10], -1, 0, 0)); j = min(j, len(P) - 1)
    ts, ii, b, a = P[j]; sb, sp = s3.get((g, ii), (1.0, 1.0))
    rows.append(('B', r[1], 0, g, ii, b, a, sb, sp, emp(b), ts)); rows.append(('B',) + r[1:])
# view C: the won test-game board with the same number of empty cells and the nearest tile sum (all 200 won games' window boards)
byE = {}
for g in won:
    for ts, ii, b, a in pool[g]: byE.setdefault(emp(b), []).append((ts, g, ii, b, a))
for e in byE: byE[e].sort()
for r in [r for r in rows if r[0] == 'A' and r[2] == 1]:
    P = byE[r[9]]; j = min(bisect.bisect_left(P, (r[10], '', -1, 0, 0)), len(P) - 1)
    ts, g, ii, b, a = P[j]; sb, sp = s3.get((g, ii), (1.0, 1.0))
    rows.append(('C', r[1], 0, g, ii, b, a, sb, sp, emp(b), ts)); rows.append(('C',) + r[1:])
with open(f'{D}/rows.txt', 'w') as f, open(f'{D}/aft.u64', 'wb') as fa:
    for r in rows: f.write(' '.join(str(x) if not isinstance(x, int) or x < 2**20 else '%016x' % x for x in r) + '\n'); fa.write(struct.pack('<Q', r[6]))
print(len(rows), 'rows')
