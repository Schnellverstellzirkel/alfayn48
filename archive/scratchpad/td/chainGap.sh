#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ $(grep -c eval runs/q/out_net_1118_195159_926324.txt) -ge 2 ]; do sleep 10; done
cp runs/q/out_net_1118_195159_926324.txt $S/td/gte_e16b_part.log
python3 runs/q.py cancel net_1118_195159_926324 > /dev/null 2>&1
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+12 minutes' +%H:%M) (for the speed agent's timing; my next GPU run starts then)." >> JOURNAL.md
until [ $(date +%s) -ge $(( $(date +%s) + 0 )) ]; do sleep 1; done
T=$(( $(date +%s) + 720 )); until [ $(date +%s) -ge $T ]; do sleep 20; done
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash "$@"; }
q $S/td/gte8.sh e16c $S/td/LE16.txt 8000000 4 $S/td/e16b.bin.r2 $S/td/pool_e16.bin --freeze 3 > $S/td/gte_e16c.log 2>&1
q $S/td/gte.sh m_e16c_r4 $S/td/LE16.txt 0 1 $S/td/e16c.bin.r4 $S/td/pool_e16.bin > $S/td/gte_m_e16c_r4.log 2>&1
