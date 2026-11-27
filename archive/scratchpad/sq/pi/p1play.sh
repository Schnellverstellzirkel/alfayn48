#!/bin/bash
# p1play.sh (Lean 2026-11-27, probe 1): the live player from the exit and the staying afterstates of the 80 uni6x tie exits, paired by seed.
L=/mnt/steamlibrary/g2048math/lean_sq; cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/p1_X.bin) / 8 ))
for A in X S; do echo "== $A $(date +%H:%M)"; bash runs/player.sh $N 1127 $L/p1_$A.out $L/p1_$A.bin --pafter | tail -1; done
echo "== done $(date +%H:%M)"
