#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 2 --gpu 1500 -- bash "$@"; }
until [ -s $S/td/gte_e28.log ]; do sleep 20; done
q $S/td/gte4.sh e22 $S/td/LE22.txt 3000000 3 $S/td/e22_raw.bin $S/td/pool_e22.bin --freeze 2 > $S/td/gte_e22.log 2>&1
q $S/td/gte.sh m_e22_r3 $S/td/LE22.txt 0 1 $S/td/e22.bin.r3 $S/td/pool_e22.bin --evalout $S/td/evalout_e22_r3.txt > $S/td/gte_m_e22_r3.log 2>&1
q $S/td/gte8.sh m8_e22_r3 $S/td/LE22.txt 0 1 $S/td/e22.bin.r3 $S/td/pool_e22.bin > $S/td/gte_m8_e22_r3.log 2>&1
