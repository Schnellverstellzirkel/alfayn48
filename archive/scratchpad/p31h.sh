#!/bin/bash
# p31.sh TAG SEEDS POOL GAMES -- extra luck flags: the full player (runs/player.sh) from a pool, with the second luck column
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
TAG=$1; SEEDS=$2; POOL=$3; GAMES=$4; shift 4
export G2048_HUGE=0 PLAYER_BIN=$S/luck_c7
for s in $SEEDS; do t0=$(date +%s)
  bash runs/player.sh $GAMES $s $S/p_${TAG}_$s.out $POOL --luck2 weights/x19x.bin "${@//SEED/$s}" | tail -2 | cut -c1-260
  grep -E "combo|lines" $S/p_${TAG}_$s.log | cut -c1-200
  echo "$TAG seed $s: $(( $(date +%s) - t0 )) s"
done
