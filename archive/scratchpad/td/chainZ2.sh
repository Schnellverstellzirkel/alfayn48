#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e40R.log ]; do sleep 20; done
runs/qrun.sh net 1 8 --gpu 5000 -- bash $S/td/gte.sh e40t $S/td/LE40r.txt 6000000 6 $S/td/e40r2_avg.bin $S/td/pool_tight.bin --freeze 18 --evalout $S/td/evalout_e40t.txt > $S/td/gte_e40t.log 2>&1
