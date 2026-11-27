#!/bin/bash
# runs/speed_check_prunedtables.sh OLD_LUCK NEW_LUCK [GAMES]: the check of runs/speed_apply_prunedtables.py (speed agent,
# 2026-11-19). OLD_LUCK = luck built before the script, NEW_LUCK = luck built after it. Both play the same GAMES games
# (default 16) of the table-free network player from pools/leaf_f94_16384.bin, seed 3, under five search rules, on one
# thread and on two. Every --out file of NEW must be the same bytes as OLD's. Prints the CPU seconds of each pair; the
# times of one pair are taken one after the other, so they are comparable within a pair only when the machine is calm.
# About 6 GB of RAM (the network), 2 cores, 15 minutes:
#   runs/qrun.sh net 2 7 --membound -- runs/speed_check_prunedtables.sh target/release/luck_before target/release/luck
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
OLD=$1; NEW=$2; G=${3:-16}; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d); bad=0
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
one() { bin=$1; out=$2; th=$3; shift 3
  RAYON_NUM_THREADS=$th /usr/bin/time -f "%U" -o $T/time $bin $M/nets/j11_ema_f94.bin 8x6 $G 3 3 --pool $M/pools/leaf_f94_16384.bin --out $out "$@" > $T/log 2>&1 || { echo "FAILED: $bin $*"; tail -3 $T/log; bad=1; }
  tail -1 $T/time; }
pair() { name=$1; shift
  for th in 1 2; do a=$(one $OLD $T/a.out $th "$@"); b=$(one $NEW $T/b.out $th "$@")
    if [ -s $T/a.out ] && cmp -s $T/a.out $T/b.out; then echo "same   $name, $th thread(s): before $a s, after $b s of CPU"; else echo "DIFFERENT   $name, $th thread(s) ($T/a.out, $T/b.out)"; bad=1; cp $T/a.out $T/a_bad.out 2>/dev/null; cp $T/b.out $T/b_bad.out 2>/dev/null; fi; done; }
pair "the depth rule (5-ply at 0 to 2 empty cells, --cprob 0.2)" --plyempty 0:5,1:5,2:5 --cprob 0.2
pair "the depth rule with --fold" --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold
pair "4-ply at 0 to 3 empty cells, --cprob 0.05" --plyempty 0:4,1:4,2:4,3:4 --cprob 0.05
pair "6-ply at 0 or 1 empty cells, --cprob 0.3" --plyempty 0:6,1:6 --cprob 0.3
pair "no --cprob, 4-ply at 0 or 1 empty cells (tables unchanged)" --plyempty 0:4,1:4
pair "the plain 3-ply search (tables unchanged)"
if [ $bad = 0 ]; then echo "ALL SAME"; rm -r "$T"; else echo "FAILED (files in $T)"; fi; exit $bad
