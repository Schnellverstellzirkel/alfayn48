#!/bin/bash
# techA/loss/free/fvt.sh DIR SEED: fv.sh with traces (luck --trace --tracex: b0 x0 b1 x1 ... per game, 0 between games), both arms.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO G2048_STEPCLEAR
T=/mnt/steamlibrary/g2048math/techA; D=$1; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_alt.bin) / 8 ))
for a in alt played; do bash runs/player.sh $G $2 $D/out_$a.out $D/pool_$a.bin --pafter --trace $D/tr_$a.tr --tracex > $D/out_$a.log 2>&1; done
echo "fvt done" >> $D/out_played.log
