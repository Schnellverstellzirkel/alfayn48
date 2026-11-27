#!/bin/bash
# networks agent 2026-11-26: k = 1 to 10 rollouts, one planner job per k, in the order 1 2 3 5 10 4 6 7 8 9
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; cd /home/amipo/workspace/Glass-of-water/g2048
while pgrep -f "roll.sh k0" > /dev/null; do sleep 30; done
for k in 1 2 3 5 10 4 6 7 8 9; do
  runs/qrun.sh net 1 6 --gpu 1150 --gshared f94:5800 --shared f94:6 --value 66 --est 2400 -- $S/dvs/roll.sh k$k 91001 > $S/dvs/roll_k$k.log 2>&1
done
