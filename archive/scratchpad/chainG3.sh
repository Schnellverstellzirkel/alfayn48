#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P16=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
until [ -s $S/tfl_r1_5.log ]; do sleep 20; done
sleep 30
runs/qrun.sh net 1 9 --gpu 6800 -- bash $S/tflight.sh r1 4 1000 $P16 --plyempty 0:5,1:5,2:5 --cprob 0.2 > $S/tfl_r1_4.log 2>&1
