#!/bin/bash
# rdp.sh TAG GAMES SEED [rails flags]: the standard deep reading (six tiles ahead, paths under a probability of 0.01 cut), shares reaching each tile
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
TAG=$1; G=$2; SD=$3; shift 3; t0=$(date +%s)
target/release/rails $G $SD --ahead 6 --pcut 1e-2 "$@" > $S/td/rdp_$TAG.out 2>&1
echo "$TAG ($G games, seed $SD, six tiles with the cutoff): $(grep -E "reach +(2048|4096|8192|16384|32768):" $S/td/rdp_$TAG.out | sed 's/ *reach *//' | tr '\n' ' ') | $(grep -o "mean length [0-9]* moves" $S/td/rdp_$TAG.out) | $(( $(date +%s) - t0 )) s"
