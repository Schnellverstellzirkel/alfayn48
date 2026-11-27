#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ $(date +%H%M) -ge 2034 ]; do sleep 20; done
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash "$@"; }
q $S/td/gte.sh e20 $S/td/LE20.txt 6000000 6 $S/td/e20_raw.bin $S/td/pool_late16c.bin --freeze 8 > $S/td/gte_e20.log 2>&1
