#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
P16=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
q() { until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 20; done; sleep 5
      until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 20; done
      runs/qrun.sh net 1 9 --gpu 6800 -- "$@"; }
q bash $S/tflight.sh r1 4 1000 $P16 --plyempty 0:5,1:5,2:5 --cprob 0.2 > $S/tfl_r1_4.log 2>&1
q bash $S/tflight.sh base 5 1000 $P16 > $S/tfl_base_5.log 2>&1
q bash $S/tflight.sh r1 5 1000 $P16 --plyempty 0:5,1:5,2:5 --cprob 0.2 > $S/tfl_r1_5.log 2>&1
q bash $S/tflight.sh r2a 3 1000 $P16 --plyempty 0:5,1:5,2:5,3:5 --cprob 0.2 > $S/tfl_r2a_3.log 2>&1
q bash $S/tflight.sh r2b 3 1000 $P16 --plyempty 0:5,1:5,2:5,3:5,4:5 --cprob 0.2 > $S/tfl_r2b_3.log 2>&1
q env PLY=4 bash $S/tflight.sh r3 3 1000 $P16 --plyempty 0:5,1:5,2:5 --cprob 0.2 > $S/tfl_r3_3.log 2>&1
