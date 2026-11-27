#!/bin/bash
# own16run.sh CONF DIR (tech A 2026-11-26): an arm on the own16384 pool (16384 arrival boards), seeds 1 and 3, 5,930 games each, in
# chunks of 1,000 (luck --first), with --srclog; read against the cached live-conf bases c_a81d905e0877_own16384_5930_{1,3} with
# runs/luckpair.py and W/dvfires.py. Three passes: a chunk lost to a full card runs again.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
C=$1; D=$2; mkdir -p $D; P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
for pass in 1 2 3; do for s in 1 3; do for f in 0 1000 2000 3000 4000 5000; do
  n=1000; [ $f = 5000 ] && n=930
  [ -s $D/s${s}_$f.out ] && continue
  env PLAYER_CONF=$C bash runs/player.sh $n $s $D/s${s}_$f.part $P --first $f --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 && mv $D/s${s}_$f.part $D/s${s}_$f.out
  tail -1 $D/s${s}_$f.run
done; done; done
