#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0
PLAYER_CONF=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/player_net.conf bash runs/player.sh 1000 11 /mnt/steamlibrary/g2048math/distill/tr11.out /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --dump 31744 /mnt/steamlibrary/g2048math/distill/tr11_arr.pool --trace /mnt/steamlibrary/g2048math/distill/tr11.trace --fold | tail -2
ls -la /mnt/steamlibrary/g2048math/distill/tr11.trace
