#!/bin/bash
# runs/speed_check_td.sh REF NEW [GAMES]: tdlines before and after runs/speed_apply_tdtiles.py, one thread (the trainer
# is reproducible with one thread only). Speed agent, 2026-11-18.
# 1. Without --tiles the two binaries write the same OUT bytes (1-ply and --ahead2, with squares, stages, --obj reach).
# 2. NEW --tiles 1 writes the same OUT bytes as REF --ahead2.
# Then the time of --tiles 1, 2 and 3 with one thread (information).
REF=$1; NEW=$2; G=${3:-300}; T=$(mktemp -d); bad=0; export RAYON_NUM_THREADS=1
same() { if cmp -s $T/$1 $T/$2; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
$REF $T/r1 $((G*10)) 5 --squares --stages 11,12,13 > /dev/null; $NEW $T/n1 $((G*10)) 5 --squares --stages 11,12,13 > /dev/null; same r1 n1 "1-ply, squares, stages: old and new without --tiles"
for V in "--squares --stages 11,12,13" "" "--squares" "--squares --stages 9,10 --obj reach" "--squares --stages 11,12,13 --restart 0.3"; do
  $REF $T/r2 $G 6 $V --ahead2 > /dev/null; $NEW $T/n2 $G 6 $V --ahead2 > /dev/null; $NEW $T/n3 $G 6 $V --tiles 1 > /dev/null
  same r2 n2 "--ahead2 ${V:-lines only}: old and new without --tiles"; same r2 n3 "--ahead2 ${V:-lines only}: old --ahead2 and new --tiles 1"; done
for N in 1 2 3; do n=$((G / (N * N * N * N))); [ $n -lt 4 ] && n=4
  s=$( { /usr/bin/time -f "%U" $NEW $T/t $n 7 --squares --stages 11,12,13 --tiles $N > $T/t.log; } 2>&1 | tail -1 ); mv=$(grep -o "moves [0-9]*" $T/t.log | tail -1)
  echo "info   --tiles $N: $n games in $s CPU s ($mv per game in the last report)"; done
s=$( { /usr/bin/time -f "%U" $REF $T/t $G 7 --squares --stages 11,12,13 --ahead2 > $T/t.log; } 2>&1 | tail -1 ); echo "info   old --ahead2: $G games in $s CPU s"
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
