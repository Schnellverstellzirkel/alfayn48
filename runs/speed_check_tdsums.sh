#!/bin/bash
# runs/speed_check_tdsums.sh OLD NEW SHAPECHECK: tdlines before and after runs/speed_apply_tdsums.py (speed agent,
# 2026-11-18). One thread everywhere. Tables are learned here (stages by largest tile 32 and 128, by tile sum 600, 1500, 4000).
# 1. Without --sums: the same OUT bytes and --eval line.
# 2. With --sums: the same OUT bytes. NEW without --evalsums reads through the exact band reader and gives the --eval
#    line of OLD (the plain reading): the same games, so the same bits of every value that decided a move.
# 3. NEW with --evalsums: every value within the rounding of the plain reading (G2048_BANDCHECK=1), the same --eval
#    line with and without the comparison. Also with a larger shape in a stage by the tile sum.
# 4. shapecheck with --sums on the tables learned here: the trainer's band sums, the rails reader and the definition give
#    the same bits; the trainer's exact reading gives the bits of Net::v.
OLD=$1; NEW=$2; SC=$3; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
ev() { grep -a -o -- '--eval.*moves [0-9]*' $1; }
S5="--shapes lines,squares,L,T,S --stages 11,12,13"
$OLD $T/r1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/r1.log 2>&1; $NEW $T/n1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/n1.log 2>&1
same r1 n1 "1 no --sums: OUT bytes"; [ -n "$(ev $T/r1.log)" ] && [ "$(ev $T/r1.log)" = "$(ev $T/n1.log)" ] && echo "same   1 no --sums: the --eval line" || { echo "DIFF   1 --eval line"; bad=1; }
B="--shapes lines,squares,L,T,S --stages 5,7 --sums 600,1500,4000"
$OLD $T/r2 3000 6 $B --layout $T/lay.txt --eval 4 --ahead 2 > $T/r2.log 2>&1; $NEW $T/n2 3000 6 $B --eval 4 --ahead 2 > $T/n2.log 2>&1
same r2 n2 "2 --sums: OUT bytes"
[ -n "$(ev $T/r2.log)" ] && [ "$(ev $T/r2.log)" = "$(ev $T/n2.log)" ] && echo "same   2 --sums, the exact band reader of NEW gives the --eval line of the plain reading of OLD" || { echo "DIFF   2 --eval line: $(ev $T/r2.log | cut -c1-90) against $(ev $T/n2.log | cut -c1-90)"; bad=1; }
for X in "" "--big L5@3,P5@4"; do
  $NEW $T/n3 3000 6 $B $X --layout $T/lay2.txt --eval 4 --ahead 2 --evalsums > $T/n3.log 2>&1; G2048_BANDCHECK=1 $NEW $T/n4 3000 6 $B $X --eval 4 --ahead 2 --evalsums > $T/n4.log 2>&1
  if grep -q -a "panicked\|band sums:" $T/n4.log; then echo "DIFF   3 a band sum beyond the rounding of the plain reading ($X)"; grep -a "band sums:\|panicked" $T/n4.log | head -2 | cut -c1-200; bad=1
  elif [ -n "$(ev $T/n3.log)" ] && [ "$(ev $T/n3.log)" = "$(ev $T/n4.log)" ]; then echo "same   3 --sums --evalsums $X: every value within the rounding of the plain reading, the same --eval line with and without the comparison"; else echo "DIFF   3 --eval line ($X)"; bad=1; fi
  $SC $T/n3 lines,squares,L,T,S --stages 5,7 --sums 600,1500,4000 --layout $T/lay2.txt --boards 200000 > $T/sc 2>&1
  [ "$(tail -1 $T/sc)" = "ALL SAME" ] && echo "same   4 shapecheck on the table learned here $X" || { echo "DIFF   4 shapecheck $X"; tail -3 $T/sc | cut -c1-200; bad=1; }
done
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
