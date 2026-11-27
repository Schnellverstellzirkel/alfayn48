#!/bin/bash
# st.sh TAG SEEDS POOL GAMES STOP -- extra luck flags: the full player on one stretch of the road (from the boards of POOL to the tile sum STOP)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
TAG=$1; SEEDS=$2; POOL=$3; GAMES=$4; STOP=$5; shift 5
export PLAYER_BIN=$S/luck_l2
for s in $SEEDS; do t0=$(date +%s)
  bash runs/player.sh $GAMES $s $S/st_${TAG}_$s.out $POOL --dump $STOP $S/st_${TAG}_$s.dump "${@//SEED/$s}" > /dev/null
  grep -E "arrive|combo|lines|umask [0-9]" $S/st_${TAG}_$s.log | cut -c1-160
  echo "$TAG seed $s: $(( $(date +%s) - t0 )) s"
done
