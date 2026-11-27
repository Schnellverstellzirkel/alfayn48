#!/bin/bash
# ringplay2.sh CONF NAME (copy of ringplay.sh on luck_v43b, coordinator 15:14: both arms on the same binary): one arm of the targeted-ring pair on lean_sq/entry32640.bin, seed 1127, CPU path, traced.
L=/mnt/steamlibrary/g2048math/lean_sq; LB=/mnt/steamlibrary/g2048math/bin/luck_v43b
cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/entry32640.bin) / 8 ))
env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 PLAYER_CONF=$1 PLAYER_BIN=$LB bash runs/player.sh $N 1127 $L/$2.out $L/entry32640.bin --trace $L/$2.tr --tracex | tail -1
