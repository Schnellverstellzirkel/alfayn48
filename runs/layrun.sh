#!/bin/bash
# runs/layrun.sh WEIGHTS G W NAME...: for each layout NAME of runs/layspec.py, the probability table of its one
# placement (a goal merge is worth 1 when the new tile touches its twin, the smallest chain tile, W otherwise, ready
# boards 1, every other exit 0), valued on the boards with one spawned tile. One line per layout in eval/lay.txt.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; W=$1; G=$2; PW=$3; shift 3
for N in "$@"; do S=runs/tbspec/lay_g${G}_$N.txt; P=$M/tb/lay_lay_g${G}_$N.pol
  L=$(target/release/tb solve "$S" "$W" 8x6 "$P" --prob $PW --probe $M/pools/lay_$N.bin | grep "^probe" | cut -c1-300)
  rm -f "$P"
  echo "G=$G W=$PW $N | $(sed -n 3p $S | cut -d' ' -f2) | $L" >> eval/lay.txt; tail -1 eval/lay.txt
done
