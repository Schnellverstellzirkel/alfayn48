#!/bin/bash
# dvwrun_oos.sh: the s3veto arm (window only, all choosers). dvrun_oos.sh (tech A 2026-11-26): the deathveto arm on the 16 out-of-sample bases (live conf, empty board, seeds 30010 to 30025,
# 500 games each; none of the 400 studied games), replayed from the base trace to 16384 and live after, with --srclog (code 13).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
D=/mnt/steamlibrary/g2048math/techA/win16/s3_oos; mkdir -p $D
for pass in 1 2 3; do for s in $(seq 30010 30025); do
  T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_$s
  [ -s $D/s${s}_0.out ] && continue
  env PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/win16/s3veto.conf bash runs/player.sh 500 $s $D/s${s}_0.part "" --first 0 --follow $T.tr:$T.out:16384 --srclog $D/s${s}_0.src > $D/s${s}_0.run 2>&1 && mv $D/s${s}_0.part $D/s${s}_0.out
  tail -1 $D/s${s}_0.run
done; done
