#!/bin/bash
# rd.sh TAG GAMES SEED AHEAD [rails flags]: the rule player with a table, shares reaching each tile
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
TAG=$1; G=$2; SD=$3; AH=$4; shift 4; t0=$(date +%s)
target/release/rails $G $SD --ahead $AH --no4 2 "$@" > $S/td/rd_$TAG.out 2>&1
echo "$TAG ($G games, seed $SD, ahead $AH): $(grep -E "reach +(2048|4096|8192|16384|32768):" $S/td/rd_$TAG.out | sed 's/ *reach *//' | tr '\n' ' ') | $(( $(date +%s) - t0 )) s"
