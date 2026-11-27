#!/bin/bash
# luck_v22u (live luck.rs + the two UMPLY hunks, --tkeep kept): 20 games of pool_start seed 30001 without UMPLY must equal the
# first 20 of the live check (nd_30001.out), and 20 games with ul must equal the architecture agent's lp_fire.out
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; N=$S/speed/net
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22u bash runs/player.sh 20 30001 $S/uc_off.out $S/pool_start.bin > /dev/null 2>&1
head -20 $S/nd_30001.out | cmp -s - $S/uc_off.out && echo "OFF SAME as the live check" || echo "OFF DIFFERENT"
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22u G2048_UMPLY=2 G2048_UMPLYB=0:28672 bash runs/player.sh 20 30001 $S/uc_ul.out $S/pool_start.bin > /dev/null 2>&1
cmp -s $N/lp_fire.out $S/uc_ul.out && echo "UL SAME as lp_fire" || echo "UL DIFFERENT"
