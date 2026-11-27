#!/bin/bash
# runs/speed_check_lshapes.sh RAILS SHAPECHECK [GAMES]: the reader of rails --lshapes (runs/speed_apply_lshapes.py,
# src/fastline.rs `Shapes`). Speed agent, 2026-11-18. RAILS: the rails binary with the script applied. SHAPECHECK: the
# binary of src/bin/shapecheck.rs. Run from the crate directory (the layout is read from eval/tdlines_layout.txt).
# Test tables are made here (random numbers; with stages at small tiles too, so that boards change stage inside a leaf).
# 1. shapecheck: on 100,000 boards per table the value of the rails reader (from the tables, and through its table of
#    band sums) is the f32 of the trainer's band sums (src/fasttd.rs Bands::v_sums) bit for bit, and its leaf is the
#    plain leaf.
# 2. rails with and without --nospec (the fast leaf against the general look-ahead on the same value): the same bytes.
R=$1; C=$2; G=${3:-12}; T=$(mktemp -d); bad=0
python3 -c "
import numpy as np; r = np.random.default_rng(11)
for name, n in (('t1', 1), ('t2', 2), ('t3', 3), ('t5', 5), ('t5s', 20), ('t3s', 12)): np.round(r.uniform(-300, 900, n * 65536), 3).astype('<f4').tofile('$T/' + name)"
chk() { o=$($C "$@" --boards 100000 2>&1 | tail -2); if echo "$o" | tail -1 | grep -q "ALL SAME"; then echo "same   values and leaves, 100,000 boards: ${*:2}"; else echo "DIFF   ${*:2}"; echo "$o" | cut -c1-200; bad=1; fi; }
chk $T/t1 lines; chk $T/t2 lines,squares; chk $T/t3 lines,squares,L; chk $T/t3 lines,T,S; chk $T/t5 lines,squares,L,T,S
chk $T/t5s lines,squares,L,T,S --stages 11,12,13; chk $T/t5s lines,squares,L,T,S --stages 3,5,7; chk $T/t3s lines,squares,L --stages 2,4,6
run() { n=$1; shift; $R "$@" > $T/f.out 2>&1; $R "$@" --nospec > $T/g.out 2>&1
  if cmp -s $T/f.out $T/g.out && ! grep -q panicked $T/f.out; then echo "same   $n: the fast leaf and the general look-ahead: ${*:3}"; else echo "DIFF   $n: ${*:3}"; bad=1; fi; }
run a $G 41 --v 31 --ltab $T/t5 --lshapes lines,squares,L,T,S --ahead 3 --no4 2
run b $G 42 --v 31 --ltab $T/t5s --lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead 3 --no4 2
run c $G 43 --v 31 --ltab $T/t5s --lshapes lines,squares,L,T,S --lstages 3,5,7 --ahead 3
run d $G 44 --v 31 --ltab $T/t3 --lshapes lines,squares,L --ahead 2
run e $G 45 --v 31 --ltab $T/t3s --lshapes lines,squares,L --lstages 2,4,6 --ahead 4 --no4 2
run f $G 46 --v 31 --ltab $T/t2 --lshapes lines,squares --ahead 3 --no4 2
run g $G 47 --v 31 --ltab $T/t1 --lshapes lines --ahead 3 --no4 2
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
