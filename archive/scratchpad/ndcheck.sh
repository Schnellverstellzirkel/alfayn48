#!/bin/bash
# byte check of luck_v22n (NETDROP drop-in, PIPEAUTO, NETOVL hook off) against p4s_30001 (ea6ac1f3de2d)
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
PLAYER_BIN=$M/bin/luck_v22n G2048_NETDROP=1 G2048_PIPEAUTO=28672:0.5 /usr/bin/time -f "wall %e s, user %U s, maxrss %M kB" bash runs/player.sh 500 30001 $S/nd_30001.out $S/pool_start.bin > $S/nd_30001.log 2>&1
md5sum $S/nd_30001.out | cut -c1-12; grep -E "NETDROP|memory:|luck-adjusted|wall" $S/nd_30001.log | cut -c1-200
