#!/bin/bash
# luckc.sh: 32 games of the whole player on the CPU path with net/luck_luckcount (leaves and thread time of the luck block)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_luckcount /usr/bin/time -f "luckc: %e s wall, %U s user" bash runs/player.sh 32 31 $N/luckc.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | tail -1
grep -h "network values\|luck block" $N/luckc.log
cmp $N/prof1.out $N/luckc.out && echo "luckc: same bytes as prof1.out"
