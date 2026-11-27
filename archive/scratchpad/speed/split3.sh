#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_new5 LUCKCOL_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luckcol SPLIT_BCOL=1
/usr/bin/time -f "split run: %e s wall, %U s user" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/speed_split_v2.sh 128 43 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/sp3 31744 6 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 --gpuflight 256
