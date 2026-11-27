#!/bin/bash
# G=5 local-solve headline B (MINI_SELF W, G=4 pruned at 0.99, G=3 below), 6 GB heavy: runs after the union.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; L=/mnt/steamlibrary/g2048math/netpd
P5=""; for c in 7 6 5 4; do P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
runs/qrun.sh net 1 6 --est 7200 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$L/row1_g4_b.bin MINI_PLAY=0 MINI_GAPFB=prune MINI_MASS=0.99 MINI_SPLIT=1 MINI_PLYS=1,2,3,4 MINI_SIMG=50 MINI_SELF=1 MINI_MASS4=0.99 MINI_REF2=$L/row1_g3p.bin $S/pd/minitail_net 4 5 1 $P5 > $S/pd/ls_g5_self.txt 2>&1
rm -f $L/row1_g4_b.bin
