#!/bin/bash
# lt.sh TAG GAMES ROUNDS RAW [flags]: the stages from 31744 on of the thirty-two-stage table learn on the CPU: every second game is a recorded game of the whole player, the others their own games from the network's late boards
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; G=$2; R=$3; RAW=$4; shift 4
target/release/tdlines $S/td/$T.bin $G 301 $(cat $S/td/LE32.txt) --load $RAW --freeze 24 --restart 1.0 --pool $S/td/pool_netlate.bin --pstages 0,0,0,0,1 --rounds $R --raw --lines $S/td/master_all.bin "$@" 2>&1 | stdbuf -oL grep --line-buffered -E "lines|steps|panick" | cut -c1-260
