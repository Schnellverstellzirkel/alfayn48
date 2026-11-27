#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_20261120 bash runs/player.sh 32 3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v10_old.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v10 bash runs/player.sh 32 3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v10_new.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1
cmp /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v10_old.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v10_new.out && echo SAME_BYTES_V10
