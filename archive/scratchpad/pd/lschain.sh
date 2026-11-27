#!/bin/bash
# local-solve prototype at G=5: cut from the even starts, value from the odd starts, depth 1..4, CPU per game from 50 simulated games.
# B (headline): MINI_SELF W, G=4 pruned at the same mass (MINI_MASS4), G=3 below (MINI_REF2). A (reference): exact val, G=4 in full.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; L=/mnt/steamlibrary/g2048math/netpd
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
COM="RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$L/row1_g4_ls.bin MINI_PLAY=0 MINI_GAPFB=prune MINI_MASS=0.99 MINI_SPLIT=1 MINI_PLYS=1,2,3,4 MINI_SIMG=50"
runs/qrun.sh net 1 6 --est 7200 -- env $COM MINI_SELF=1 MINI_MASS4=0.99 MINI_REF2=/mnt/steamlibrary/g2048math/lab_dump/row1_g3p.bin $S/pd/minitail_net 4 5 1 $P5 > $S/pd/ls_g5_self.txt 2>&1
runs/qrun.sh net 1 6 --est 6000 -- env $COM $S/pd/minitail_net 4 5 1 $P5 > $S/pd/ls_g5_exact.txt 2>&1
rm -f $L/row1_g4_ls.bin
