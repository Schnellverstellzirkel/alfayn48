#!/bin/bash
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
for i in 1 2; do G2048_STARTLOG=1 PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_startlog bash runs/player.sh 1 31 $N/start5_$i.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 > /dev/null 2>&1; done
