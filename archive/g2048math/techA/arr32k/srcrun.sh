#!/bin/bash
# srcrun.sh (tech A 2026-11-26): the 12,000 base games (live conf a81d905e0877, empty board, seeds 1 to 3) replayed to 30720
# from their traces (--follow) and played live from 30720 with --srclog: who chose every move from 30720 on.
# The out files must equal the base out files (same games): checked after.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
D=/mnt/steamlibrary/g2048math/techA/arr32k/src
for s in ${SEEDS:-1 2 3}; do for f in 0 1000 2000 3000; do
  [ -s $D/s${s}_$f.src ] && continue
  bash runs/player.sh 1000 $s $D/s${s}_$f.out "" --first $f --follow ${T}_$s.tr:${T}_$s.out:30720 --srclog $D/s${s}_$f.src | tail -2
done; done
