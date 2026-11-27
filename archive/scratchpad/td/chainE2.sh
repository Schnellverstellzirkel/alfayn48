#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash "$@"; }
q $S/td/gte4.sh m_e28 $S/td/LE28.txt 0 1 $S/td/e28_raw.bin $S/td/pool_e28.bin > $S/td/gte_m_e28.log 2>&1
q $S/td/gte4.sh e28 $S/td/LE28.txt 4000000 4 $S/td/e28_raw.bin $S/td/pool_e28.bin --freeze 2 > $S/td/gte_e28.log 2>&1
