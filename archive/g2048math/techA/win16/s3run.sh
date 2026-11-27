#!/bin/bash
# dvwrun.sh: the s3veto arm on seed 1 (check). dvrun.sh (tech A 2026-11-26): the deathveto arm on base games, replayed from the base trace to 16384 and live after, with --srclog
# (code 13 = a fire). Games without a fire must equal the base bytes. Read: arr32k/evread.py-style with code 13 (dvread.py).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
D=/mnt/steamlibrary/g2048math/techA/win16/s3_on; mkdir -p $D
for pass in 1 2 3; do for s in ${SEEDS:-1}; do for f in ${FIRSTS:-0 1000 2000 3000}; do
  [ -s $D/s${s}_$f.out ] && continue
  env PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/win16/s3veto.conf bash runs/player.sh 1000 $s $D/s${s}_$f.part "" --first $f --follow ${T}_$s.tr:${T}_$s.out:16384 --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 && mv $D/s${s}_$f.part $D/s${s}_$f.out
  tail -1 $D/s${s}_$f.run
done; done; done
