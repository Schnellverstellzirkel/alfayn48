#!/bin/bash
# p6play.sh (Lean 2026-11-27): the live player from the paired afterstates of the cascade jam boards (p6pool.py), seed 1127, --pafter.
L=/mnt/steamlibrary/g2048math/lean_sq; cd /home/amipo/workspace/Glass-of-water/g2048
for P in p6; do N=$(( $(stat -c %s $L/${P}_X.bin) / 8 ))
  for A in X S; do echo "== $P $A $(date +%H:%M)"; bash runs/player.sh $N 1127 $L/${P}_$A.out $L/${P}_$A.bin --pafter | tail -1; done; done
echo "== done $(date +%H:%M)"
