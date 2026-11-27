#!/bin/bash
# gt.sh TAG LAYOUTFILE GAMES ROUNDS SEED RAW POOL [flags]: learning on the GPU (gputd of the speed agent); the tables of every round are written raw as td/TAG.bin.rK
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=$1; L=$(cat $2); G=$3; R=$4; SD=$5; RAW=$6; POOL=$7; shift 7
target/release/gputd $S/td/$T.bin $G $SD $L --load $RAW --pool $POOL --pstages 0,0,0,0,1 --rounds $R --raw "$@" 2>&1 | grep -v "^$" | cut -c1-260 | tail -40
