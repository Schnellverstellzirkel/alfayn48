# data agent 2026-11-27 13:55 (coordinator, item 1 of the exact 2-against-4 check): real afterstates at tile sum 32640..32767 (sq8y's
# domain starts at 32640) from our base traces from empty, and for each empty cell the two spawn children (a 2 and a 4 there). Writes
# aft.txt: "afterstate_hex game k real_cell real_val end_cell end_exp feedmask" and children.bin (unique boards, u64) for a sq8y probe.
# Chain and feed cells as in repr_lowent spawnmap: greedy path from the largest tile to its largest strictly lower neighbour (last of
# equals in the order up, down, left, right), feed cells = empty cells next to the end of the chain.
import numpy as np, sys
files, NG, out = sys.argv[1].split(","), int(sys.argv[2]), sys.argv[3]; LO, HI, TAG = int(sys.argv[4]), int(sys.argv[5]), sys.argv[6]
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
def chain_end(c):
    i = max(range(16), key=lambda j: (c[j], j))
    while True:
        best = None
        for j in nb(i):
            if 0 < c[j] < c[i] and (best is None or c[j] >= c[best]): best = j
        if best is None: return i
        i = best
SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
def tsum(a):
    e = (a[:, None] >> SH) & np.uint64(15); return np.where(e > 0, np.left_shift(1, e.astype(np.int64)), 0).sum(1)
A = []; kids = set(); g = 0
for f in files:
    w = np.fromfile(f, '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1])
    for a, b in zip(s0, z):
        if g >= NG: break
        gm = w[a:b]; B = gm[0::2]; X = gm[1::2]
        if len(X) == 0: g += 1; continue
        ts = tsum(X); sel = np.flatnonzero((ts >= LO) & (ts < HI))
        for k in sel:
            x = int(X[k]); c = nibs(x); e = chain_end(c); fm = sum(1 << j for j in nb(e) if c[j] == 0)
            rc, rv = -1, 0
            if k + 1 < len(B):
                y = int(B[k + 1]) ^ x
                for j in range(16):
                    if (y >> (4 * j)) & 15: rc, rv = j, (y >> (4 * j)) & 15; break
            A.append(f"{x:016x} {g} {k} {rc} {rv} {e} {c[e]} {fm}")
            for j in range(16):
                if c[j] == 0: kids.add(x | (1 << (4 * j))); kids.add(x | (2 << (4 * j)))
        g += 1
    if g >= NG: break
open(f'{out}/aft{TAG}.txt', 'w').write('\n'.join(A) + '\n'); np.array(sorted(kids), dtype='<u8').tofile(f'{out}/children{TAG}.bin')
print(f'{g} games, {len(A)} afterstates in the range, {len(kids)} unique children')
