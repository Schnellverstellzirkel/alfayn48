#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e32.log ]; do sleep 20; done
runs/qrun.sh net 1 3 --gpu 1500 -- bash $S/td/gte.sh e32n $S/td/LE32.txt 4000000 4 $S/td/e32.bin.r6 $S/td/pool_netlate.bin --freeze 24 > $S/td/gte_e32n.log 2>&1
