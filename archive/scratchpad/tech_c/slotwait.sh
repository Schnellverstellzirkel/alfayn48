#!/bin/bash
# wait for the networks agent's slot flag, then queue the flight job with the slot end (open + 30 min)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for i in $(seq 1 2160); do [ -e $S/cslot_open ] && break; sleep 20; done
[ -e $S/cslot_open ] || { echo "no slot"; exit 1; }
END=$(( $(date +%s) + 1800 )); date +"slot open %H:%M:%S"
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh tech 2 8 --gpu 6800 --shared f94:6 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c/vfl.sh $END 2>&1 | tail -8
date +"flight job ended %H:%M:%S"
