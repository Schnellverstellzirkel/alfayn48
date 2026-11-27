#!/bin/bash
# runs/speed_check_lsums.sh OLD NEW SHAPECHECK LTAB5 [GAMES]: rails before and after runs/speed_apply_lsums.py, and the
# stages by the tile sum in both readers (speed agent, 2026-11-18).
# LTAB5: a table of five shapes with four stages (--lshapes lines,squares,L,T,S --lstages 11,12,13).
# 1. Without --lsums the two binaries write the same bytes (version 30, five shapes, --pcut, --lhand).
# 2. shapecheck with --sums on tables of random numbers: the rails reader, the trainer's band reader and the definition
#    give the same bits (8 stages as --lstages 11,12,13,14 --lsums 24576,28672,30720 on late boards; low sums that the
#    boards of a game cross often).
# 3. A table with three more stages by the tile sum (3000, 6000, 10000) is made here from LTAB5 (the last block three
#    more times, each changed). On it: shapecheck; the fast leaf = the general look-ahead (--nospec); the same bytes
#    with 1, 2 and 4 threads, with --pcut and with --lhand 12; and the play differs from the play without --lsums.
OLD=$1; NEW=$2; SC=$3; L5=$4; G=${5:-6}; T=$(mktemp -d); bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
B=lines,squares,L,T,S; R5="--v 31 --ltab $L5 --lshapes $B --lstages 11,12,13"
run() { th=$1; out=$2; bin=$3; shift 3; RAYON_NUM_THREADS=$th $bin "$@" 2> /dev/null > $T/$out; }
k=0
for A in "--v 30 --ahead 2" "$R5 --ahead 3 --no4 2" "$R5 --ahead 5 --pcut 1e-2" "$R5 --ahead 3 --no4 2 --lhand 12"; do k=$((k + 1))
  run 4 a $OLD $G 9 $A; run 4 b $NEW $G 9 $A; same a b "1.$k before and after, no --lsums: $A"; done
$SC random $B --stages 11,12,13,14 --sums 24576,28672,30720 --boards 200000 ${DUMP:+--dump $DUMP} > $T/s1 2>&1; [ "$(tail -1 $T/s1)" = "ALL SAME" ] && echo "same   2.1 shapecheck, random tables, --stages 11,12,13,14 --sums 24576,28672,30720" || { echo "DIFF   2.1 shapecheck"; tail -3 $T/s1 | cut -c1-200; bad=1; }
$SC random $B --stages 5,7 --sums 300,1000,3000,9000 --boards 300000 > $T/s2 2>&1; [ "$(tail -1 $T/s2)" = "ALL SAME" ] && echo "same   2.2 shapecheck, random tables, --stages 5,7 --sums 300,1000,3000,9000" || { echo "DIFF   2.2 shapecheck"; bad=1; }
python3 - $L5 $T/t7 <<'PY'
import sys, numpy as np
w = np.fromfile(sys.argv[1], dtype='<f4'); per = len(w) // 4; blocks = [w[k * per:(k + 1) * per] for k in range(4)]
for j in (1, 2, 3): blocks.append((blocks[3] * (1 + 0.03 * j) + 0.25 * j * np.sin(np.arange(per, dtype=np.float32))).astype('<f4'))
np.concatenate(blocks).astype('<f4').tofile(sys.argv[2])
PY
S7="--v 31 --ltab $T/t7 --lshapes $B --lstages 11,12,13 --lsums 3000,6000,10000"
$SC $T/t7 $B --stages 11,12,13 --sums 3000,6000,10000 --boards 200000 > $T/s3 2>&1; [ "$(tail -1 $T/s3)" = "ALL SAME" ] && echo "same   3 shapecheck on the table with stages by the tile sum" || { echo "DIFF   3 shapecheck"; tail -3 $T/s3 | cut -c1-200; bad=1; }
run 4 c $NEW $G 9 $S7 --ahead 2; run 4 d $NEW $G 9 $S7 --ahead 2 --nospec; same c d "3 the fast leaf and the general look-ahead: --ahead 2"
run 4 e $NEW $G 9 $S7 --ahead 3 --no4 2; run 4 f $NEW $G 9 $S7 --ahead 3 --no4 2 --nospec; same e f "3 the fast leaf and the general look-ahead: --ahead 3 --no4 2"
run 1 g $NEW $G 9 $S7 --ahead 3 --no4 2; run 2 h $NEW $G 9 $S7 --ahead 3 --no4 2; same e g "3 1 and 4 threads: --ahead 3 --no4 2"; same e h "3 2 and 4 threads: --ahead 3 --no4 2"
run 1 i $NEW $G 9 $S7 --ahead 5 --pcut 1e-2; run 4 j $NEW $G 9 $S7 --ahead 5 --pcut 1e-2; same i j "3 1 and 4 threads: --ahead 5 --pcut 1e-2"
run 1 l $NEW $G 9 $S7 --ahead 3 --no4 2 --lhand 12; run 4 m $NEW $G 9 $S7 --ahead 3 --no4 2 --lhand 12; same l m "3 1 and 4 threads: --ahead 3 --no4 2 --lhand 12"
run 4 n $NEW $G 9 $R5 --ahead 3 --no4 2; if cmp -s $T/e $T/n; then echo "DIFF   3 the play with --lsums is the play without: the stages by the tile sum are not read"; bad=1; else echo "same   3 the play with --lsums differs from the play without"; fi
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
