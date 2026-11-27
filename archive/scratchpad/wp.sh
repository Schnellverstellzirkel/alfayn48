#!/bin/bash
# wp.sh TAG SEED N POOL MODE [luck flags]: the whole player (runs/player.sh, runs/player.conf) in one stage; MODE flight (--gpuflight 256) or cpu (--fold, small search tables: same bytes); PLY=n in the environment sets the base depth
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0
T=$1; SD=$2; N=$3; POOL=$4; MODE=$5; shift 5; t0=$(date +%s)
if [ "$MODE" = cpu ]; then export G2048_TTBITS=14 G2048_LCBITS=16; X=--fold; else X="--gpuflight 256"; fi
PLAYER_PLY=${PLY:-3} PLAYER_BIN=${LF:-$S/luck_flight} bash runs/player.sh $N $SD $S/wp_${T}_$SD.out $POOL "$@" $X 2>&1 | tail -3 | cut -c1-300
echo "$T seed $SD: $(( $(date +%s) - t0 )) s"
