#!/bin/bash
# networks agent 2026-11-26: the live player after ours (A) and after d8's move (B), same seed, one arm at a time on the card. roll.sh TAG SEED
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/dvs; T=$1; SD=${2:-91001}
n=$(( $(stat -c %s $D/${T}_A.bin) / 8 ))
for a in A B; do bash runs/player.sh $n $SD $D/${T}_$a.out $D/${T}_$a.bin | tail -2; done
python3 $D/read.py $D/${T}_meta.txt $D/${T}_A.out $D/${T}_B.out
