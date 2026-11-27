#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash "$@"; }
q $S/td/gte.sh m4_e16_r6 $S/td/LE16.txt 0 1 $S/td/e16.bin.r6 $S/td/pool_e16.bin > $S/td/gte_m4_e16_r6.log 2>&1
q $S/td/gte.sh m4_e20_r6 $S/td/LE20.txt 0 1 $S/td/e20.bin.r6 $S/td/pool_late16c.bin --evalout $S/td/evalout_e20_r6.txt > $S/td/gte_m4_e20_r6.log 2>&1
