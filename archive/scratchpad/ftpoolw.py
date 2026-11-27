"""ftpool.py NAME NBOARDS TRACE...: boards to move at tile sum >= 28672 (no 32768, two legal moves or more) from the traces:
half uniform, half with the 16384 in a corner, the chain along its edge and a legal move that takes it off the corner.
For each legal move, 8 spawn draws (shared across the moves of a board) give the pool games. Writes NAME.bin, NAME_meta.txt."""
import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
name, NB = sys.argv[1], int(sys.argv[2]); rng = np.random.default_rng(37); SH = np.arange(16, dtype=np.uint64) * np.uint64(4)
lines=[[0,1,2,3],[0,4,8,12],[3,2,1,0],[3,7,11,15],[12,13,14,15],[12,8,4,0],[15,14,13,12],[15,11,7,3]]
uni, cls = [], []
for f in sys.argv[3:]:
    d = np.fromfile(f, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    c = np.empty((len(d), 16), np.int8)
    for k in range(16): c[:, k] = ((d >> SH[k]) & np.uint64(15)).astype(np.int8)
    ts = np.zeros(len(d), np.int32)
    for k in range(16): ck = c[:, k].astype(np.int32); ts += np.where(ck > 0, np.left_shift(1, ck), 0)
    chain = np.zeros(len(d), bool)
    for ln in lines: chain |= (c[:, ln[0]] == 14) & (c[:, ln[1]] == 13) & (c[:, ln[2]] == 12) & (c[:, ln[3]] == 11)
    ok = (ts >= 28672) & (ts < 31744) & ~(c == 15).any(1)
    for a, b in zip(st, z):
        idx = np.arange(a, b, 2); idx = idx[ok[idx]]
        uni.extend(int(d[i]) for i in idx[rng.random(len(idx)) < 0.01])
        pass  # cls.extend(int(d[i]) for i in idx[chain[idx]][rng.random(chain[idx].sum()) < 0.05])
def legal(cs): return [dd for dd in range(4) if move(cs, dd)[0] != cs]
rng.shuffle(uni); rng.shuffle(cls)
pick_u = [b for b in uni if len(legal(cells(b))) >= 2][:NB]
pick_c = []
for b in cls:
    cs = cells(b); L = legal(cs)
    if len(L) >= 2 and any(norm(move(cs, dd)[0]) is None for dd in L) and any(norm(move(cs, dd)[0]) is not None for dd in L): pick_c.append(b)
    if len(pick_c) >= 0: break
def enc(cs): return sum(int(v) << (4 * i) for i, v in enumerate(cs))
pool, meta = [], open(f'{name}_meta.txt', 'w'); K = 8
for bi, (b, kind) in enumerate([(b, 'u') for b in pick_u] + [(b, 'c') for b in pick_c]):
    cs = cells(b); U = rng.random((K, 2))
    for dd in legal(cs):
        aft = move(cs, dd)[0]; e = [i for i in range(16) if aft[i] == 0]
        for s in range(K):
            x = list(aft); x[e[int(U[s, 0] * len(e))]] = 2 if U[s, 1] < 0.1 else 1
            pool.append(enc(x)); meta.write(f'{bi} {kind} {b:016x} {dd} {s} {enc(aft):016x} {int(norm(aft) is None)}\n')
np.array(pool, dtype='<u8').tofile(f'{name}.bin')
print(name, len(pick_u), 'uniform', len(pick_c), 'corner-class boards', len(pool), 'games')
