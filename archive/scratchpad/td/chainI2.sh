#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_m8_e22_r3.log ]; do sleep 20; done
runs/qrun.sh net 1 3 --gpu 1500 -- bash $S/td/gte.sh e32 $S/td/LE32.txt 6000000 6 $S/td/e32_raw.bin $S/td/pool_late32.bin --freeze 10 > $S/td/gte_e32.log 2>&1
