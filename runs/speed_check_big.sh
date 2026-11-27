#!/bin/bash
# runs/speed_check_big.sh RAILS SHAPECHECK TABLE [LAYOUT] [GAMES]: the rails reader on a table of the trainer with larger
# shapes in a stage (tdlines --big NAME@STAGE; layout eval/tdlines_layout_big.txt) (speed agent, 2026-11-18).
# TABLE: five shapes with --stages 11,12,13 and the larger shapes of the layout.
# 1. shapecheck: on 300,000 boards and more the reader (tables, band table) gives the bits of the definition written
#    from the layout, every leaf the bits of the plain leaf, and the trainer's own order of the additions (Net::v) is
#    within the rounding of f32.
# 2. rails: the fast leaf and the general look-ahead (--nospec) write the same bytes at 2 and 3 tiles ahead.
# 3. rails: the same bytes with 1, 2 and 4 threads, also with --pcut and with --lhand 13; --lhand 16 = no --lhand.
R=$1; SC=$2; TAB=$3; LAY=${4:-eval/tdlines_layout_big.txt}; G=${5:-6}; T=$(mktemp -d); bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
A="--v 31 --ltab $TAB --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout $LAY"
$SC $TAB lines,squares,L,T,S --stages 11,12,13 --layout $LAY --boards 300000 > $T/sc 2>&1; grep "values:\|against" $T/sc | cut -c1-230
if [ "$(tail -1 $T/sc)" = "ALL SAME" ]; then echo "same   1 shapecheck"; else echo "DIFF   1 shapecheck"; bad=1; fi
run() { th=$1; out=$2; shift 2; RAYON_NUM_THREADS=$th $R "$@" 2> /dev/null > $T/$out; }
run 4 a $G 9 $A --ahead 2; run 4 b $G 9 $A --ahead 2 --nospec; same a b "2 the fast leaf and the general look-ahead: --ahead 2"
run 4 c $G 9 $A --ahead 3 --no4 2; run 4 d $G 9 $A --ahead 3 --no4 2 --nospec; same c d "2 the fast leaf and the general look-ahead: --ahead 3 --no4 2"
run 1 e $G 9 $A --ahead 3 --no4 2; run 2 f $G 9 $A --ahead 3 --no4 2; same c e "3 1 and 4 threads: --ahead 3 --no4 2"; same c f "3 2 and 4 threads: --ahead 3 --no4 2"
run 1 g $G 9 $A --ahead 5 --pcut 1e-2; run 4 h $G 9 $A --ahead 5 --pcut 1e-2; same g h "3 1 and 4 threads: --ahead 5 --pcut 1e-2"
run 4 i $G 9 $A --ahead 3 --no4 2 --lhand 16; same c i "3 --lhand 16 = no --lhand: --ahead 3 --no4 2"
run 1 j $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13; run 4 k $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13; same j k "3 1 and 4 threads: --ahead 5 --pcut 1e-2 --lhand 13"
grep -a "mean length\|reach  8192\|reach 16384" $T/c | tr '\n' ' ' | cut -c1-200; echo
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
