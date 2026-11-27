#!/bin/bash
# r4check.sh: luck_v23 (today's live tree + flight v22) on the whole player at rung 4 (runs/player.conf of 2026-11-21), 32 games of the 16384 pool, seed 31:
# the CPU path (PLAYER_FLIGHT=0) as the reference, then the whole flight with the CPU stand-in (G2048_FAKEGPU=1), compared byte for byte
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_v23 /usr/bin/time -f "r4 cpu: %e s wall, %U s user" bash runs/player.sh 32 31 $N/r4cpu.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked" | cut -c1-120
G2048_FAKEGPU=1 PLAYER_BIN=$N/luck_v23 /usr/bin/time -f "r4 fake: %e s wall, %U s user" bash runs/player.sh 32 31 $N/r4fake.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked" | cut -c1-120
cmp $N/r4cpu.out $N/r4fake.out && echo "r4: v23 stand-in same bytes as the CPU path" || echo "r4: DIFFERENT"
md5sum $N/r4cpu.out | cut -c1-12
# the pinned BIN of runs/player.conf (luck_v22) on the CPU path, as player.sh plays it today with no override
PLAYER_FLIGHT=0 /usr/bin/time -f "r4 pinned cpu: %e s wall, %U s user" bash runs/player.sh 32 31 $N/r4pin.out $M/pools/leaf_f94_16384.bin 2>&1 | grep -E "wall|panicked" | cut -c1-120
cmp $N/r4cpu.out $N/r4pin.out && echo "r4 pinned: luck_v23 same bytes as player.sh with the pinned BIN" || echo "r4 pinned: DIFFERENT"
