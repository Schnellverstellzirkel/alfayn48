#!/bin/bash
# runs/speed_check_tdbig.sh REF NEW SHAPECHECK [TABLE LAYOUT]: tdlines before and after runs/speed_apply_tdbig.py, and the
# trainer's band reader with larger shapes against rails (speed agent, 2026-11-18). One thread everywhere.
# 1. Without --big: the same OUT bytes and --eval line (1-ply learning, five shapes with stages, --evalsums).
# 2. With --big (shapes of 5 and 6 cells in two stages, tables learned here): the same OUT bytes; without --evalsums the
#    same --eval line (the plain reading on both sides).
# 3. With --big and --evalsums: every value of the evaluation is compared with the plain reading (G2048_BANDCHECK=1) and
#    stays within 2e-6 of the size of its terms; the --eval line is the same with and without the comparison.
# 4. shapecheck on the table learned here with its own layout, and on TABLE with LAYOUT if given: the trainer's band sums,
#    the rails reader and the definition give the same bits; the trainer's exact reading gives the bits of Net::v.
REF=$1; NEW=$2; SC=$3; TAB=$4; LAY=${5:-eval/tdlines_layout_big.txt}; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
ev() { grep -a -o -- '--eval.*moves [0-9]*' $1; }
S5="--shapes lines,squares,L,T,S --stages 11,12,13"
$REF $T/r1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/r1.log 2>&1; $NEW $T/n1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/n1.log 2>&1
same r1 n1 "1 no --big, 1-ply learning, five shapes, four stages: OUT bytes"
[ -n "$(ev $T/r1.log)" ] && [ "$(ev $T/r1.log)" = "$(ev $T/n1.log)" ] && echo "same   1 no --big, --eval 2 tiles ahead --evalsums: the line" || { echo "DIFF   1 --eval line"; bad=1; }
B="--shapes lines,squares,L,T,S --stages 5,7,9 --big L5@3,P5@3,C5@2,N5@3,R6@3"
$REF $T/r2 3000 6 $B --layout $T/lay.txt --eval 3 --ahead 2 > $T/r2.log 2>&1; $NEW $T/n2 3000 6 $B --eval 3 --ahead 2 > $T/n2.log 2>&1
same r2 n2 "2 --big with shapes of 5 and 6 cells in two stages, 1-ply learning: OUT bytes"
[ -n "$(ev $T/r2.log)" ] && [ "$(ev $T/r2.log)" = "$(ev $T/n2.log)" ] && echo "same   2 --big without --evalsums, --eval 2 tiles ahead: the line (plain reading)" || { echo "DIFF   2 --eval line"; bad=1; }
$NEW $T/n3 3000 6 $B --eval 3 --ahead 2 --evalsums > $T/n3.log 2>&1; G2048_BANDCHECK=1 $NEW $T/n4 3000 6 $B --eval 3 --ahead 2 --evalsums > $T/n4.log 2>&1
if grep -q -a "panicked\|band sums:" $T/n4.log; then echo "DIFF   3 a band sum beyond the rounding of the plain reading"; grep -a "band sums:" $T/n4.log | head -2 | cut -c1-200; bad=1
elif [ -n "$(ev $T/n3.log)" ] && [ "$(ev $T/n3.log)" = "$(ev $T/n4.log)" ]; then echo "same   3 --big --evalsums: every value within the rounding of the plain reading, the same --eval line with and without the comparison"; else echo "DIFF   3 --eval line"; bad=1; fi
echo "info   --eval lines: plain $(ev $T/n2.log | cut -c1-110)"; echo "info   --eval lines: band sums $(ev $T/n3.log | cut -c1-110)"
$SC $T/n3 lines,squares,L,T,S --stages 5,7,9 --layout $T/lay.txt --boards 200000 > $T/sc1 2>&1; grep "values:\|against\|trainer's band reader" $T/sc1 | cut -c1-200
[ "$(tail -1 $T/sc1)" = "ALL SAME" ] && echo "same   4 shapecheck on the table learned here (shapes of 5 and 6 cells, two stages)" || { echo "DIFF   4 shapecheck on the table learned here"; tail -3 $T/sc1 | cut -c1-200; bad=1; }
if [ -n "$TAB" ]; then $SC $TAB lines,squares,L,T,S --stages 11,12,13 --layout $LAY --boards 200000 > $T/sc2 2>&1
  [ "$(tail -1 $T/sc2)" = "ALL SAME" ] && echo "same   4 shapecheck on $TAB" || { echo "DIFF   4 shapecheck on $TAB"; bad=1; }; fi
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
