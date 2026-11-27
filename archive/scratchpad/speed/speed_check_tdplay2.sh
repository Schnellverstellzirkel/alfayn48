#!/bin/bash
# runs/speed_check_tdplay.sh REF NEW [GAMES]: tdlines before and after runs/speed_apply_tdplay.py (speed agent, 2026-11-18).
# One thread everywhere (the trainer is reproducible with one thread only). Tables are learned here first (1-ply).
# 1. Without --play the two binaries write the same OUT bytes and the same --eval line (1-ply learning with five shapes
#    and stages, --evalsums; --tiles 2 on lines and squares).
# 2. NEW --play K: the fast look-ahead and the trainer's own loop (--playplain) write the same OUT bytes, for K = 1, 2, 3,
#    both targets, five shapes with stages, three shapes, lines and squares.
#    Also with two rounds and --eval, with every band sum of the copy of the weights compared with the weights, and
#    without the copy.
# 3. For information: REF --play 2 against NEW --play 2 (REF keeps band sums across the learning steps, so its bytes differ),
#    and the CPU time of REF, NEW --playplain, NEW, NEW --playkeep 8.
REF=$1; NEW=$2; G=${3:-6}; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
S5="--shapes lines,squares,L,T,S --stages 11,12,13"
$REF $T/r1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/r1.log 2>&1; $NEW $T/n1 1500 5 $S5 --eval 3 --ahead 2 --evalsums > $T/n1.log 2>&1
same r1 n1 "1-ply learning, five shapes, four stages: OUT bytes"
[ "$(grep -a -o -- '--eval.*moves [0-9]*' $T/r1.log)" = "$(grep -a -o -- '--eval.*moves [0-9]*' $T/n1.log)" ] && echo "same   --eval 2 tiles ahead --evalsums: the line" || { echo "DIFF   --eval line"; bad=1; }
$REF $T/r2 60 6 --squares --tiles 2 > /dev/null 2>&1; $NEW $T/n2 60 6 --squares --tiles 2 > /dev/null 2>&1; same r2 n2 "--tiles 2, lines and squares: OUT bytes"
$NEW $T/raw5 3000 7 $S5 --raw > /dev/null 2>&1; $NEW $T/raw3 3000 8 --shapes lines,squares,L --raw > /dev/null 2>&1; $NEW $T/raw2 3000 9 --squares --raw > /dev/null 2>&1
pair() { n=$1; shift; $NEW $T/p "$@" --playplain > /dev/null 2>&1; $NEW $T/f "$@" > /dev/null 2>&1; same p f "$n: the trainer's loop and the fast look-ahead: ${*:3}"; }
pair a $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3
pair b $G 12 $S5 --load $T/raw5 --play 2 --target td --restart 0.5
pair c $((G*3)) 13 $S5 --load $T/raw5 --play 1 --target search
pair d $((G/3+1)) 14 $S5 --load $T/raw5 --play 3 --target search
pair e $G 15 --shapes lines,squares,L --load $T/raw3 --play 2 --target search
pair f $G 16 --squares --load $T/raw2 --play 2 --target td
pair g $G 18 $S5 --load $T/raw5 --play 2 --target search --restart 0.5 --rounds 2 --eval 2 --ahead 2 --evalsums
$NEW $T/f $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3 > /dev/null 2>&1
G2048_MIRRORCHECK=1 $NEW $T/m $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3 > $T/m.log 2>&1; same f m "h: every band sum of the copy of the weights compared with the weights (G2048_MIRRORCHECK=1): no difference, same OUT bytes"
G2048_NOMIRROR=1 $NEW $T/m $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3 > /dev/null 2>&1; same f m "i: without the copy of the weights (G2048_NOMIRROR=1): same OUT bytes"
A="$G 17 $S5 --load $T/raw5 --play 2 --target search --beta 0.3"
tm() { /usr/bin/time -f "%U" -o $T/time "$@" > /dev/null 2>&1; cat $T/time; }
t0=$(tm $REF $T/o $A); t1=$(tm $NEW $T/q $A --playplain); t2=$(tm $NEW $T/x $A); t3=$(tm $NEW $T/y $A --playkeep 8)
cmp -s $T/o $T/x && echo "info   REF --play 2 gives the bytes of NEW" || echo "info   REF --play 2 gives other bytes than NEW (REF keeps band sums across the learning steps)"
echo "info   CPU s for $G games at --play 2: REF $t0, NEW --playplain $t1, NEW $t2, NEW --playkeep 8 $t3"
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
