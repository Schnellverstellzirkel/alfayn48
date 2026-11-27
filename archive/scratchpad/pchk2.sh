#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0
PLAYER_DROP=rule PLAYER_PLY=4 PLAYER_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/luck_flight bash runs/player.sh 32 3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pchk2_manual.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin --plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256 | tail -1
bash runs/player.sh 32 3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pchk2_conf.out /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin | tail -1
cmp /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pchk2_manual.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pchk2_conf.out && echo SAME_BYTES_FLIGHT
