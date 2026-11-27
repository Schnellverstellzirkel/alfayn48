#!/bin/bash
# a 3-minute gap for the speed agent between the cprob 0.02 seeds
until grep -q "seed 4:" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tfl_r3c02_4.log 2>/dev/null; do sleep 5; done
until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 5; done
echo "- Networks agent $(date +%H:%M): GPU free until $(date -d '+3 minutes' +%H:%M) (3-minute gap for the speed agent's value-kernel bench; my flight runs wait)." >> /home/amipo/workspace/Glass-of-water/g2048/JOURNAL.md
sleep 180; rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gpu_gap
