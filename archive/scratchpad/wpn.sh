#!/bin/bash
# wpn.sh TAG SEED N POOL: the whole player through runs/player.sh and runs/player.conf as they stand (two stages); the environment (PLAYER_DROP, PLAYER_FLIGHT, ...) chooses the arm
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0
T=$1; SD=$2; N=$3; POOL=$4; shift 4; t0=$(date +%s)
bash runs/speed_split.sh $N $SD $S/wpn_${T}_$SD 31744 6 $POOL "$@" 2>&1 | tail -4 | cut -c1-260
echo "$T seed $SD: $(( $(date +%s) - t0 )) s"
