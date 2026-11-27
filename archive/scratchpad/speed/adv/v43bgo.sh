#!/bin/bash
# v43bgo.sh: build luck_v43b (CPU job), then queue v43bproof.sh on the card
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
runs/qrun.sh speed 1 4 --gpu 0 --value 66 --est 900 -- bash $A/build_v43b.sh > $A/build_v43b.txt 2>&1
grep -q "luck_v43b$" $A/build_v43b.txt && ! grep -qE "^error|no binary" $A/build_v43b.txt || { echo "v43bgo: the build failed ($(date +%H:%M))"; cat $A/build_v43b.txt; exit 3; }
echo "v43bgo: built $(tail -1 $A/build_v43b.txt | cut -c1-12) ($(date +%H:%M)); proof queued"
runs/qrun.sh speed 1 6 --gpu 900 --gshared f94:5800 --shared f94:6 --value 64 --est 1800 -- bash $A/v43bproof.sh
