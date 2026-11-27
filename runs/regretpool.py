#!/usr/bin/env python3
"""runs/regretpool.py TRACE NBOARDS REPS OUT [SEED] [all]: a regret audit of the player that made TRACE (luck --trace).
One overdue board per game (net::overdue: the tile sum has passed a crossing and its tile is not made), NBOARDS boards
in all. With `all` the boards are drawn from every board with a 16384 instead. For each legal move of each board, REPS
boards = the afterstate of the move with a random spawn. They go to OUT.bin (a pool for luck), and OUT.npz holds for
every pool row the board index and the move, the move the player chose (from the next board of the trace), and the
boards. Playing the pool with the same player and counting wins per (board, move) gives the win chance of every
move: runs/regretfit.py."""
import sys, numpy as np, random
trace, NB, REPS, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
seed = int(sys.argv[5]) if len(sys.argv) > 5 else 1; ALL = 'all' in sys.argv[6:]
random.seed(seed)
w = np.fromfile(trace, dtype=np.uint64); z = np.flatnonzero(w == 0); st = np.concatenate(([0], z[:-1] + 1))
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(int(e) << (4 * i) for i, e in enumerate(c))
def slide(l):
    t = [x for x in l if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
LINES = [[[4 * r + c for c in range(4)] for r in range(4)], [[4 * r + 3 - c for c in range(4)] for r in range(4)],
         [[4 * r + c for r in range(4)] for c in range(4)], [[4 * (3 - r) + c for r in range(4)] for c in range(4)]]
def move(c, d):
    o = list(c)
    for line in LINES[d]:
        s = slide([c[i] for i in line])
        for i, v in zip(line, s): o[i] = v
    return o
def overdue(c):
    have = set(c); ts = sum(1 << e for e in c if e)
    if 14 not in have or 15 in have: return False
    if ts >= 32768: return True
    h = 13
    while h > 0 and h in have: h -= 1
    if h == 0: return False
    return ts >= sum(1 << e for e in c if e > h) + (1 << h)
rows = []; boards = []; chosen = []; pool = []
games = [(a, b) for a, b in zip(st, z) if b - a >= 2]; random.shuffle(games)
for a, b in games:
    if len(boards) >= NB: break
    cand = [k for k in range(a, b - 1) if (ALL and 14 in cells(w[k])) or (not ALL and overdue(cells(w[k])))]
    if not cand: continue
    k = random.choice(cand); c = cells(w[k]); nxt = cells(w[k + 1]); ch = -1; afs = []
    for d in range(4):
        m = move(c, d)
        if m == c: continue
        afs.append((d, m))
        diff = [i for i in range(16) if m[i] != nxt[i]]
        if len(diff) == 1 and m[diff[0]] == 0 and nxt[diff[0]] in (1, 2): ch = d
    if ch < 0 or len(afs) < 2: continue
    bi = len(boards); boards.append(int(w[k])); chosen.append(ch)
    for d, m in afs:
        emp = [i for i in range(16) if m[i] == 0]
        for r in range(REPS):
            i = random.choice(emp); t = 1 if random.random() < 0.9 else 2
            x = list(m); x[i] = t; pool.append(pack(x)); rows.append((bi, d, r))
np.array(pool, dtype=np.uint64).tofile(out + '.bin')
np.savez(out + '.npz', rows=np.array(rows, dtype=np.int64), boards=np.array(boards, dtype=np.uint64), chosen=np.array(chosen, dtype=np.int64))
print('%d boards, %d pool rows (%.2f legal moves per board)' % (len(boards), len(pool), len(pool) / REPS / max(len(boards), 1)))
