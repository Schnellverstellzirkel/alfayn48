#!/bin/bash
# evrun.sh (tech A 2026-11-26): the envum arm on base games, replayed from the base trace to 30720 and live after, with --srclog
# (code 12 = a veto of the envelope's move). Games without a veto must equal the base bytes. Read with skread.py ${OUTD:-ev_on} (code 12).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
D=/mnt/steamlibrary/g2048math/techA/arr32k/${OUTD:-ev_on}; mkdir -p $D
for s in ${SEEDS:-1}; do for f in ${FIRSTS:-0 1000 2000 3000}; do
  [ -s $D/s${s}_$f.out ] && continue
  env PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/arr32k/${CONFN:-envum}.conf bash runs/player.sh 1000 $s $D/s${s}_$f.part "" --first $f --follow ${T}_$s.tr:${T}_$s.out:30720 --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 && mv $D/s${s}_$f.part $D/s${s}_$f.out
  tail -1 $D/s${s}_$f.run
done; done
