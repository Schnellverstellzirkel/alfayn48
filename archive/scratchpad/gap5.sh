#!/bin/bash
# a 5-minute gap for the speed agent after cprob 0.02 seed 5
until grep -q "seed 5:" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tfl_r3c02_5.log 2>/dev/null; do sleep 5; done
touch /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 5; done
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+5 minutes' +%H:%M) (gap for the speed agent's sort timing; my flight runs wait)." >> /home/amipo/workspace/Glass-of-water/g2048/JOURNAL.md
sleep 300; rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
