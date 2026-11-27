# networks agent 2026-11-26: 2048 moves on u64 boards, nibble i = cell i = x + 4y; move 0 L, 1 R, 2 U, 3 D (names only)
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(c): return sum(v << (4 * i) for i, v in enumerate(c))
def slide(line):
    t = [v for v in line if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
LINES = {0: [[4 * y + x for x in range(4)] for y in range(4)], 1: [[4 * y + 3 - x for x in range(4)] for y in range(4)],
         2: [[4 * y + x for y in range(4)] for x in range(4)], 3: [[4 * (3 - y) + x for y in range(4)] for x in range(4)]}
def move(b, d):
    c = cells(b); o = c[:]
    for ln in LINES[d]:
        for i, v in zip(ln, slide([c[j] for j in ln])): o[i] = v
    return pack(o)
def afters(b): return {d: move(b, d) for d in range(4) if move(b, d) != b}
def empties(b): return [i for i in range(16) if (b >> (4 * i)) & 15 == 0]
def tsum(b): return sum(1 << v for v in cells(b) if v)
