#!/bin/bash
# runs/speed_check_lhand.sh OLD NEW LTAB5 LTAB2 [GAMES]: rails before and after runs/speed_apply_lhand.py (speed agent, 2026-11-18).
# LTAB5: a table of five shapes with four stages (--lshapes lines,squares,L,T,S --lstages 11,12,13); LTAB2: a table of
# lines and squares with four stages (--lstages 11,12,13).
# 1. Without --lhand the two binaries write the same bytes (version 30, both readers, with and without --pcut).
# 2. --lhand 0: the output of --v 30 with the same options (the line "rails v31" reads "rails v30"; nothing else differs).
# 3. --lhand 16: the bytes of the learned tables without --lhand.
# 4. --lhand 11, 12, 13: the same bytes with 1, 2 and 4 threads; and they differ from both pure players (the switch is used).
OLD=$1; NEW=$2; L5=$3; L2=$4; G=${5:-6}; T=$(mktemp -d); bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
R5="--v 31 --ltab $L5 --lshapes lines,squares,L,T,S --lstages 11,12,13"; R2="--v 31 --ltab $L2 --lstages 11,12,13"
run() { th=$1; out=$2; bin=$3; shift 3; RAYON_NUM_THREADS=$th $bin "$@" 2> /dev/null | sed "s/rails v3[01]/rails v/" > $T/$out; }
k=0
for A in "--ahead 2" "--ahead 3 --no4 2" "--ahead 5 --pcut 1e-2"; do k=$((k + 1))
  run 4 a $OLD $G 9 --v 30 $A; run 4 b $NEW $G 9 --v 30 $A; same a b "1.$k version 30, before and after: $A"
  run 4 c $OLD $G 9 $R5 $A; run 4 d $NEW $G 9 $R5 $A; same c d "1.$k five shapes, before and after: $A"
  run 4 e $OLD $G 9 $R2 $A; run 4 f $NEW $G 9 $R2 $A; same e f "1.$k lines and squares, before and after: $A"
  run 4 g $NEW $G 9 $R5 $A --lhand 0; same b g "2.$k five shapes --lhand 0 = version 30: $A"
  run 4 g $NEW $G 9 $R2 $A --lhand 0; same b g "2.$k lines and squares --lhand 0 = version 30: $A"
  run 4 g $NEW $G 9 $R5 $A --lhand 16; same d g "3.$k five shapes --lhand 16 = the learned tables: $A"
  run 4 g $NEW $G 9 $R2 $A --lhand 16; same f g "3.$k lines and squares --lhand 16 = the learned tables: $A"
  for E in 11 13; do run 1 h $NEW $G 9 $R5 $A --lhand $E; run 2 i $NEW $G 9 $R5 $A --lhand $E; run 4 j $NEW $G 9 $R5 $A --lhand $E
    same h i "4.$k five shapes --lhand $E, 1 and 2 threads: $A"; same h j "4.$k five shapes --lhand $E, 1 and 4 threads: $A"
    if cmp -s $T/h $T/b || cmp -s $T/h $T/d; then echo "DIFF   4.$k five shapes --lhand $E plays as one of the pure players: $A"; bad=1; else echo "same   4.$k five shapes --lhand $E differs from both pure players: $A"; fi; done
done
run 2 h $NEW $G 9 $R2 --ahead 3 --no4 2 --lhand 12; run 4 j $NEW $G 9 $R2 --ahead 3 --no4 2 --lhand 12; same h j "4.4 lines and squares --lhand 12, 2 and 4 threads: --ahead 3 --no4 2"
run 4 h $NEW $G 9 $R5 --ahead 3 --no4 2 --nospec --lhand 13; run 4 j $NEW $G 9 $R5 --ahead 3 --no4 2 --lhand 13; same h j "4.5 five shapes --lhand 13 with and without --nospec: --ahead 3 --no4 2"
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
