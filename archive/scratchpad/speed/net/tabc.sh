#!/bin/bash
# tabc.sh: leaf values spent on table-decided moves against search moves, whole player at rung 4, 100 games of the 16384 pool, seed 7, CPU path
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_tabc /usr/bin/time -f "tabc: %e s wall" bash runs/player.sh 100 7 $N/tabc.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked"
grep -h "table-move count" $N/tabc.log | cut -c1-500
cmp $N/tabc.out $N/r4_p1a.out && echo "tabc: same bytes as the player" || echo "tabc: DIFFERENT"
