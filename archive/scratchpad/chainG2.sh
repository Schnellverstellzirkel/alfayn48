#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
runs/qrun.sh net 4 20 --membound -- bash $S/tp2.sh own_base_3 1000 3 $P > $S/tp2_own_base_3.log 2>&1
runs/qrun.sh net 4 20 --membound -- bash $S/tp2.sh own_tab_3 1000 3 $P --tabplay $(cat $S/TABF20.txt) > $S/tp2_own_tab_3.log 2>&1
