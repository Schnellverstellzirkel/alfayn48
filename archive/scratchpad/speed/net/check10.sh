#!/bin/bash
# check10.sh: the live sources of 12:40 with runs/speed_apply_startpar.py applied (net/luck_live_startpar), 32 games of the whole player on the CPU path, against prof1.out (v17 luck)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_FLIGHT=0 PLAYER_BIN=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck /usr/bin/time -f "check10: %e s wall, %U s user" bash runs/player.sh 32 31 $N/check10.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | tail -1
cmp $N/prof1.out $N/check10.out && echo "check10: same bytes as prof1.out"
