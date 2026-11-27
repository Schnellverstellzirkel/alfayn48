#!/bin/bash
# v43go.sh: wait for the luck_v43 build and for f12rep3 to end, then queue v43proof.sh on the card (value 61.5)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
until grep -q "luck_v43$" $A/build_v43.txt 2>/dev/null || grep -qE "^error|no binary" $A/build_v43.txt 2>/dev/null; do sleep 20; done
grep -qE "^error|no binary" $A/build_v43.txt && { echo "v43go: the build failed ($(date +%H:%M))"; exit 3; }
while pgrep -f "f12rep3.sh" > /dev/null; do sleep 30; done
echo "v43go: build and f12rep3 done, proof queued ($(date +%H:%M))"
runs/qrun.sh speed 1 6 --gpu 900 --gshared f94:5800 --shared f94:6 --value 61.5 --est 1200 -- bash $A/v43proof.sh
