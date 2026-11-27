#!/usr/bin/env python3
"""runs/leafpool.py TRACE BASEPOOL N OUT [SEED]: a restart pool for the trainer with the states a search looks at.
OUT = the boards of BASEPOOL (boards at the first 16384) followed by N boards made from boards of TRACE (the path
of the 3-ply player, `luck --trace`): one random legal move and a random spawn, and for half of them a second random
move and spawn. These are boards one or two moves off the played path, where a search puts its leaves. Boards with a
32768, dead boards and boards without a 16384 are skipped. Boards are sampled uniformly over the trace."""
import sys, struct, random
trace, base, N, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
random.seed(int(sys.argv[5]) if len(sys.argv) > 5 else 1)
data = open(trace, 'rb').read(); nw = len(data) // 8
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(cs):
    b = 0
    for i, e in enumerate(cs): b |= e << (4 * i)
    return b
def slide(line):
    t = [x for x in line if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
IDX = [[[4 * i + c for c in range(4)] for i in range(4)], [[4 * i + 3 - c for c in range(4)] for i in range(4)],
       [[4 * r + i for r in range(4)] for i in range(4)], [[4 * (3 - r) + i for r in range(4)] for i in range(4)]]
def move(cs, d):
    o = cs[:]
    for idx in IDX[d]:
        for j, v in zip(idx, slide([cs[j] for j in idx])): o[j] = v
    return o
AFTER = len(sys.argv) > 6 and sys.argv[6] == 'after'      # write afterstates (no last spawn): for G2048_POOLAFTER
def mv(cs):
    legal = [m for m in (move(cs, d) for d in range(4)) if m != cs]
    return random.choice(legal) if legal else None
def spawn(a):
    a = a[:]; emp = [i for i in range(16) if a[i] == 0]
    a[random.choice(emp)] = 1 if random.random() < 0.9 else 2
    return a
def step(cs, last=False):
    a = mv(cs)
    if a is None: return None
    return a if (last and AFTER) else spawn(a)
res = []; tries = 0; depth2 = 0
while len(res) < N:
    tries += 1
    w = struct.unpack_from('<Q', data, 8 * random.randrange(nw))[0]
    if w == 0: continue
    two = random.random() < 0.5
    cs = step(cells(w), last=not two)
    if cs is None: continue
    if two:
        cs = step(cs, last=True)
        if cs is None: continue
    if max(cs) != 14: continue
    if not AFTER and not any(move(cs, d) != cs for d in range(4)): continue
    res.append(pack(cs)); depth2 += two
b = open(base, 'rb').read()
with open(out, 'wb') as f:
    f.write(b); f.write(struct.pack('<%dQ' % N, *res))
sums = sorted(sum(1 << e for e in cells(x) if e) for x in res)
print('%s: %d base boards and %d leaf boards (%d two moves off), %d tries | tile sum of the leaf boards: 10%% %d, median %d, 90%% %d'
      % (out, len(b) // 8, N, depth2, tries, sums[N // 10], sums[N // 2], sums[9 * N // 10]))
