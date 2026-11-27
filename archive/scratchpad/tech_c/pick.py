# techniques agent C: boards to judge. pick.py TRACE OUT_TXT LAST STEP SEED
# Lost games: every STEP-th board of the last LAST moves. Won games: for every lost board, one board of a random won game
# at the nearest tile sum (same stage). One line per board: hex board, game, move index, moves to the end, won, tile sum,
# played afterstate (hex).
import sys, numpy as np, random
d = np.fromfile(sys.argv[1], dtype='<u8')
LAST, STEP = int(sys.argv[3]), int(sys.argv[4]); random.seed(int(sys.argv[5]))
z = np.flatnonzero(d == 0); games = []; s = 0
for e in z: games.append(d[s:e]); s = e + 1
def cells(b): return [(int(b) >> (4*i)) & 15 for i in range(16)]
def tsum(b): return sum(1 << v for v in cells(b) if v)
def alive(b):
    c = cells(b)
    for r in range(4):
        for k in range(4):
            v = c[r*4+k]
            if v == 0: return True
            if k < 3 and c[r*4+k+1] == v: return True
            if r < 3 and c[(r+1)*4+k] == v: return True
    return False
lost = []; won = []
for gi, g in enumerate(games):
    (won if alive(g[-1]) else lost).append(gi)
print(len(games), "games", len(lost), "lost", file=sys.stderr)
# per won game: tile sums of its boards to move (sorted, they never fall)
wsums = {}
for gi in won:
    g = games[gi]; bs = g[0:-1:2]; wsums[gi] = np.array([tsum(b) for b in bs])
out = open(sys.argv[2], 'w')
nl = nw = 0
for gi in lost:
    g = games[gi]; bs = g[0:-1:2]; xs = g[1:-1:2]; T = len(bs)
    for t in range(T - 1, max(-1, T - 1 - LAST), -STEP):
        b = bs[t]; ts = tsum(b)
        out.write(f"{int(b):016x} {gi} {t} {T - t} 0 {ts} {int(xs[t]):016x}\n"); nl += 1
        for _ in range(20):
            wg = random.choice(won); ws = wsums[wg]; k = int(np.searchsorted(ws, ts))
            if k < len(ws) and abs(int(ws[k]) - ts) <= 8:
                W = games[wg]; out.write(f"{int(W[2*k]):016x} {wg} {k} {len(ws) - k} 1 {int(ws[k])} {int(W[2*k+1]):016x}\n"); nw += 1; break
print(nl, "lost boards", nw, "won boards", file=sys.stderr)
