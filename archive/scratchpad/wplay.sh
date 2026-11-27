#!/bin/bash
# wplay.sh TAG GAMES SEED [flags]: the whole player of runs/player.conf (network search and table layers) from the same 500 boards with a 16384
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
T=$1; G=$2; SD=$3; shift 3; t0=$(date +%s)
PLAYER_BIN=$S/luck_tabplay bash runs/player.sh $G $SD $S/wplay_$T.out $S/pool_p14_500.bin "$@" 2>&1 | grep -E "32768" | cut -c1-300 | tail -3
echo "$T: $(( $(date +%s) - t0 )) s"
