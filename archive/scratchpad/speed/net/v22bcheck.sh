#!/bin/bash
# v22check.sh: v22 (the busy counter made wrap-safe) through the whole flight with the CPU stand-in (G2048_FAKEGPU=1), the whole player, 32 games, against prof1.out
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
G2048_FAKEGPU=1 PLAYER_BIN=$N/luck_v22b /usr/bin/time -f "v22b fake: %e s wall, %U s user" bash runs/player.sh 32 31 $N/v22bcheck.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 2>&1 | grep -E "wall|failed|panicked" | cut -c1-120
grep -h "GPU busy" $N/v22bcheck.log | sed 's/.*requests to the GPU/requests/' | cut -c1-160
cmp $N/prof1.out $N/v22bcheck.out && echo "v22b fake: same bytes as prof1.out" || echo "v22b fake: DIFFERENT"
