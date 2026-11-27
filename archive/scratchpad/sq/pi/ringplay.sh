#!/bin/bash
# ringplay.sh CONF NAME (Lean 2026-11-27): one arm of the targeted-ring pair on lean_sq/entry32640.bin, seed 1127, luck_v41c CPU path, traced.
L=/mnt/steamlibrary/g2048math/lean_sq; LB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/luck_v41c
cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/entry32640.bin) / 8 ))
env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 PLAYER_CONF=$1 PLAYER_BIN=$LB bash runs/player.sh $N 1127 $L/$2.out $L/entry32640.bin --trace $L/$2.tr --tracex | tail -1
