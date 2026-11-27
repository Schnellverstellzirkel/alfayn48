#!/bin/bash
# wps.sh TAG SEED N POOL MODE [luck flags]: the whole player in two stages (runs/speed_split.sh, to 31744, six continuations); MODE as wp.sh
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0
T=$1; SD=$2; N=$3; POOL=$4; MODE=$5; shift 5; t0=$(date +%s)
if [ "$MODE" = cpu ]; then export G2048_TTBITS=14 G2048_LCBITS=16; X=--fold; else X="--gpuflight 256"; fi
PLAYER_PLY=${PLY:-3} PLAYER_BIN=$S/luck_flight bash runs/speed_split.sh $N $SD $S/wps_${T}_$SD 31744 6 $POOL "$@" $X 2>&1 | tail -4 | cut -c1-260
echo "$T seed $SD: $(( $(date +%s) - t0 )) s"
