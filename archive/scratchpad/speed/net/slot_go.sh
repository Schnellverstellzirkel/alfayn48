#!/bin/bash
# slot_go.sh: wait for the networks agent's line "GPU free for the speed agent until HH:MM", then run pipe_slot.sh on the card inside it
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; J=/home/amipo/workspace/Glass-of-water/g2048/JOURNAL.md
n0=$(wc -l < $J)
until L=$(tail -n +$((n0+1)) $J | grep -i "GPU free for the speed agent until [0-9][0-9]:[0-9][0-9]" | tail -1) && [ -n "$L" ]; do sleep 10; done
HM=$(echo "$L" | grep -oi "until [0-9][0-9]:[0-9][0-9]" | tail -1 | cut -c7-); END=$(date -d "today $HM" +%s)
echo "$(date +%H:%M:%S) slot line: $L" | cut -c1-200; echo "slot ends $HM ($(( END - $(date +%s) )) s left)"
cd /home/amipo/workspace/Glass-of-water/g2048
runs/qrun.sh speed 2 13 --gpu 6800 --shared f94:6 -- $N/pipe_slot.sh $(( END - 20 ))
echo "$(date +%H:%M:%S) slot work done"; nvidia-smi --query-gpu=memory.used --format=csv,noheader
