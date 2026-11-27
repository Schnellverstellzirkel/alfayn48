#!/bin/bash
# runs/speed_check_tdplaycut.sh OLD NEW [GAMES]: tdlines before and after runs/speed_apply_tdplaycut.py (speed agent,
# 2026-11-18). OLD has runs/speed_apply_tdplay.py only. One thread everywhere.
# 1. Without --playcut the two binaries write the same OUT bytes (--play 1, 2, 3, both targets, 1-ply learning).
# 2. --playcut 1e-30 cuts nothing: the bytes of no cut (the table of the move is used in another way, the values are the same).
# 3. With --playcut P every move is compared with the plain definition of the cut look-ahead (G2048_PLAYCHECK=1: no table
#    of the move, no shared reads): no difference on any move, and the same OUT bytes as without the comparison.
#    K = 2 with P = 0.012, 0.02, 0.05, 0.2; K = 3 with P = 0.02, 0.003; five shapes with stages, lines and squares.
OLD=$1; NEW=$2; G=${3:-4}; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
S5="--shapes lines,squares,L,T,S --stages 11,12,13"
$NEW $T/raw5 3000 7 $S5 --raw > /dev/null 2>&1; $NEW $T/raw2 3000 9 --squares --raw > /dev/null 2>&1
on() { n=$1; shift; $OLD $T/o "$@" > /dev/null 2>&1; $NEW $T/n "$@" > /dev/null 2>&1; same o n "$n: before and after, no cut: ${*:3}"; }
on a $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3
on b $G 12 $S5 --load $T/raw5 --play 2 --target td --restart 0.5
on c $G 13 $S5 --load $T/raw5 --play 1 --target search
on d 2 14 $S5 --load $T/raw5 --play 3 --target search
on e 300 15 $S5
$NEW $T/n $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3 > /dev/null 2>&1
$NEW $T/z $G 11 $S5 --load $T/raw5 --play 2 --target search --beta 0.3 --playcut 1e-30 > /dev/null 2>&1; same n z "f: --play 2 --playcut 1e-30 cuts nothing: the bytes of no cut"
$NEW $T/n 2 14 $S5 --load $T/raw5 --play 3 --target search > /dev/null 2>&1
$NEW $T/z 2 14 $S5 --load $T/raw5 --play 3 --target search --playcut 1e-30 > /dev/null 2>&1; same n z "g: --play 3 --playcut 1e-30 cuts nothing: the bytes of no cut"
cut() { n=$1; shift; $NEW $T/p "$@" > /dev/null 2>&1; G2048_PLAYCHECK=1 $NEW $T/c "$@" > $T/c.log 2>&1
  if grep -q -a "panicked\|its definition" $T/c.log; then echo "DIFF   $n: a move differs from the plain definition: ${*:3}"; bad=1; else same p c "$n: every move equal to the plain definition, same OUT bytes: ${*:3}"; fi; }
for P in 0.012 0.02 0.05 0.2; do cut h$P $G 21 $S5 --load $T/raw5 --play 2 --target search --playcut $P; done
cut i 2 22 $S5 --load $T/raw5 --play 2 --target td --restart 0.5 --playcut 0.05
cut j 1 23 $S5 --load $T/raw5 --play 3 --target search --playcut 0.02
cut k 1 24 $S5 --load $T/raw5 --play 3 --target search --playcut 0.003
cut l $G 25 --squares --load $T/raw2 --play 2 --target search --playcut 0.05
cut m 2 26 --squares --load $T/raw2 --play 3 --target td --playcut 0.01
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
