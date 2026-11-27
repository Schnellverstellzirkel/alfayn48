#!/bin/bash
# tp2.sh TAG GAMES SEED POOL [flags]: the whole player of runs/player.conf from POOL; with --tabplay and the table flags the small tables move where no layer answers
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
T=$1; G=$2; SD=$3; P=$4; shift 4; t0=$(date +%s)
PLAYER_BIN=$S/luck_tabplay6 bash runs/player.sh $G $SD $S/tp2_$T.out $P "$@" 2>&1 | grep -E "tabplay|tabcmp|losses|luck-adjusted" | cut -c1-700 | tail -40
echo "$T: $(( $(date +%s) - t0 )) s"
