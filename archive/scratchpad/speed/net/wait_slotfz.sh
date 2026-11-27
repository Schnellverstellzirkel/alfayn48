#!/bin/bash
# wait_slotfz.sh: wait for a new "GPU free until HH:MM" line in JOURNAL.md (after line 4650), check the card is idle enough, then run slot_fz.sh through qrun
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
cd /home/amipo/workspace/Glass-of-water/g2048
while true; do L=$(tail -n +4651 JOURNAL.md | grep "GPU free until" | grep -i "speed" | head -1); [ -n "$L" ] && break; sleep 20; done
echo "slot line: $L"
until [ "$(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1)" -lt 1500 ]; do sleep 10; done
echo "card idle at $(date +%H:%M:%S)"
runs/qrun.sh speed 2 13 --gpu 6800 --shared f94:6 -- $N/slot_fz.sh > $N/slot_fz.res 2>&1
echo "slot checks done at $(date +%H:%M:%S)"; cat $N/slot_fz.res
