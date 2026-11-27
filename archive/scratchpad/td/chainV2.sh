#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e40r2.log ]; do sleep 20; done
nice -n 19 cargo build --release --bin gputd > /dev/null 2>&1
python3 $S/td/mkra.py $S/td/e40r2.bin.r6 $S/td/e40ra_raw.bin
runs/qrun.sh net 1 12 --gpu 6500 -- bash $S/td/gte.sh e40ra $S/td/LE40ra.txt 6000000 6 $S/td/e40ra_raw.bin $S/td/pool_sq.bin --freeze 18 --evalout $S/td/evalout_e40ra.txt > $S/td/gte_e40ra.log 2>&1
runs/qrun.sh net 1 6 --gpu 3000 -- bash $S/td/gte.sh e48 $S/td/LE48.txt 4000000 4 $S/td/e48_raw.bin $S/td/pool_late32m.bin --freeze 18 > $S/td/gte_e48.log 2>&1
