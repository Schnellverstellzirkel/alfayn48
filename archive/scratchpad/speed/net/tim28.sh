#!/bin/bash
# tim28.sh: wall-time split of the whole player at rung 4 with G2048_UMFORCED=1 (timer build luck_umf_tim), 8 games of entry_28672, seed 11, CPU path
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_frozen.conf G2048_UMFORCED=1
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_umf_tim /usr/bin/time -f "cpu path: %e s wall, %U s user" bash runs/player.sh 8 11 $N/tim_cpu.out $M/pools/entry_28672.bin
grep -h "profile (architecture" $N/tim_cpu.log; cmp $N/tim_cpu.out $N/prof_cpu.out && echo "same bytes as the untimed build"
