#!/bin/bash
# skcheck.sh (tech A 2026-11-26): the slotkeep arm on base games, replayed from the base trace to 31744 and live after, with
# --srclog (code 11 = a slotkeep fire). Games without a fire must equal the base bytes. CONF=off runs luck_sk without the gate.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
T=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000
C=${CONF:-on}; CF=/mnt/steamlibrary/g2048math/techA/arr32k/slotkeep.conf; [ $C = off ] && CF=/mnt/steamlibrary/g2048math/techA/arr32k/slotkeep_off.conf
D=/mnt/steamlibrary/g2048math/techA/arr32k/sk_$C; mkdir -p $D
for s in ${SEEDS:-1}; do for f in ${FIRSTS:-0}; do
  [ -s $D/s${s}_$f.out ] && continue
  env PLAYER_CONF=$CF bash runs/player.sh ${N:-1000} $s $D/s${s}_$f.part "" --first $f --follow ${T}_$s.tr:${T}_$s.out:31744 --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 && mv $D/s${s}_$f.part $D/s${s}_$f.out
  tail -1 $D/s${s}_$f.run
done; done
