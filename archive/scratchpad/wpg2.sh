#!/bin/bash
# wp.sh TAG SEEDS GAMES -- extra luck flags: the whole player from the 16384 arrival boards with the second luck column
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
TAG=$1; SEEDS=$2; GAMES=$3; shift 3
export G2048_HUGE=0 PLAYER_BIN=$S/luck_g2
for s in $SEEDS; do t0=$(date +%s)
  bash runs/player.sh $GAMES $s $S/wp_${TAG}_$s.out /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin "${@//SEED/$s}" | tail -2 | cut -c1-260
  grep -E "deeper search" $S/wp_${TAG}_$s.log | cut -c1-200
  echo "$TAG seed $s: $(( $(date +%s) - t0 )) s"
done
