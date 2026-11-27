#!/bin/bash
# the full player of runs/player.conf on the CPU, 64 games (the reference of the flight check)
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_BIN=target_speed/release/luck /usr/bin/time -f "cpu: %e s wall, %U s user" bash runs/player.sh 64 31 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/full_cpu.out /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/full_cpu.log 2>&1
