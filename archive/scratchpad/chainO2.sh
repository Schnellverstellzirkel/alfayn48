#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P=/mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin
until grep -q 'losses2: ' $S/tp4_losses2.log 2>/dev/null; do sleep 20; done
runs/qrun.sh net 1 18 --membound -- bash $S/tp5.sh cmp32n 200 5 $P --tabcmp --tabmin 31744 $(cat $S/TABF32n.txt) > $S/tp5_cmp32n.log 2>&1
runs/qrun.sh net 1 18 --membound -- bash $S/tp5.sh cmp32 200 5 $P --tabcmp --tabmin 31744 $(cat $S/TABF32.txt) > $S/tp5_cmp32.log 2>&1
runs/qrun.sh net 1 18 --membound -- bash $S/tp5.sh cmp20 200 5 $P --tabcmp --tabmin 31744 $(cat $S/TABF20.txt) > $S/tp5_cmp20.log 2>&1
