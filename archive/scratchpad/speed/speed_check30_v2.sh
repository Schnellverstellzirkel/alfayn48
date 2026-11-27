#!/bin/bash
# runs/speed_check30.sh REF NEW [GAMES]: the two rails binaries must print the same bytes on version 30 (line scores)
# at every depth, with other weights of the line table, with --nospec, on version 31 (learned lines, with and
# without the squares, test tables made here), and then on the 23 configurations of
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
x = np.round(r.uniform(-300, 900, 131072), 3).astype('<f4'); x[:65536].tofile('$T/l1.ltab'); x.tofile('$T/l2.ltab')"
run m31 $G 17 --v 31 --ltab $T/l1.ltab --ahead 3 --no4 2
run n31 $G 18 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2
run o31 $G 19 --v 31 --ltab $T/l2.ltab --ahead 2
run p31 $((G/8+1)) 20 --v 31 --ltab $T/l2.ltab --ahead 4 --no4 2
run q31 $G 21 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 --nospec
$NEW $G 22 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 > $T/f.out 2>&1; $NEW $G 22 --v 31 --ltab $T/l2.ltab --ahead 3 --no4 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out; then echo "same   r31: the new binary with and without --nospec, version 31 with the squares"; else echo "DIFF   r31: the new binary with and without --nospec, version 31"; bad=1; fi
# the fast leaf against the general code inside the new binary
$NEW $G 16 --v 30 --ahead 3 --no4 2 > $T/f.out 2>&1; $NEW $G 16 --v 30 --ahead 3 --no4 2 --nospec > $T/g.out 2>&1
if cmp -s $T/f.out $T/g.out; then echo "same   l30: the new binary with and without --nospec"; else echo "DIFF   l30: the new binary with and without --nospec"; bad=1; fi
rm -rf "$T"
out=$("$(dirname "$(readlink -f "$0")")/speed_check.sh" $REF $NEW $G); echo "$out" | grep -v "^ALL SAME"; echo "$out" | tail -1 | grep -q "ALL SAME" || bad=1
[ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
