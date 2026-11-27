#!/bin/bash
# p7play.sh (Lean 2026-11-27): the live player (stack5, luck_v43d on the card) from the paired afterstates of p7pool.py, seed 1127, --pafter.
L=/mnt/steamlibrary/g2048math/lean_sq; cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/p7_X.bin) / 8 ))
for A in X S; do echo "== p7 $A $(date +%H:%M)"; PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v43d bash runs/player.sh $N 1127 $L/p7_$A.out $L/p7_$A.bin --pafter | tail -1; done
echo "== done $(date +%H:%M)"
