#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P16=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
until grep -q 'r1 seed 5' $S/tfl_r1_5.log 2>/dev/null; do sleep 15; done; sleep 20
bash $S/fq.sh $S/tfl_r3_3.log env PLY=4 bash $S/tflight.sh r3 3 1000 $P16 --plyempty 0:5,1:5,2:5 --cprob 0.2
