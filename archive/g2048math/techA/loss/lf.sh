#!/bin/bash
# techA/loss/lf.sh DIR SEED (techniques agent A, 2026-11-24): live-player rollouts of every legal move of the boards in DIR
# (lfmake.py pools, --pafter: game g starts from afterstate g with spawn stream g, so the four pools are paired), then lfread.py.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO
D=$1; S=$2; T=/mnt/steamlibrary/g2048math/techA; export PLAYER_BIN=$T/luck_t3w PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_L.bin) / 8 ))
for m in L R U D; do [ -s $D/out_${m}_$S.out ] && [ $(wc -l < $D/out_${m}_$S.out) -ge $G ] && continue
  bash runs/player.sh $G $S $D/out_${m}_$S.out $D/pool_$m.bin --pafter > /dev/null 2>&1; echo "$m: $(grep -o '[0-9.]* s per game per core' $D/out_${m}_$S.log)"; done
python3 $T/loss/lfread.py $D $S
