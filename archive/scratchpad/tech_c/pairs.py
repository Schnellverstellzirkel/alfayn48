# pairs.py DIS_FILE N OUTPREFIX [MAX]: paired pools for the move-pair games. Line k of DIS_FILE gives games k*N .. k*N+N-1 in
# both pools: pool A holds the played afterstate, pool B the strong judge's afterstate. Run both pools with the same seed, so
# game g of A and game g of B draw the same random stream (luck --pafter: rng = seed ^ (g+1)*K).
import sys, struct
from feat import move
N = int(sys.argv[2]); pre = sys.argv[3]; mx = int(sys.argv[4]) if len(sys.argv) > 4 else 10**9
A = []; B = []; idx = []
for l in open(sys.argv[1]):
    w = l.split(); b = int(w[0], 16); pd, sd = int(w[7]), int(w[8])
    xa, xb = move(b, pd), move(b, sd); assert xa == int(w[6], 16) and xb != b and xa != xb
    A += [xa] * N; B += [xb] * N; idx.append(l.strip())
    if len(idx) >= mx: break
open(pre + '_A.bin', 'wb').write(struct.pack(f'<{len(A)}Q', *A)); open(pre + '_B.bin', 'wb').write(struct.pack(f'<{len(B)}Q', *B))
open(pre + '_idx.txt', 'w').write('\n'.join(idx) + '\n')
print(len(idx), "pairs,", len(A), "games per pool")
