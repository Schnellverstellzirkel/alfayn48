#!/bin/bash
# tgrun.sh (tech A 2026-11-26): the tailguard arm on the own16384 pool, seed 2 (5,930 games, not used by any tech A study), chunks of
# 1,000 with --first, read against the cached live-conf base traces/reread/own16384_2/base.out (luckpair, fires, byte check).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
D=/mnt/steamlibrary/g2048math/techA/free11/tg_own2; mkdir -p $D; P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
for pass in 1 2 3; do for f in 0 1000 2000 3000 4000 5000; do
  n=1000; [ $f = 5000 ] && n=930
  [ -s $D/s2_$f.out ] && continue
  env PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/free11/tailguard.conf bash runs/player.sh $n 2 $D/s2_$f.part $P --first $f --srclog $D/s2_$f.src > $D/s2_$f.run 2>&1 && mv $D/s2_$f.part $D/s2_$f.out
  tail -1 $D/s2_$f.run
done; done
