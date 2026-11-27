#!/bin/bash
# local-solve prototype at G=4 (light, beside the union): cut from the even starts, value from the odd starts, depth 1..4, 50 games a depth.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; L=/mnt/steamlibrary/g2048math/netpd
P4=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
COM="RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$L/row1_g3p.bin MINI_PLAY=0 MINI_GAPFB=prune MINI_MASS=0.99 MINI_SPLIT=1 MINI_PLYS=1,2,3,4 MINI_SIMG=50"
runs/qrun.sh net 1 2 --est 2400 -- env $COM MINI_SELF=1 MINI_MASS4=0.99 $S/pd/minitail_net 4 4 1 $P4 > $S/pd/ls_g4_self.txt 2>&1 &
runs/qrun.sh net 1 2 --est 2400 -- env $COM $S/pd/minitail_net 4 4 1 $P4 > $S/pd/ls_g4_exact.txt 2>&1 &
wait
