#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 1 18 --membound -- bash $S/tp4.sh losses2 1000 3 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --losses > $S/tp4_losses2.log 2>&1
runs/qrun.sh net 1 8 --membound -- bash $S/tab3.sh W0 "3 4 5" 3686 > $S/tw_W0.log 2>&1
runs/qrun.sh net 1 8 --membound -- bash $S/tab3.sh W20 "3 4 5" 3686 --tabplay --tabfrom 31744 --tabto 32640 $(cat $S/TABF20.txt) > $S/tw_W20.log 2>&1
