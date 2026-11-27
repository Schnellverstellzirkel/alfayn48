#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
runs/qrun.sh net 4 18 --membound -- bash $S/tp3.sh cmp 200 5 $P --tabcmp $(cat $S/TABF20.txt) > $S/tp3_cmp.log 2>&1
runs/qrun.sh net 4 3 -- bash $S/td/rdp.sh full_e22_r3 500 77 $(cat $S/td/BE22.txt) --ltab $S/td/e22_r3_f.bin > $S/td/rdp_full_e22_r3.log 2>&1
runs/qrun.sh net 4 18 --membound -- bash $S/tp2.sh own_base_4 1000 4 $P > $S/tp2_own_base_4.log 2>&1
runs/qrun.sh net 4 18 --membound -- bash $S/tp2.sh own_tab_4 1000 4 $P --tabplay $(cat $S/TABF20.txt) > $S/tp2_own_tab_4.log 2>&1
