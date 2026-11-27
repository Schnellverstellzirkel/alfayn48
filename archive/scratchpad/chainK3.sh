#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P16=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
sleep 60; until [ ! -e $S/gpu_gap ]; do sleep 15; done
runs/qrun.sh net 2 8 --membound -- bash $S/tcpu.sh r2b 3 1000 $P16 --plyempty 0:5,1:5,2:5,3:5,4:5 --cprob 0.2 > $S/tfl_r2b_3.log 2>&1
