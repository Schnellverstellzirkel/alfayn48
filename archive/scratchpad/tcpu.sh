#!/bin/bash
# tcpu.sh TAG SEED N POOL [luck flags]: as tflight.sh but on the CPU with the folded network and the small search tables (same bytes as the flight)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16
T=$1; SD=$2; N=$3; POOL=$4; shift 4; t0=$(date +%s)
PLAYER_PLY=${PLY:-3} PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$S/luck_flight bash runs/speed_split.sh $N $SD $S/tfl_${T}_$SD 31744 6 $POOL "$@" --fold 2>&1 | tail -4 | cut -c1-260
echo "$T seed $SD: $(( $(date +%s) - t0 )) s"
