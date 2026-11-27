#!/bin/bash
# runs/speed_check_stages32.sh RAILS SHAPECHECK LTAB5 [GAMES]: more than 16 stages in the readers (speed agent, 2026-11-18).
# LTAB5: a table of five shapes with four stages (--lshapes lines,squares,L,T,S --lstages 11,12,13).
# 1. shapecheck on tables of random numbers with 32 stages (--stages 11,12,13,14 --sums with 27 cuts) and with 24 stages
#    whose sums the boards of a game cross often: the rails reader, the trainer's band reader and the definition give
#    the same bits. DUMP=FILE adds real late boards.
# 2. A table with 28 stages is made here from LTAB5 (4 stages by largest tile, 24 by tile sum from 1000 to 24000, each
#    block changed). On it: shapecheck; the fast leaf = the general look-ahead (--nospec); the same bytes with 1, 2 and
#    4 threads and with --pcut.
R=$1; SC=$2; L5=$3; G=${4:-6}; T=$(mktemp -d); bad=0; B=lines,squares,L,T,S
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
S32=$(python3 -c "print(','.join(str(16384 + 600 * k) for k in range(1, 28)))"); S24=$(python3 -c "print(','.join(str(1000 * k) for k in range(1, 25)))"); S20=$(python3 -c "print(','.join(str(300 * k) for k in range(1, 22)))")
$SC random $B --stages 11,12,13,14 --sums $S32 --boards 200000 ${DUMP:+--dump $DUMP} > $T/s1 2>&1; [ "$(tail -1 $T/s1)" = "ALL SAME" ] && echo "same   1 shapecheck, random tables, 32 stages" || { echo "DIFF   1 shapecheck 32 stages"; tail -3 $T/s1 | cut -c1-200; bad=1; }
$SC random $B --stages 5,7 --sums $S20 --boards 300000 > $T/s2 2>&1; [ "$(tail -1 $T/s2)" = "ALL SAME" ] && echo "same   1 shapecheck, random tables, 24 stages with low sums" || { echo "DIFF   1 shapecheck 24 stages"; bad=1; }
python3 - $L5 $T/t28 <<'PY'
import sys, numpy as np
w = np.fromfile(sys.argv[1], dtype='<f4'); per = len(w) // 4; blocks = [w[k * per:(k + 1) * per] for k in range(4)]
for j in range(1, 25): blocks.append((blocks[3] * (1 + 0.01 * j) + 0.25 * j * np.sin(np.arange(per, dtype=np.float32))).astype('<f4'))
np.concatenate(blocks).astype('<f4').tofile(sys.argv[2])
PY
A="--v 31 --ltab $T/t28 --lshapes $B --lstages 11,12,13 --lsums $S24"
$SC $T/t28 $B --stages 11,12,13 --sums $S24 --boards 200000 > $T/s3 2>&1; [ "$(tail -1 $T/s3)" = "ALL SAME" ] && echo "same   2 shapecheck on the table with 28 stages" || { echo "DIFF   2 shapecheck 28 stages"; tail -3 $T/s3 | cut -c1-200; bad=1; }
run() { th=$1; out=$2; shift 2; RAYON_NUM_THREADS=$th $R "$@" 2> /dev/null > $T/$out; }
run 4 c $G 9 $A --ahead 3 --no4 2; run 4 d $G 9 $A --ahead 3 --no4 2 --nospec; same c d "2 the fast leaf and the general look-ahead, 28 stages: --ahead 3 --no4 2"
run 1 e $G 9 $A --ahead 3 --no4 2; run 2 f $G 9 $A --ahead 3 --no4 2; same c e "2 1 and 4 threads"; same c f "2 2 and 4 threads"
run 1 g $G 9 $A --ahead 5 --pcut 1e-2; run 4 h $G 9 $A --ahead 5 --pcut 1e-2; same g h "2 1 and 4 threads: --ahead 5 --pcut 1e-2"
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
