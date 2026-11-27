#!/bin/bash
# u8xplay2.sh CONF NAME (copy of u8xplay.sh on luck_v43b, coordinator 15:14): one arm of the uni8q exit-value pair on lean_sq/entry31744.bin, seed 1127, CPU path, traced.
L=/mnt/steamlibrary/g2048math/lean_sq; LB=/mnt/steamlibrary/g2048math/bin/luck_v43b
cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/entry31744.bin) / 8 ))
env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 PLAYER_CONF=$1 PLAYER_BIN=$LB bash runs/player.sh $N 1127 $L/$2.out $L/entry31744.bin --trace $L/$2.tr --tracex | tail -1
