#!/bin/bash
# techA/loss/free/vt.sh DIR SEED: live win rate of each afterstate in DIR/pool.bin (K copies each, board-major), flight conf.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO G2048_STEPCLEAR
T=/mnt/steamlibrary/g2048math/techA; D=$1; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool.bin) / 8 ))
bash runs/player.sh $G $2 $D/out.out $D/pool.bin --pafter > $D/out.log 2>&1
echo "vt done" >> $D/out.log
