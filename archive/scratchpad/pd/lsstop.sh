#!/bin/bash
# networks agent 2026-11-24 20:42: G=4 stop-at-stored local solve, W config, depths 1 to 4, 200 simulated games a depth
cd /home/amipo/workspace/Glass-of-water/g2048
P4=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
runs/qrun.sh net 1 1 --est 3600 -- env RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/netpd/row1_g3p.bin MINI_PLAY=0 MINI_GAPFB=prune MINI_MASS=0.99 MINI_SPLIT=1 MINI_PLYS=1,2,3,4 MINI_SIMG=200 MINI_SELF=1 MINI_MASS4=0.99 MINI_STOPSTORED=1 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pd/minitail_net5 4 4 1 $P4 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pd/ls_g4_stop.txt 2>&1
