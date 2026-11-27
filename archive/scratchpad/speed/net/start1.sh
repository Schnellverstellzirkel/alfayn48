#!/bin/bash
# start1.sh: the start-up of the whole player on the CPU path: 1 game, with a time stamp per output line
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
for g in 1 1; do PLAYER_FLIGHT=0 PLAYER_BIN=target_speed/release/luck /usr/bin/time -f "games $g: %e s wall, %U s user, %S s sys, %F major faults" bash runs/player.sh $g 31 $N/start1.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | tail -1; done
strace -f -tt -e trace=openat -o $N/start1.strace target_speed/release/luck 2>/dev/null; true
