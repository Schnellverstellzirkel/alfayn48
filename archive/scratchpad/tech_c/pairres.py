# pairres.py IDX A.out B.out N [OUT]: per pair the win rate after the played move (A) and after the strong move (B), the paired
# gap B - A with its standard error, and the features of the two moves
import sys, math
from feat import describe, show, DN
idx = [l.split() for l in open(sys.argv[1])]; N = int(sys.argv[4])
wa = [int(l.split()[0]) for l in open(sys.argv[2])]; wb = [int(l.split()[0]) for l in open(sys.argv[3])]
assert len(wa) == len(wb) == len(idx) * N
rows = []
for k, w in enumerate(idx):
    a = wa[k*N:(k+1)*N]; b = wb[k*N:(k+1)*N]; d = [y - x for x, y in zip(a, b)]
    m = sum(d) / N; sd = math.sqrt(sum((v - m) ** 2 for v in d) / (N - 1)) if N > 1 else 0
    rows.append((w, sum(a) / N, sum(b) / N, m, sd / math.sqrt(N)))
gs = [r[3] for r in rows]
print(f"{len(rows)} pairs, {N} games a move | mean gap strong - played {sum(gs)/len(gs):+.4f} +- {math.sqrt(sum(r[4]**2 for r in rows))/len(rows):.4f}")
print("pairs with gap > 2 errors:", sum(r[3] > 2 * r[4] and r[4] > 0 for r in rows), "| gap < -2 errors:", sum(r[3] < -2 * r[4] and r[4] > 0 for r in rows), "| expected by noise about", round(0.023 * len(rows), 1), "each")
out = open(sys.argv[5], 'w') if len(sys.argv) > 5 else None
for w, pa, pb, m, e in rows:
    b = int(w[0], 16); f = describe(b, int(w[7]), int(w[8]))
    line = f"{w[0]} g{w[1]} t{w[2]} left{w[3]} won{w[4]} sum{w[5]} {DN[int(w[7])]}->{DN[int(w[8])]} judge+{w[9]} | A {pa:.3f} B {pb:.3f} gap {m:+.3f} +- {e:.3f} | " + ' '.join(f"{k}={v}" for k, v in f.items())
    if out: out.write(line + '\n')
