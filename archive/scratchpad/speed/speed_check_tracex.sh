#!/bin/bash
# runs/speed_check_tracex.sh REF NEW [GAMES]: luck before and after runs/speed_apply_tracex.py (speed agent, 2026-11-18).
# 1. With --trace alone the two binaries write the same --out and the same trace bytes.
# 2. With --trace --tracex the new binary writes the same --out, and its trace holds, game by game, b0 x0 b1 x1 ... b_last:
#    the boards are those of the plain trace, every x is a move of its board, every next board is x plus one new tile.
# The plain test of luck on late boards (lazy network, about 9 GB): run it through runs/qrun.sh speed 2 10.
REF=$1; NEW=$2; G=${3:-24}; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d)
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
A="$M/nets/j11_ema_f94.bin 8x6 $G 3 3 --pool $M/pools/f94_3ply_31744.bin --lazy"
$REF $A --out $T/r.out --trace $T/r.trace > /dev/null 2>&1; $NEW $A --out $T/n.out --trace $T/n.trace > /dev/null 2>&1; $NEW $A --out $T/x.out --trace $T/x.trace --tracex > /dev/null 2>&1
bad=0
cmp -s $T/r.out $T/n.out && cmp -s $T/r.trace $T/n.trace && echo "same   --trace alone: --out and trace bytes" || { echo "DIFF   --trace alone"; bad=1; }
cmp -s $T/r.out $T/x.out && echo "same   --tracex: --out bytes" || { echo "DIFF   --tracex: --out bytes"; bad=1; }
python3 - $T/r.trace $T/x.trace <<'PY' || bad=1
import sys, numpy as np
def games(f):
    raw = np.fromfile(f, dtype=np.uint64).tolist(); out = []; g = []
    for v in raw:
        if v == 0: out.append(g); g = []
        else: g.append(v)
    return out
def slide(row):
    c = [x for x in row if x]; o = []; i = 0
    while i < len(c):
        if i + 1 < len(c) and c[i] == c[i + 1]: o.append(c[i] + 1); i += 2
        else: o.append(c[i]); i += 1
    return o + [0] * (4 - len(o))
def moves(b):
    g = [[(b >> (4 * (4 * r + c))) & 15 for c in range(4)] for r in range(4)]; res = set()
    for d in range(4):
        h = [list(x) for x in (g if d < 2 else zip(*g))]
        h = [slide(x) if d % 2 == 0 else slide(x[::-1])[::-1] for x in h]
        h = h if d < 2 else [list(x) for x in zip(*h)]
        x = sum(h[r][c] << (4 * (4 * r + c)) for r in range(4) for c in range(4))
        if x != b: res.add(x)
    return res
P, X = games(sys.argv[1]), games(sys.argv[2]); ok = len(P) == len(X); nm = 0
for p, x in zip(P, X):
    if len(x) % 2 != 1 or x[0:-1:2] != p: ok = False; break
    for k in range(len(p)):
        b, a, nb = x[2 * k], x[2 * k + 1], x[2 * k + 2]; d = nb ^ a; nm += 1
        if a not in moves(b) or nb & a != a or d == 0 or (d & (d - 1) and bin(d).count('1') != 1) or (d.bit_length() - 1) % 4 > 1 or d >> (4 * ((d.bit_length() - 1) // 4)) not in (1, 2): ok = False; break
    if not ok: break
print(("same   --tracex: %d games, %d moves: boards as the plain trace, every afterstate a move of its board, every next board one new tile" % (len(X), nm)) if ok else "DIFF   --tracex: the trace is not b0 x0 b1 x1 ... b_last")
sys.exit(0 if ok else 1)
PY
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
