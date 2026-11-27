#!/bin/bash
# runs/speed_check30.sh REF NEW [GAMES]: the two rails binaries must print the same bytes on version 30 (line scores)
# at every depth, with other weights of the line table, with --nospec, on version 31 (learned lines, with and
# without the squares, with stages, test tables made here), and then on the 23 configurations of
# runs/speed_check.sh (speed agent, 2026-11-18, for runs/speed_apply_v30.py). Prints "ALL SAME" or "DIFFERENT" at the end.
REF=$1; NEW=$2; G=${3:-24}; T=$(mktemp -d); bad=0
run() { n=$1; shift; $REF "$@" > $T/r.out 2>&1; $NEW "$@" > $T/n.out 2>&1
  if cmp -s $T/r.out $T/n.out; then echo "same   $n: $*"
  elif [ "$(sort $T/r.out | md5sum)" = "$(sort $T/n.out | md5sum)" ]; then echo "same lines, other order (prints inside the parallel loop)   $n: $*"
  else echo "DIFF   $n: $*"; bad=1; fi; }
run a30 $G 9 --v 30 --ahead 3 --no4 2
run b30 $((G/4+1)) 5 --v 30 --ahead 3
run c30 $G 6 --v 30 --ahead 2
run d30 $G 7 --v 30 --ahead 1
run e30 $((G/8+1)) 8 --v 30 --ahead 4 --no4 2
run f30 $G 10 --v 30 --ahead 2 --mempty 300 --mmerge 500 --mmono 30 --msum 9 --mpow 3 --mspow 3 --mlost 0
run g30 $G 11 --v 30 --ahead 3 --no4 2 --when 6
run h30 $((G/2+1)) 12 --v 30 --ahead 3 --no4 2 --nospec
run i30 $G 13 --v 30 --ahead 2 --no4 1
run j30 $((G/24+1)) 14 --v 30 --ahead 5 --no4 2
run k30 $G 15 --v 30 --ahead 3 --no4 3 --mlost 1000 --mmono 0
# version 31: learned lines alone (65,536 numbers) and with the squares (131,072 numbers), from test tables made here
python3 -c "
import numpy as np; r = np.random.default_rng(7)
x = np.round(r.uniform(-300, 900, 131072), 3).astype('<f4'); x[:65536].tofile('$T/l1.ltab'); x.tofile('$T/l2.ltab')
np.round(r.uniform(-300, 900, 4 * 131072), 3).astype('<f4').tofile('$T/l4.ltab')
# four stages that play long games: the line table of version 30 plus noise per stage, small random squares
def line(row):
    c = [(row >> (4 * i)) & 15 for i in range(4)]; s = 0.0; empty = 0; merges = 0.0; prev = 0; counter = 0.0
    for e in c:
        s += float(e) ** 3.5
        if e == 0: empty += 1
        else:
            if prev == e: counter += 1
            elif counter > 0: merges += 1 + counter; counter = 0
            prev = e
    if counter > 0: merges += 1 + counter
    ml = mr = 0.0
    for i in range(1, 4):
        a, b = float(c[i - 1]) ** 4, float(c[i]) ** 4
        if c[i - 1] > c[i]: ml += a - b
        else: mr += b - a
    return 200000 + 270 * empty + 700 * merges - 47 * min(ml, mr) - 11 * s
t = np.array([line(i) for i in range(65536)])
np.concatenate([np.concatenate([t + r.uniform(-30, 30, 65536), r.uniform(-40, 40, 65536)]) for k in range(4)]).astype('<f4').tofile('$T/k4.ltab')"
run m31 $G 17 --v 31 --ltab $T/l1.ltab --ahead 3 --no4 2
run n31 $G 18 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2
run o31 $G 19 --v 31 --ltab $T/l2.ltab --ahead 2
run p31 $((G/8+1)) 20 --v 31 --ltab $T/l2.ltab --ahead 4 --no4 2
run q31 $G 21 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 --nospec
$NEW $G 22 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 > $T/f.out 2>&1; $NEW $G 22 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out; then echo "same   r31: the new binary with and without --nospec, version 31 with the squares"; else echo "DIFF   r31: the new binary with and without --nospec, version 31"; bad=1; fi
# version 31 with stages: random tables (short games, stages at small tiles so that boards change stage inside a leaf),
# and tables that play long games with the stages of the learned tables
run s31 $G 23 --v 31 --ltab $T/l4.ltab --lstages 11,12,13 --ahead 3 --no4 2
run t31 $G 24 --v 31 --ltab $T/l4.ltab --lstages 3,5,7 --ahead 3 --no4 2
run u31 $G 25 --v 31 --ltab $T/l4.ltab --lstages 2,4,6 --ahead 2
run v31 $G 26 --v 31 --ltab $T/l4.ltab --lstages 4,5,6 --ahead 3
run w31 $((G/2+1)) 27 --v 31 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 3 --no4 2
run x31 $((G/2+1)) 28 --v 31 --ltab $T/k4.ltab --lstages 6,8,10 --ahead 2
run y31 $((G/8+1)) 29 --v 31 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 4 --no4 2
$NEW $((G/2+1)) 30 --v 31 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 3 --no4 2 > $T/f.out 2>&1; $NEW $((G/2+1)) 30 --v 31 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 3 --no4 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out; then echo "same   z31: the new binary with and without --nospec, version 31 with stages"; else echo "DIFF   z31: the new binary with and without --nospec, version 31 with stages"; bad=1; fi
G2048_LT32=1 $NEW $((G/2+1)) 30 --v 31 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 3 --no4 2 > $T/h.out 2>&1
if cmp -s $T/f.out $T/h.out; then echo "same   z32: the new binary with the tables kept as f32 (G2048_LT32=1)"; else echo "DIFF   z32: the new binary with the tables kept as f32 (G2048_LT32=1)"; bad=1; fi
# version 30 with a table file that holds several stages (rails reads its first 65,536 numbers): the fast leaf of
# 2026-11-18 03:52 stopped on it, so the new binary is compared with its own general code
$NEW $G 31 --v 30 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 2 > $T/f.out 2>&1; $NEW $G 31 --v 30 --ltab $T/k4.ltab --lstages 9,10,11 --ahead 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out && ! grep -q panicked $T/f.out; then echo "same   z30: the new binary with and without --nospec, version 30 with a staged table file"; else echo "DIFF   z30: the new binary with and without --nospec, version 30 with a staged table file"; bad=1; fi
# the fast leaf against the general code inside the new binary
$NEW $G 16 --v 30 --ahead 3 --no4 2 > $T/f.out 2>&1; $NEW $G 16 --v 30 --ahead 3 --no4 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out; then echo "same   l30: the new binary with and without --nospec"; else echo "DIFF   l30: the new binary with and without --nospec"; bad=1; fi
rm -rf "$T"
out=$("$(dirname "$(readlink -f "$0")")/speed_check.sh" $REF $NEW $G); echo "$out" | grep -v "^ALL SAME"; echo "$out" | tail -1 | grep -q "ALL SAME" || bad=1
[ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
