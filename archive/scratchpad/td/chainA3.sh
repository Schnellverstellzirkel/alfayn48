#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e40t.log ]; do sleep 20; done
nice -n 19 python3 $S/td/avg.py $S/td/e40t_avg.bin $S/td/e40t.bin.r3 $S/td/e40t.bin.r4 $S/td/e40t.bin.r5 $S/td/e40t.bin.r6 > /dev/null
runs/qrun.sh net 1 5 --gpu 1500 -- bash $S/td/gte.sh m_e40t_avg $S/td/LE40r.txt 0 1 $S/td/e40t_avg.bin $S/td/pool_sq.bin --evalout $S/td/evalout_e40t_avg.txt > $S/td/gte_m_e40t_avg.log 2>&1
runs/qrun.sh net 1 8 --gpu 5000 -- bash $S/td/gte.sh e40p $S/td/LE40r.txt 4000000 4 $S/td/e40t_avg.bin $S/td/pool_tight.bin --freeze 18 --beta 0.25 > $S/td/gte_e40p.log 2>&1
