#!/bin/bash
# networks agent 2026-11-26: control, won games' matched turns (k = 0): d8 query now, rollouts after the lost-game chain
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/dvs; cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh net 4 4 --value 66 --est 300 -- $D/d8q.sh $D/q_w0.txt $D/d8_w0.txt 4
python3 $D/mkpools.py $D/boards.txt $D/d8_w0.txt $D w0 64 1 0
while pgrep -f "dvs/chain.sh" > /dev/null; do sleep 60; done
runs/qrun.sh net 1 6 --gpu 1150 --gshared f94:5800 --shared f94:6 --value 66 --est 2400 -- $D/roll.sh w0 91001 > $D/roll_w0.log 2>&1
