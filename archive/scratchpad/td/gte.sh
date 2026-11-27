#!/bin/bash
# gte.sh TAG LAYOUTFILE GAMES ROUNDS RAW POOL [flags]: learning on the GPU with the standard reading after every round (two tiles ahead, 1,000 boards with a 16384, seed 102, games ended at the 32768); GAMES 0: the reading alone
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; L=$(cat $2); G=$3; R=$4; RAW=$5; POOL=$6; shift 6
target/release/gputd $S/td/$T.bin $G 102 $L --load $RAW --pool $POOL --pstages 0,0,0,0,1 --rounds $R --raw --eval 4000 --evalsums --ahead 2 --evalpool $S/dump_v30_a4_min13.bin --evalmin 14 --evalend 15 "$@" 2>&1 | stdbuf -oL grep --line-buffered -E "eval|games \||panick|rror" | sed -u 's/2048 100.00%, 4096 100.00%, 8192 100.00%, 16384 100.00%, //' | stdbuf -oL cut -c1-250
