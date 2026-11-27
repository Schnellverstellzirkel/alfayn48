import sys, numpy as np
d = np.fromfile(sys.argv[1], dtype='<u8'); games=[]; cur=[]
for x in d:
    if x == 0: games.append(cur); cur=[]
    else: cur.append(int(x))
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def show(b):
    c = cells(b); return '\n'.join(' '.join(f"{(1<<v) if v else 0:>6}" for v in c[r*4:r*4+4]) for r in range(4))
def alive(b):
    c = cells(b)
    for r in range(4):
        for k in range(4):
            v = c[r*4+k]
            if v == 0: return True
            if k < 3 and c[r*4+k+1] == v: return True
            if r < 3 and c[(r+1)*4+k] == v: return True
    return False
lost = [g for g in games if not alive(g[-1])]
print(len(games), "games,", len(lost), "lost")
for g in lost[:int(sys.argv[2])]:
    print(f"moves {len(g)}, tile sum {sum(1<<v for v in cells(g[-1]) if v)}"); print(show(g[-1])); print()

# --- pattern counts (techniques 2026-11-20) ---
CORN = (0, 3, 12, 15)
def snakes():
    out = []
    for o in range(8):
        path = []
        for r in range(4):
            row = [(r, k) for k in range(4)]
            if r % 2: row.reverse()
            path += row
        def tf(rc):
            r, k = rc
            if o & 1: k = 3 - k
            if o & 2: r = 3 - r
            if o & 4: r, k = k, r
            return r * 4 + k
        out.append([tf(x) for x in path])
    return out
SN = snakes()
def prefix(b):
    c = cells(b); best = 0
    for p in SN:
        n = 1
        while n < 16 and c[p[n]] and c[p[n]] < c[p[n-1]]: n += 1
        best = max(best, n)
    return best
def corner(b):
    c = cells(b); m = max(c); return any(c[i] == m for i in CORN)
def tsum(b): return sum(1 << v for v in cells(b) if v)
won = [g for g in games if alive(g[-1])]
print("\nlost games: max tile in a corner at the end:", sum(corner(g[-1]) for g in lost), "of", len(lost))
print("lost: snake prefix at the end (length of the strictly falling chain from a corner):", sorted(prefix(g[-1]) for g in lost))
print("lost: tile sum at the end >= 32768 (enough to finish):", sum(tsum(g[-1]) >= 32768 for g in lost))
# boards before moves: even positions (b0 x0 b1 x1 ...); share of positions with the max tile out of its corner
for name, gs in (("lost", lost), ("won", won)):
    tot = sum(len(g[0:-1:2]) for g in gs); off = sum(sum(not corner(b) for b in g[0:-1:2]) for g in gs)
    print(f"{name}: boards to move {tot}, max tile out of a corner on {100*off/tot:.2f}%")

def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def adjchain(b):
    # from the max tile, follow neighbours holding exactly half (exponent - 1); length of the chain
    c = cells(b); m = max(c); start = [i for i in range(16) if c[i] == m]
    best = 0
    def walk(i, seen):
        n = 1
        for j in nb(i):
            if j not in seen and c[j] == c[i] - 1 and c[j] > 0: n = max(n, 1 + walk(j, seen | {j}))
        return n
    for s in start: best = max(best, walk(s, {s}))
    return best
def ranks(b):
    # exponents of the 8 largest distinct ranks present, from the top
    c = sorted([v for v in cells(b) if v], reverse=True); return c
import collections
print("\nlost: adjacent halving chain from the max tile at the end:", collections.Counter(adjchain(g[-1]) for g in lost))
# where does the chain break? the first missing rank below the max that exists on the board but is not adjacent
def gap(b):
    c = cells(b); L = adjchain(b); m = max(c); nxt = m - L
    return nxt, (nxt in c)
print("lost: (first rank the chain misses, is that rank on the board somewhere)", collections.Counter((1 << gap(g[-1])[0], gap(g[-1])[1]) for g in lost).most_common(10))
# boards at tile sum 31744..32000 (just after arrival) in won and lost games: chain length
for name, gs in (("lost", lost), ("won", won)):
    v = [adjchain(b) for g in gs for b in g[0:-1:2] if 31744 <= tsum(b) < 32000]
    print(name, "chain length on boards with tile sum 31744 to 32000: mean", round(sum(v)/len(v), 2), collections.Counter(v).most_common(6))

def line_of_four(b):
    # the chain max, max-1, max-2, max-3 along one edge: return (cells of the line in order) or None
    c = cells(b); m = max(c)
    for p in SN:
        if [c[p[i]] for i in range(4)] == [m, m-1, m-2, m-3]: return p[:4]
    return None
def fifth(b):
    # where the next rank (max-4) sits: 'tail' = next to the line's tail, 'head' = next to the line's head (parallel), 'other', 'none'
    c = cells(b); L = line_of_four(b)
    if L is None: return 'no line'
    m = max(c); t = m - 4; pos = [i for i in range(16) if c[i] == t]
    if not pos: return 'missing'
    inner = [i for i in range(16) if i not in L]
    tail_n = [j for j in nb(L[3]) if j not in L]; head_n = [j for j in nb(L[0]) if j not in L]
    if any(p in tail_n for p in pos): return 'tail (snake)'
    if any(p in head_n for p in pos): return 'head (parallel)'
    return 'other'
for name, gs, sel in (("lost, end", lost, lambda g: [g[-1]]), ("lost, sum 31744-32000", lost, lambda g: [b for b in g[0:-1:2] if 31744 <= tsum(b) < 32000]), ("won, sum 31744-32000", won, lambda g: [b for b in g[0:-1:2] if 31744 <= tsum(b) < 32000])):
    v = collections.Counter(fifth(b) for g in gs for b in sel(g)); n = sum(v.values())
    print(name, {k: f"{100*x/n:.1f}%" for k, x in v.most_common()})

def slide(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
def move(c, d):
    # d: 0 left, 1 right, 2 up, 3 down on the list of 16 exponents
    n = [0] * 16
    for r in range(4):
        idx = [r*4+k for k in range(4)] if d < 2 else [k*4+r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide([c[i] for i in idx])): n[i] = v
    return n
def legal(c): return [d for d in range(4) if move(c, d) != c]
def has_line(c):
    m = max(c)
    return any([c[p[i]] for i in range(4)] == [m, m-1, m-2, m-3] for p in SN)
stats = collections.Counter(); delay = []
for name, gs in (("lost", lost), ("won", won)):
    st = collections.Counter()
    for g in gs:
        bs = g[0:-1:2]; xs = g[1:-1:2]
        for t in range(len(xs)):
            cb, cx = cells(bs[t]), cells(xs[t])
            if has_line(cb) and not has_line(cx) and max(cx) == max(cb):
                L = legal(cb); keep = [d for d in L if has_line(move(cb, d))]
                st['forced' if not keep else 'chosen'] += 1
                if name == 'lost' and keep: delay.append(len(xs) - t)
    print(name, "moves that break the top line of four:", dict(st), "per game", round(sum(st.values()) / len(gs), 2))
print("lost: moves from a chosen break to the end of the game:", sorted(delay)[:40])

def big_pair(c, lo=8):
    # an adjacent pair of equal tiles of exponent >= lo (256 and up)
    return any(c[i] >= lo and c[j] == c[i] for i in range(16) for j in nb(i) if j > i)
for name, gs in (("lost", lost), ("won", won)):
    off = dec = 0
    for g in gs:
        bs = g[0:-1:2]; xs = g[1:-1:2]
        for t in range(len(xs)):
            cb, cx = cells(bs[t]), cells(xs[t])
            if big_pair(cb):
                off += 1
                if sum(1 << v for v in cx if v) == sum(1 << v for v in cb if v) and big_pair(cx): dec += 1
    print(name, f"boards with a merge of two tiles of 256 or more on offer: {off}; the move kept the pair unmerged: {dec} ({100*dec/max(off,1):.1f}%)")
# room: empty cells on the boards to move, in the last 100 moves of lost games against all late moves of won games
for name, gs, sel in (("lost, last 100 moves", lost, lambda g: g[0:-1:2][-100:]), ("won, sum 32000 to 32640", won, lambda g: [b for b in g[0:-1:2] if 32000 <= tsum(b) < 32640])):
    v = [cells(b).count(0) for g in gs for b in sel(g)]
    print(name, "mean empty cells", round(sum(v)/len(v), 2), "share with 0 or 1 empty", f"{100*sum(x <= 1 for x in v)/len(v):.1f}%")
