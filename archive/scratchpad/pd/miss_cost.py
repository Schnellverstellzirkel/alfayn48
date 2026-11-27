# Exact loss per missed board: probe OUT (board hex, value, 4 move values on the turned board, turn) against my
# missed records (family frame, played move in byte 11). The direction map per turn is learned from the data: for each
# turn, the permutation of the 4 directions that best matches the legal bits (illegal = -1) and the one-move masks.
import numpy as np, sys, itertools, collections
dt = np.dtype([('b','<u8'),('m','u1'),('legal','u1'),('fam','u1'),('x','u1'),('h','<u2'),('e','<u2')])
rec = {int(r['b']): r for r in np.fromfile(sys.argv[2], dtype=dt)}
rows = collections.defaultdict(list); unsolved = 0
for ln in open(sys.argv[1]):
    p = ln.split()
    if len(p) != 7: continue
    b = int(p[0], 16)
    mv = [float(x) for x in p[2:6]]
    if b in rec and max(mv) < 0: unsolved += 1
    elif b in rec: rows[int(p[6])].append((rec[b], float(p[1]), mv))
print("unsolved by the probe solve (all moves -1):", unsolved); print("matched", sum(len(v) for v in rows.values()), "of", len(rec), "missed records; turns", {t: len(v) for t, v in sorted(rows.items())})
loss = []; zero = 0; legal_ok = []; qz = []
for t, v in sorted(rows.items()):
    best, bs = None, -1
    for P in itertools.permutations(range(4)):   # P[d] = turned direction of family direction d
        s = sum(int(all((int(r['legal']) >> d) & 1 == int(mv[P[d]] >= 0) for d in range(4)) and (int(r['m']) >> int(np.argmax([mv[P[d]] for d in range(4)]))) & 1 == 1) for r, _, mv in v)
        if s > bs: best, bs = P, s
    print(f"turn {t}: map {best}, agreement {100*bs/len(v):.1f}% of {len(v)}")
    for r, val, mv in v:
        q = mv[best[int(r['x'])]]; qz.append(q == 0.0); legal_ok.append(all((int(r['legal']) >> d) & 1 == int(mv[best[d]] >= 0) for d in range(4))); loss.append(max(mv) - q); zero += q == 0.0
loss = np.array(loss); n = len(loss)
print(f"legality agrees on {100*np.mean(legal_ok):.2f}% of scored misses"); print(f"misses scored {n}; played move valued exactly 0 (left the list or lost): {100*zero/n:.1f}%")
for c in [1e-4, 2e-4, 1e-3, 3e-3, 1e-2, 3e-2, 1e-1]: print(f"  loss <= {c:g}: {100*(loss<=c).mean():.1f}%")
print(f"  mean loss {loss.mean():.5f}, median {np.median(loss):.5f}; times the 25.5% miss rate = {0.2552*loss.mean():.5f} per advised state")
nz = loss[~np.array(qz)]
print(f'excluding played moves valued 0 (list exits): {len(nz)} misses, median {np.median(nz):.5f}, mean {nz.mean():.5f}; <=1e-3 {100*(nz<=1e-3).mean():.1f}%, <=1e-2 {100*(nz<=1e-2).mean():.1f}%, <=1e-1 {100*(nz<=1e-1).mean():.1f}%')
